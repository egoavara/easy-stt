use std::path::Path;

use anyhow::{Context, Result};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

use crate::cli::Device;

pub struct Transcriber {
    ctx: WhisperContext,
}

impl Transcriber {
    pub fn new(model_path: &Path, device: Device) -> Result<Self> {
        let mut params = WhisperContextParameters::default();

        match device {
            Device::Cuda => {
                params.use_gpu(true);
            }
            Device::Cpu => {
                params.use_gpu(false);
            }
            Device::Auto => {
                params.use_gpu(true);
            }
        }

        let ctx = WhisperContext::new_with_params(
            model_path
                .to_str()
                .context("모델 경로가 유효하지 않습니다")?,
            params,
        )
        .context("Whisper 모델 로드 실패")?;

        eprintln!("[STT] 모델 로드 완료");
        Ok(Self { ctx })
    }

    /// f32 PCM 오디오 (16kHz, mono)를 텍스트로 변환
    pub fn transcribe(&self, audio: &[f32]) -> Result<String> {
        let mut state = self.ctx.create_state().context("Whisper state 생성 실패")?;

        let mut params = FullParams::new(SamplingStrategy::BeamSearch {
            beam_size: 5,
            patience: 1.0,
        });
        params.set_language(Some("ko"));
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_single_segment(true);

        state
            .full(params, audio)
            .context("Whisper 추론 실패")?;

        let n_segments = state.full_n_segments();
        let mut result = String::new();
        for i in 0..n_segments {
            if let Some(segment) = state.get_segment(i) {
                let text = segment.to_str_lossy().unwrap_or_default();
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    if !result.is_empty() {
                        result.push(' ');
                    }
                    result.push_str(trimmed);
                }
            }
        }

        Ok(result)
    }
}
