use anyhow::{anyhow, Result};
use hound;
use log::{error, info, warn};
use std::path::Path;

pub struct TranscriptionSegment {
    pub start: f32,
    pub end: f32,
    pub text: String,
    pub words: Vec<Word>,
}

pub struct Word {
    pub start: f32,
    pub end: f32,
    pub word: String,
}

pub trait WhisperEngine: Send + Sync {
    fn name(&self) -> &'static str;
    fn transcribe(&self, audio_path: &Path, language: &str) -> Result<Vec<TranscriptionSegment>>;
}

pub struct WhisperCppEngine {
    model_path: std::path::PathBuf,
}

impl WhisperCppEngine {
    pub fn new(model_path: std::path::PathBuf) -> Result<Self> {
        if !model_path.exists() {
            return Err(anyhow!("model file not found: {}", model_path.display()));
        }
        info!("Loaded whisper.cpp model: {}", model_path.display());
        Ok(Self { model_path })
    }

    fn read_wav_samples(path: &Path) -> Result<Vec<f32>> {
        let mut reader = hound::WavReader::open(path)
            .map_err(|e| anyhow!("failed to open WAV: {}", e))?;
        let spec = reader.spec();
        if spec.channels != 1 {
            warn!("WAV has {} channels, expected 1; averaging", spec.channels);
        }
        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Int => {
                let bits = spec.bits_per_sample;
                let scale = (1i64 << (bits - 1)) as f32;
                reader
                    .samples::<i16>()
                    .filter_map(|s| s.ok())
                    .map(|s: i16| s as f32 / scale)
                    .collect()
            }
            hound::SampleFormat::Float => reader
                .samples::<f32>()
                .filter_map(|s| s.ok())
                .collect(),
            _ => return Err(anyhow!("unsupported WAV sample format")),
        };
        Ok(samples)
    }
}

impl WhisperEngine for WhisperCppEngine {
    fn name(&self) -> &'static str {
        "whisper.cpp"
    }

    fn transcribe(&self, audio_path: &Path, language: &str) -> Result<Vec<TranscriptionSegment>> {
        let _ = language;
        info!("Transcribing {} with whisper.cpp", audio_path.display());
        let samples = Self::read_wav_samples(audio_path)?;
        // whisper-rs expects 16kHz mono f32 samples
        let mut context = whisper_rs::WhisperContext::new_from_path(
            &self.model_path,
            whisper_rs::WhisperContextParameters::default(),
        )
        .map_err(|e| anyhow!("whisper context error: {}", e))?;
        let mut state = context
            .create_state()
            .map_err(|e| anyhow!("whisper state error: {}", e))?;
        let params = whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::Greedy {
            best_of: 1,
        });
        state
            .full(params, &samples)
            .map_err(|e| anyhow!("whisper transcription failed: {}", e))?;
        let mut segments = Vec::new();
        let count = state.full_n_segments();
        for i in 0..count {
            let seg = state.full_get_segment_text(i).unwrap_or_default();
            let start = state.full_get_segment_t0(i) as f32 / 100.0;
            let end = state.full_get_segment_t1(i) as f32 / 100.0;
            let mut words = Vec::new();
            let word_count = state.full_n_tokens(i);
            for j in 0..word_count {
                let w = state.full_get_token_text(i, j).unwrap_or_default();
                let ws = state.full_get_token_t0(i, j) as f32 / 100.0;
                let we = state.full_get_token_t1(i, j) as f32 / 100.0;
                words.push(Word {
                    start: ws,
                    end: we,
                    word: w,
                });
            }
            segments.push(TranscriptionSegment {
                start,
                end,
                text: seg.trim().to_string(),
                words,
            });
        }
        info!("Transcribed {} segments", segments.len());
        Ok(segments)
    }
}

pub fn transcribe_audio(
    engine: &dyn WhisperEngine,
    audio_path: &Path,
    language: &str,
) -> Result<Vec<TranscriptionSegment>> {
    engine.transcribe(audio_path, language)
}
