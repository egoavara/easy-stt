mod audio;
mod cli;
mod model;
mod transcriber;
mod vad;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;

use cli::Args;
use transcriber::Transcriber;
use vad::VoiceDetector;

fn main() -> Result<()> {
    let args = Args::parse();

    // --list-mics: 마이크 목록만 출력 후 종료
    if args.list_mics {
        return audio::list_devices();
    }

    // 모델 다운로드/캐시
    let model_path = model::ensure_model(args.model)?;

    // --setup: 모델 다운로드만 수행 후 종료
    if args.setup {
        eprintln!("[설정] 모델 준비 완료: {}", model_path.display());
        return Ok(());
    }

    // STT 엔진 초기화
    let transcriber = Transcriber::new(&model_path, args.device)?;

    // VAD 초기화
    let mut detector = VoiceDetector::new()?;

    // 오디오 캡처 시작
    let (rx, _stream) = audio::start_capture(args.mic)?;

    // Ctrl+C 핸들링
    let running = Arc::new(AtomicBool::new(true));
    {
        let r = running.clone();
        ctrlc::set_handler(move || {
            r.store(false, Ordering::Relaxed);
            eprintln!("\n[중단] Ctrl+C 감지, 종료 중...");
        })?;
    }

    eprintln!("[대기] 말씀하세요... (Ctrl+C로 종료)");

    // 메인 루프
    while running.load(Ordering::Relaxed) {
        match rx.recv_timeout(std::time::Duration::from_millis(100)) {
            Ok(chunk) => {
                if let Some(audio_buf) = detector.process_chunk(&chunk)? {
                    let text = transcriber.transcribe(&audio_buf)?;
                    if !text.is_empty() {
                        println!("{}", text);
                    }
                    if args.once {
                        return Ok(());
                    }
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    // 남은 버퍼 처리
    if let Some(audio_buf) = detector.flush() {
        if audio_buf.len() > 800 {
            let text = transcriber.transcribe(&audio_buf)?;
            if !text.is_empty() {
                println!("{}", text);
            }
        }
    }

    eprintln!("[종료]");
    Ok(())
}
