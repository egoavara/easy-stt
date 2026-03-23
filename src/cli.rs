use clap::Parser;

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Device {
    Auto,
    Cpu,
    Cuda,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ModelSize {
    /// whisper-large-v3-turbo Korean fine-tuned (~809MB)
    LargeV3TurboKo,
    /// whisper-large-v3-turbo base (~809MB)
    LargeV3Turbo,
    /// whisper-medium (~1.5GB)
    Medium,
    /// whisper-small (~466MB)
    Small,
    /// whisper-base (~142MB)
    Base,
    /// whisper-tiny (~75MB)
    Tiny,
}

impl std::fmt::Display for ModelSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModelSize::LargeV3TurboKo => write!(f, "large-v3-turbo-ko"),
            ModelSize::LargeV3Turbo => write!(f, "large-v3-turbo"),
            ModelSize::Medium => write!(f, "medium"),
            ModelSize::Small => write!(f, "small"),
            ModelSize::Base => write!(f, "base"),
            ModelSize::Tiny => write!(f, "tiny"),
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "easy-stt",
    about = "한국어 실시간 음성인식 CLI",
    long_about = "마이크 입력을 실시간으로 한국어 텍스트로 변환하여 stdout에 출력합니다."
)]
pub struct Args {
    /// 추론 디바이스 (auto: GPU 있으면 GPU, 없으면 CPU)
    #[arg(short, long, value_enum, default_value = "auto")]
    pub device: Device,

    /// 사용할 모델
    #[arg(short, long, value_enum, default_value = "large-v3-turbo-ko")]
    pub model: ModelSize,

    /// 사용 가능한 마이크 목록 출력
    #[arg(long)]
    pub list_mics: bool,

    /// 사용할 마이크 인덱스
    #[arg(long)]
    pub mic: Option<usize>,

    /// 한 문장만 인식 후 종료
    #[arg(long)]
    pub once: bool,

    /// 모델 사전 다운로드만 수행
    #[arg(long)]
    pub setup: bool,
}
