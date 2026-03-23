use anyhow::Result;
use voice_activity_detector::VoiceActivityDetector;

/// 음성 시작 판정 threshold
const SPEECH_THRESHOLD: f32 = 0.5;
/// 무음 판정 후 버퍼 전송까지의 무음 청크 수 (32ms * 28 = ~900ms)
const SILENCE_CHUNKS_TO_FLUSH: usize = 28;

pub struct VoiceDetector {
    vad: VoiceActivityDetector,
    audio_buffer: Vec<f32>,
    is_speaking: bool,
    silence_count: usize,
}

impl VoiceDetector {
    pub fn new() -> Result<Self> {
        let vad = VoiceActivityDetector::builder()
            .sample_rate(16000)
            .chunk_size(512usize)
            .build()
            .map_err(|e| anyhow::anyhow!("VAD 초기화 실패: {}", e))?;
        Ok(Self {
            vad,
            audio_buffer: Vec::new(),
            is_speaking: false,
            silence_count: 0,
        })
    }

    /// 오디오 청크(512 samples @ 16kHz = 32ms)를 처리.
    /// 음성 구간이 끝나면 축적된 버퍼를 반환.
    pub fn process_chunk(&mut self, chunk: &[f32]) -> Result<Option<Vec<f32>>> {
        let prob = self.vad.predict(chunk.iter().copied());
        let is_speech = prob > SPEECH_THRESHOLD;

        if is_speech {
            if !self.is_speaking {
                self.is_speaking = true;
                self.silence_count = 0;
                eprintln!("[VAD] 음성 감지");
            }
            self.silence_count = 0;
            self.audio_buffer.extend_from_slice(chunk);
            Ok(None)
        } else if self.is_speaking {
            self.audio_buffer.extend_from_slice(chunk);
            self.silence_count += 1;

            if self.silence_count >= SILENCE_CHUNKS_TO_FLUSH {
                self.is_speaking = false;
                self.silence_count = 0;
                let buffer = std::mem::take(&mut self.audio_buffer);
                eprintln!("[VAD] 음성 종료 ({:.1}초)", buffer.len() as f32 / 16000.0);
                Ok(Some(buffer))
            } else {
                Ok(None)
            }
        } else {
            Ok(None)
        }
    }

    /// 남은 버퍼를 강제로 비우고 반환
    pub fn flush(&mut self) -> Option<Vec<f32>> {
        if self.audio_buffer.is_empty() {
            None
        } else {
            self.is_speaking = false;
            self.silence_count = 0;
            Some(std::mem::take(&mut self.audio_buffer))
        }
    }
}
