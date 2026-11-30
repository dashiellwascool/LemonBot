use serde::Deserialize;
use songbird::input::{Input, MakePlayableError};

#[derive(Deserialize)]
pub enum TTSEngine {
    PocketTTS {
        reference_audio: String
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GetTTSError {
    #[error("audio error: {0}")]
    Audio(#[from] MakePlayableError),
}

pub async fn get_tts(
    msg: &str,
    model: Option<String>,
    speaker: Option<String>,
    server: &str,
) -> Result<Input, GetTTSError> {
    todo!()
}

pub async fn get_models(server: &str) -> anyhow::Result<Vec<String>> {
    todo!()
}

#[derive(Deserialize)]
pub struct GetSpeakers {
    pub model: String,
    pub speakers: Vec<String>,
}

pub async fn get_speakers(
    server: &str,
    model: Option<String>,
) -> anyhow::Result<GetSpeakers> {
    todo!()
}

