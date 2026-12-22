//! Opens the sound device.

use std::mem;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use rodio::cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rodio::cpal::{self, FromSample, SampleFormat, SizedSample, SupportedStreamConfig};
use rodio::dynamic_mixer::{self, DynamicMixer, DynamicMixerController};

/// Plays all sounds that are added to it.
pub type Output = Arc<DynamicMixerController<f32>>;

/// Does the same as `rodio::OutputStream::try_default`, except for what happens if the device goes
/// away later.
pub fn open() -> Option<Output> {
    let host = cpal::default_host();
    open_device(&host.default_output_device()?)
        .or_else(|| host.output_devices().ok()?.find_map(|it| open_device(&it)))
}

fn open_device(device: &cpal::Device) -> Option<Output> {
    let default = device.default_output_config().ok()?;
    start(device, &default).or_else(|| {
        let mut others = device.supported_output_configs().ok()?;
        others.find_map(|config| start(device, &config.with_max_sample_rate()))
    })
}

fn start(device: &cpal::Device, config: &SupportedStreamConfig) -> Option<Output> {
    let (output, sound) = dynamic_mixer::mixer(config.channels(), config.sample_rate().0);
    let stream = match config.sample_format() {
        SampleFormat::I8 => build::<i8>(device, config, sound),
        SampleFormat::I16 => build::<i16>(device, config, sound),
        SampleFormat::I32 => build::<i32>(device, config, sound),
        SampleFormat::I64 => build::<i64>(device, config, sound),
        SampleFormat::U8 => build::<u8>(device, config, sound),
        SampleFormat::U16 => build::<u16>(device, config, sound),
        SampleFormat::U32 => build::<u32>(device, config, sound),
        SampleFormat::U64 => build::<u64>(device, config, sound),
        SampleFormat::F32 => build::<f32>(device, config, sound),
        SampleFormat::F64 => build::<f64>(device, config, sound),
        _ => None,
    }?;
    stream.play().ok()?;
    // Closing the stream would wait for its thread, which does not answer any more if the sound
    // device has gone away. It ends together with the program instead.
    mem::forget(stream);
    Some(output)
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: &SupportedStreamConfig,
    mut sound: DynamicMixer<f32>,
) -> Option<cpal::Stream> {
    let fill = move |data: &mut [T], _: &_| {
        data.fill_with(|| sound.next().map_or(T::EQUILIBRIUM, T::from_sample));
    };
    // Once the device has gone away, the thread of the stream tries again and again on Linux.
    // Without a break that would keep a processor busy.
    let on_error = |_| thread::sleep(Duration::from_millis(100));
    device
        .build_output_stream(&config.config(), fill, on_error, None)
        .ok()
}
