use std::sync::mpsc;

use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleRate, StreamConfig};

/// 사용 가능한 입력 디바이스 목록 출력
pub fn list_devices() -> Result<()> {
    let host = cpal::default_host();
    let devices = host
        .input_devices()
        .context("입력 디바이스를 열거할 수 없습니다")?;

    for (i, device) in devices.enumerate() {
        let name = device.name().unwrap_or_else(|_| "unknown".to_string());
        println!("{}: {}", i, name);
    }
    Ok(())
}

/// 입력 디바이스를 인덱스로 선택, None이면 기본 디바이스
fn get_device(index: Option<usize>) -> Result<cpal::Device> {
    let host = cpal::default_host();
    match index {
        Some(i) => {
            let mut devices = host
                .input_devices()
                .context("입력 디바이스를 열거할 수 없습니다")?;
            devices
                .nth(i)
                .with_context(|| format!("마이크 인덱스 {}를 찾을 수 없습니다", i))
        }
        None => host
            .default_input_device()
            .context("기본 입력 디바이스가 없습니다"),
    }
}

const TARGET_SAMPLE_RATE: u32 = 16000;

/// 오디오 청크 크기 (샘플 수). 512 samples @ 16kHz = 32ms (VAD 요구사항)
const CHUNK_SAMPLES: usize = 512;

/// 마이크 캡처를 시작하고 f32 오디오 청크를 반환하는 채널을 돌려줌.
/// 반환된 stream은 drop되면 캡처가 중지되므로 유지해야 함.
pub fn start_capture(
    mic_index: Option<usize>,
) -> Result<(mpsc::Receiver<Vec<f32>>, cpal::Stream)> {
    let device = get_device(mic_index)?;
    let device_name = device.name().unwrap_or_else(|_| "unknown".to_string());
    eprintln!("[오디오] 디바이스: {}", device_name);

    let supported = device
        .default_input_config()
        .context("입력 설정을 가져올 수 없습니다")?;
    let native_rate = supported.sample_rate().0;
    let native_channels = supported.channels() as usize;

    eprintln!(
        "[오디오] 네이티브: {}Hz, {}ch",
        native_rate, native_channels
    );

    let (tx, rx) = mpsc::channel::<Vec<f32>>();

    // 네이티브 설정으로 캡처 후 리샘플링
    let config = StreamConfig {
        channels: supported.channels(),
        sample_rate: SampleRate(native_rate),
        buffer_size: cpal::BufferSize::Default,
    };

    let resample_ratio = native_rate as f64 / TARGET_SAMPLE_RATE as f64;
    let needs_resample = native_rate != TARGET_SAMPLE_RATE;
    let needs_downmix = native_channels > 1;

    let mut residual_buf: Vec<f32> = Vec::new();

    let stream = device.build_input_stream(
        &config,
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            // 1. 다운믹스 (stereo → mono)
            let mono: Vec<f32> = if needs_downmix {
                data.chunks(native_channels)
                    .map(|frame| frame.iter().sum::<f32>() / native_channels as f32)
                    .collect()
            } else {
                data.to_vec()
            };

            // 2. 리샘플링 (linear interpolation)
            let resampled = if needs_resample {
                linear_resample(&mono, resample_ratio)
            } else {
                mono
            };

            // 3. 청크 단위로 전송
            residual_buf.extend_from_slice(&resampled);
            while residual_buf.len() >= CHUNK_SAMPLES {
                let chunk: Vec<f32> = residual_buf.drain(..CHUNK_SAMPLES).collect();
                let _ = tx.send(chunk);
            }
        },
        move |err| {
            eprintln!("[오디오] 오류: {}", err);
        },
        None,
    )?;

    stream.play()?;
    Ok((rx, stream))
}

/// 간단한 선형 보간 리샘플링
fn linear_resample(input: &[f32], ratio: f64) -> Vec<f32> {
    let out_len = (input.len() as f64 / ratio).ceil() as usize;
    let mut output = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src_pos = i as f64 * ratio;
        let idx = src_pos.floor() as usize;
        let frac = src_pos - idx as f64;
        let sample = if idx + 1 < input.len() {
            input[idx] * (1.0 - frac as f32) + input[idx + 1] * frac as f32
        } else if idx < input.len() {
            input[idx]
        } else {
            0.0
        };
        output.push(sample);
    }
    output
}
