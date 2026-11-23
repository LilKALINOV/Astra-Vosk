use crate::models_manager::ModelsManager;
use crate::vosk_dyn::{self, DecodingState, Model, Recognizer};
use anyhow::Result;
use astra_plugin_sdk::prelude::*;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::sync::mpsc::{Receiver, Sender};

#[derive(Clone)]
pub struct VoskEngine {
    models_manager: ModelsManager,
    current_model: Arc<RwLock<Option<Model>>>,
    current_model_id: Arc<RwLock<Option<String>>>,
}

impl VoskEngine {
    pub fn new(models_manager: ModelsManager) -> Self {
        Self {
            models_manager,
            current_model: Arc::new(RwLock::new(None)),
            current_model_id: Arc::new(RwLock::new(None)),
        }
    }

    /// Reload the active model from disk
    pub async fn reload_model(&self) -> Result<bool> {
        let active_path = self.models_manager.get_active_model_path();
        let config = self.models_manager.get_config();

        let mut current_id_guard = self.current_model_id.write().await;
        let mut model_guard = self.current_model.write().await;

        match (active_path, config.active_model_id) {
            (Some(path), Some(id)) => {
                if let Some(path_str) = path.to_str() {
                    // Suppress verbose Vosk C logs
                    vosk_dyn::set_log_level(0);

                    if let Some(loaded_model) = Model::new(path_str) {
                        *model_guard = Some(loaded_model);
                        *current_id_guard = Some(id);
                        return Ok(true);
                    }
                }
                *model_guard = None;
                *current_id_guard = None;
                Ok(false)
            }
            _ => {
                *model_guard = None;
                *current_id_guard = None;
                Ok(false)
            }
        }
    }

    /// Drop the model from memory
    pub async fn unload(&self) {
        let mut model_guard = self.current_model.write().await;
        *model_guard = None;
        let mut current_id_guard = self.current_model_id.write().await;
        *current_id_guard = None;
    }

    /// Check if a model is currently loaded
    pub async fn is_ready(&self) -> bool {
        self.current_model.read().await.is_some()
    }

    /// Check and reload if the active model ID in config has changed
    async fn ensure_model(&self) {
        let config = self.models_manager.get_config();
        let current_id = self.current_model_id.read().await.clone();
        if config.active_model_id != current_id || self.current_model.read().await.is_none() {
            let _ = self.reload_model().await;
        }
    }

    /// Transcribe complete audio buffer (f32-LE PCM)
    pub async fn transcribe(
        &self,
        audio: &[u8],
        sample_rate: u32,
        _options: &SttOptions,
    ) -> Result<SttEvent> {
        self.ensure_model().await;

        let model_guard = self.current_model.read().await;
        let model = match model_guard.as_ref() {
            Some(m) => m,
            None => {
                return Ok(SttEvent::transcript(
                    "[Vosk] Модель не выбрана или не скачана. Откройте вкладку Voice / Настройки Vosk в Astra и скачайте модель."
                ));
            }
        };

        let rate = if sample_rate > 0 { sample_rate as f32 } else { 16000.0 };
        let mut recognizer = match Recognizer::new(model, rate) {
            Some(r) => r,
            None => {
                return Ok(SttEvent::transcript(
                    "[Vosk] Не удалось инициализировать распознаватель для текущей модели."
                ));
            }
        };
        drop(model_guard);

        // Convert f32-LE PCM to i16 PCM
        let pcm_i16 = f32_to_i16(audio);
        let _ = recognizer.accept_waveform(&pcm_i16);
        let text = recognizer.final_result();

        let mut event = SttEvent::transcript(text);
        if let Some(active_id) = self.current_model_id.read().await.as_deref() {
            if let Some(preset) = crate::models_manager::preset_models().iter().find(|m| m.id == active_id) {
                event.language = preset.language.clone();
            }
        }

        Ok(event)
    }

    /// Streaming transcription
    pub async fn transcribe_stream(
        &self,
        mut audio: Receiver<Vec<u8>>,
        events: Sender<SttEvent>,
        sample_rate: u32,
        _options: SttOptions,
    ) -> Result<()> {
        self.ensure_model().await;

        let rate = if sample_rate > 0 { sample_rate as f32 } else { 16000.0 };

        let recognizer = {
            let model_guard = self.current_model.read().await;
            match model_guard.as_ref() {
                Some(m) => Recognizer::new(m, rate),
                None => None,
            }
        };

        let mut recognizer = match recognizer {
            Some(r) => r,
            None => {
                // Drain audio so sender doesn't block
                while let Some(_) = audio.recv().await {}
                let _ = events.send(SttEvent::transcript(
                    "[Vosk] Модель не выбрана или не скачана. Откройте вкладку Voice / Настройки Vosk в Astra и скачайте модель."
                )).await;
                return Ok(());
            }
        };

        let mut last_partial = String::new();

        while let Some(chunk) = audio.recv().await {
            let i16_samples = f32_to_i16(&chunk);
            match recognizer.accept_waveform(&i16_samples) {
                DecodingState::Running => {
                    let partial = recognizer.partial_result();
                    if !partial.is_empty() && partial != last_partial {
                        last_partial = partial.clone();
                        let _ = events.send(SttEvent::partial(partial)).await;
                    }
                }
                DecodingState::Finalized => {
                    let text = recognizer.result();
                    if !text.is_empty() {
                        let _ = events.send(SttEvent::transcript(text)).await;
                        last_partial.clear();
                    }
                }
                DecodingState::Failed => {}
            }
        }

        // Final utterance flush
        let final_text = recognizer.final_result();
        if !final_text.is_empty() || last_partial.is_empty() {
            let _ = events.send(SttEvent::transcript(final_text)).await;
        }

        Ok(())
    }
}

/// Convert f32-LE PCM byte buffer to i16 sample vector
fn f32_to_i16(bytes: &[u8]) -> Vec<i16> {
    let mut samples = Vec::with_capacity(bytes.len() / 4);
    for chunk in bytes.chunks_exact(4) {
        let sample_f32 = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let clamped = sample_f32.clamp(-1.0, 1.0);
        let sample_i16 = (clamped * 32767.0) as i16;
        samples.push(sample_i16);
    }
    samples
}
