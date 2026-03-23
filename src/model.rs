use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use indicatif::{ProgressBar, ProgressStyle};

use crate::cli::ModelSize;

struct ModelInfo {
    url: &'static str,
    filename: &'static str,
}

fn model_info(size: ModelSize) -> ModelInfo {
    match size {
        // TODO: 한국어 파인튜닝 모델 GGML 변환 후 URL 업데이트
        ModelSize::LargeV3TurboKo => ModelInfo {
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo.bin",
            filename: "ggml-large-v3-turbo-ko.bin",
        },
        ModelSize::LargeV3Turbo => ModelInfo {
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo.bin",
            filename: "ggml-large-v3-turbo.bin",
        },
        ModelSize::Medium => ModelInfo {
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-medium.bin",
            filename: "ggml-medium.bin",
        },
        ModelSize::Small => ModelInfo {
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin",
            filename: "ggml-small.bin",
        },
        ModelSize::Base => ModelInfo {
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin",
            filename: "ggml-base.bin",
        },
        ModelSize::Tiny => ModelInfo {
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.bin",
            filename: "ggml-tiny.bin",
        },
    }
}

fn cache_dir() -> Result<PathBuf> {
    let base = dirs::cache_dir().context("캐시 디렉토리를 찾을 수 없습니다")?;
    let dir = base.join("easy-stt");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// 모델 파일 경로를 반환. 없으면 다운로드.
pub fn ensure_model(size: ModelSize) -> Result<PathBuf> {
    let info = model_info(size);
    let path = cache_dir()?.join(info.filename);

    if path.exists() {
        eprintln!("[모델] 캐시됨: {}", path.display());
        return Ok(path);
    }

    eprintln!("[모델] 다운로드 중: {} → {}", info.url, path.display());
    download(info.url, &path)?;
    eprintln!("[모델] 완료: {}", path.display());
    Ok(path)
}

fn download(url: &str, dest: &PathBuf) -> Result<()> {
    let client = reqwest::blocking::Client::new();
    let mut resp = client
        .get(url)
        .send()
        .context("모델 다운로드 요청 실패")?
        .error_for_status()
        .context("모델 다운로드 HTTP 오류")?;

    let total = resp.content_length().unwrap_or(0);
    let pb = ProgressBar::new(total);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("[{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
            .expect("invalid progress template")
            .progress_chars("█▓░"),
    );

    let mut file = fs::File::create(dest)?;
    let mut downloaded: u64 = 0;
    let mut buf = [0u8; 8192];
    use std::io::Read;
    loop {
        let n = resp.read(&mut buf)?;
        if n == 0 {
            break;
        }
        std::io::Write::write_all(&mut file, &buf[..n])?;
        downloaded += n as u64;
        pb.set_position(downloaded);
    }
    pb.finish_with_message("다운로드 완료");
    Ok(())
}
