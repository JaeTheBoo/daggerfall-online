//! The sound card: the default output device of the default host (cpal), fed by an [`AudioEngine`].

use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use crate::engine::AudioEngine;

/// A running output. Dropping it stops the sound. The game thread drives the engine through `engine`.
pub struct Output {
    pub engine: Arc<Mutex<AudioEngine>>,
    _stream: cpal::Stream,
}

/// Opens the default output and starts it. `make` builds the engine at the device's sample rate.
pub fn open(make: impl FnOnce(f64) -> AudioEngine) -> Result<Output, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no audio output device")?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    if supported.sample_format() != cpal::SampleFormat::F32 {
        // shortcut: f32 output only; convert in the callback if a device without it turns up
        return Err(format!(
            "audio output wants {:?} samples, not f32",
            supported.sample_format()
        ));
    }
    let config = supported.config();
    let channels = config.channels as usize;
    let engine = Arc::new(Mutex::new(make(config.sample_rate as f64)));
    let feed = Arc::clone(&engine);
    let mut stereo = Vec::new();
    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                let frames = data.len() / channels.max(1);
                stereo.resize(frames * 2, 0.0);
                // never wait on the game thread (a song's first decode holds the lock): a missed block is silence
                if let Ok(mut e) = feed.try_lock() {
                    e.render(&mut stereo);
                } else {
                    stereo.fill(0.0);
                }
                for (out, lr) in data
                    .chunks_exact_mut(channels.max(1))
                    .zip(stereo.chunks_exact(2))
                {
                    match out.len() {
                        1 => out[0] = (lr[0] + lr[1]) * 0.5,
                        _ => {
                            out[0] = lr[0];
                            out[1] = lr[1];
                            out[2..].fill(0.0);
                        }
                    }
                }
            },
            |e| eprintln!("audio output: {e}"),
            None,
        )
        .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(Output {
        engine,
        _stream: stream,
    })
}
