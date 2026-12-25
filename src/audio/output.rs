//! Opens the sound device.

use std::iter;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, Weak};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SampleRate, SizedSample, Stream, SupportedStreamConfig};

use super::engine::{Engine, Remote};
use super::synth::Stereo;

/// How long the game waits before it looks for a device again.
const BREAK: Duration = Duration::from_secs(1);
/// This many frames per second are enough for everything that people can hear.
const USUAL_RATE: u32 = 44_100;

/// A stream, and what tells that something has happened to it.
type Playing<S> = (S, Receiver<()>);

/// Starts an engine that is going to play on the device. Nobody waits for that, because the sound system
/// may take its time, or not answer at all. If there is no device, or none that works, the engine goes
/// away.
pub fn open() -> (Remote, Weak<Mutex<Engine>>) {
    let (engine, remote) = Engine::new(USUAL_RATE);
    let engine = Arc::new(Mutex::new(engine));
    let presence = Arc::downgrade(&engine);
    thread::spawn(move || {
        let open_any = || {
            let mut devices = cpal::default_host().output_devices().ok()?;
            devices.find_map(|it| open_device(&it, &engine))
        };
        if let Some(playing) = open_default(&engine).or_else(open_any) {
            // From now on, any other device could be a card that belongs to a sound server, which is
            // about to start again.
            keep_playing(playing, move || open_default(&engine));
        }
    });
    (remote, presence)
}

/// Plays until something happens to the device. After a while, there may be another one, or the same one
/// works again. Another thread looks for it, because this one may never get rid of the old stream: on
/// Linux, that can go on trying to write to a device that has gone away.
fn keep_playing<S>(
    (stream, trouble): Playing<S>,
    open: impl Fn() -> Option<Playing<S>> + Send + 'static,
) {
    // This also ends if the thread of the stream has crashed, because then nobody is left who could tell.
    let _ = trouble.recv();
    thread::spawn(move || {
        loop {
            thread::sleep(BREAK);
            if let Some(playing) = open() {
                return keep_playing(playing, open);
            }
        }
    });
    drop(stream);
}

fn open_default(engine: &Arc<Mutex<Engine>>) -> Option<Playing<Stream>> {
    open_device(&cpal::default_host().default_output_device()?, engine)
}

fn open_device(device: &cpal::Device, engine: &Arc<Mutex<Engine>>) -> Option<Playing<Stream>> {
    let default = device.default_output_config().ok()?;
    start(device, &default, engine).or_else(|| {
        let mut others: Vec<_> = device.supported_output_configs().ok()?.collect();
        // The best ones first.
        others.sort_by(|a, b| b.cmp_default_heuristics(a));
        others.into_iter().find_map(|range| {
            // Some devices claim to be able to do anything.
            let rate = SampleRate(48_000).clamp(range.min_sample_rate(), range.max_sample_rate());
            start(device, &range.with_sample_rate(rate), engine)
        })
    })
}

fn start(
    device: &cpal::Device,
    config: &SupportedStreamConfig,
    engine: &Arc<Mutex<Engine>>,
) -> Option<Playing<Stream>> {
    let rate = config.sample_rate().0;
    let times = (rate / USUAL_RATE).max(1);
    engine.lock().ok()?.set_rate(rate / times);
    let frames = repeat_frames(Arc::clone(engine), times as usize);
    let (stream, trouble) = match config.sample_format() {
        SampleFormat::I8 => build::<i8>(device, config, frames),
        SampleFormat::I16 => build::<i16>(device, config, frames),
        SampleFormat::I32 => build::<i32>(device, config, frames),
        SampleFormat::I64 => build::<i64>(device, config, frames),
        SampleFormat::U8 => build::<u8>(device, config, frames),
        SampleFormat::U16 => build::<u16>(device, config, frames),
        SampleFormat::U32 => build::<u32>(device, config, frames),
        SampleFormat::U64 => build::<u64>(device, config, frames),
        SampleFormat::F32 => build::<f32>(device, config, frames),
        SampleFormat::F64 => build::<f64>(device, config, frames),
        _ => None,
    }?;
    stream.play().ok()?;
    Some((stream, trouble))
}

/// Fast devices get every frame several times. The instruments would sound different at their rate.
fn repeat_frames(engine: Arc<Mutex<Engine>>, times: usize) -> impl Iterator<Item = Stereo> + Send {
    let frames = iter::from_fn(move || Some(engine.lock().ok()?.next()));
    frames.flat_map(move |frame| iter::repeat_n(frame, times))
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &SupportedStreamConfig,
    mut frames: impl Iterator<Item = Stereo> + Send + 'static,
) -> Option<Playing<Stream>> {
    let channels = usize::from(config.channels()).max(1);
    let fill = move |data: &mut [T], _: &_| {
        for (samples, [left, right]) in data.chunks_mut(channels).zip(&mut frames) {
            match samples {
                [both] => *both = T::from_sample((left + right) / 2.0),
                [first, second, others @ ..] => {
                    *first = T::from_sample(left);
                    *second = T::from_sample(right);
                    others.fill(T::EQUILIBRIUM);
                }
                [] => {}
            }
        }
    };
    let (sender, trouble) = mpsc::sync_channel(1);
    let on_error = move |_| {
        // It is enough to say so once.
        let _ = sender.try_send(());
        // On Linux, the thread of the stream tries again and again until it is told to end. Without a
        // break that would keep a processor busy.
        thread::sleep(Duration::from_millis(100));
    };
    let stream = device
        .build_output_stream(&config.config(), fill, on_error, None)
        .ok()?;
    Some((stream, trouble))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::band::Band;
    use crate::audio::engine::Effects;
    use crate::audio::sfx::Sfx;
    use std::time::Instant;

    /// A stream that never goes away.
    struct Stuck;

    impl Drop for Stuck {
        fn drop(&mut self) {
            loop {
                thread::park();
            }
        }
    }

    #[test]
    fn whatever_happens_to_a_stream_another_one_follows() {
        let (opened, streams) = mpsc::channel();
        let open = move || {
            let (sender, trouble) = mpsc::sync_channel(1);
            opened.send(sender).ok()?;
            Some((Stuck, trouble))
        };
        let first = open().unwrap();
        thread::spawn(move || keep_playing(first, open));
        let next = || streams.recv_timeout(10 * BREAK).unwrap();
        // The first one reports an error, and the second one crashes.
        next().send(()).unwrap();
        drop(next());
        next();
    }

    #[test]
    fn fast_devices_get_every_frame_several_times() {
        let mut played = [1, 3].map(|times| {
            let (engine, remote) = Engine::new(USUAL_RATE);
            let effects = vec![Sfx::MenuSelect];
            remote.effects(Effects::Play(effects, Band::Chips, Instant::now()));
            repeat_frames(Arc::new(Mutex::new(engine)), times)
                .take(times * 1000)
                .collect::<Vec<_>>()
        });
        let [usual, fast] = &mut played;
        assert!(usual.iter().any(|frame| *frame != [0.0; 2]));
        assert!(
            fast.chunks(3)
                .zip(usual)
                .all(|(frames, frame)| frames == [*frame; 3])
        );
    }
}
