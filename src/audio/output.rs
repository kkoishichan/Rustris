//! Opens the sound device.

use std::mem;
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, SupportedStreamConfig};

use super::engine::{Engine, Remote};

/// Starts an engine that plays on the device. There may be no device, or none that works.
pub fn open() -> Option<Remote> {
    let host = cpal::default_host();
    open_device(&host.default_output_device()?)
        .or_else(|| host.output_devices().ok()?.find_map(|it| open_device(&it)))
}

fn open_device(device: &cpal::Device) -> Option<Remote> {
    let default = device.default_output_config().ok()?;
    start(device, &default).or_else(|| {
        let mut others = device.supported_output_configs().ok()?;
        others.find_map(|config| start(device, &config.with_max_sample_rate()))
    })
}

fn start(device: &cpal::Device, config: &SupportedStreamConfig) -> Option<Remote> {
    let (engine, remote) = Engine::new(config.sample_rate().0);
    let stream = match config.sample_format() {
        SampleFormat::I8 => build::<i8>(device, config, engine),
        SampleFormat::I16 => build::<i16>(device, config, engine),
        SampleFormat::I32 => build::<i32>(device, config, engine),
        SampleFormat::I64 => build::<i64>(device, config, engine),
        SampleFormat::U8 => build::<u8>(device, config, engine),
        SampleFormat::U16 => build::<u16>(device, config, engine),
        SampleFormat::U32 => build::<u32>(device, config, engine),
        SampleFormat::U64 => build::<u64>(device, config, engine),
        SampleFormat::F32 => build::<f32>(device, config, engine),
        SampleFormat::F64 => build::<f64>(device, config, engine),
        _ => None,
    }?;
    stream.play().ok()?;
    // Closing the stream would wait for its thread, which does not answer any more if the sound
    // device has gone away. It ends together with the program instead.
    mem::forget(stream);
    Some(remote)
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &SupportedStreamConfig,
    mut engine: Engine,
) -> Option<cpal::Stream> {
    let channels = usize::from(config.channels()).max(1);
    let fill = move |data: &mut [T], _: &_| {
        for frame in data.chunks_mut(channels) {
            let [left, right] = engine.next();
            match frame {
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
    // Once the device has gone away, the thread of the stream tries again and again on Linux.
    // Without a break that would keep a processor busy.
    let on_error = |_| thread::sleep(Duration::from_millis(100));
    device
        .build_output_stream(&config.config(), fill, on_error, None)
        .ok()
}
