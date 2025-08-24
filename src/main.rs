use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

fn main() -> Result<(), anyhow::Error> {
    println!("Hello, world!");
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .expect("Couldn't find default input device");
    let mut supported_config = device.supported_input_configs()?;

    let config = supported_config
        .next()
        .expect("Couldn't find any supported configs")
        .with_max_sample_rate();

    let config = config.config();

    let spec = hound::WavSpec {
        channels: config.channels as u16,
        sample_rate: config.sample_rate.0,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Int,
    };

    let writer = hound::WavWriter::create("filename.wav", spec)?;
    let writer = Arc::new(Mutex::new(writer));
    let writer_clone = writer.clone();
    let err_fn = |err| eprintln!("Stream Error : {}", err);

    let stream = device.build_input_stream(
        &config,
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            let mut writer = writer_clone.lock().unwrap();
            for &sample in data {
                let amplitude = (sample * i32::MAX as f32) as i32;
                writer.write_sample(amplitude).ok();
            }
        },
        err_fn,
        None,
    )?;

    println!("Recording high-quality audio...");
    stream.play()?;
    std::thread::sleep(std::time::Duration::from_secs(5));

    drop(stream);

    let writer = Arc::try_unwrap(writer)
        .unwrap_or_else(|_| panic!("More than one reference to writer"))
        .into_inner()
        .unwrap();

    writer.finalize()?;

    println!("Saved to filename.wav");

    Ok(())
}
