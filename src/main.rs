use astra_plugin_sdk::prelude::*;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

mod models_manager;
mod stt_engine;
mod vosk_dyn;

use models_manager::ModelsManager;
use stt_engine::VoskEngine;

#[astra::args]
struct ModelActionArgs {
    /// ID of the model
    model_id: String,
}

struct VoskStt {
    models_manager: ModelsManager,
    stt_engine: VoskEngine,
    app_language: Arc<RwLock<String>>,
}

impl Default for VoskStt {
    fn default() -> Self {
        let base_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let models_manager = ModelsManager::new(base_dir);
        let stt_engine = VoskEngine::new(models_manager.clone());
        Self {
            models_manager,
            stt_engine,
            app_language: Arc::new(RwLock::new("ru".into())),
        }
    }
}

#[astra::plugin]
impl VoskStt {
    /// Supported STT languages
    #[hook]
    async fn stt_languages(&self) -> Vec<String> {
        vec![
            "ru".into(),
            "en".into(),
            "de".into(),
            "fr".into(),
            "es".into(),
            "it".into(),
            "uk".into(),
            "tr".into(),
            "pt".into(),
            "pl".into(),
            "ja".into(),
            "cn".into(),
            "ko".into(),
            "uz".into(),
            "kk".into(),
        ]
    }

    /// Single-shot speech transcription
    #[hook]
    async fn stt_transcribe(
        &self,
        _ctx: &PluginContext,
        audio: &[u8],
        sample_rate: u32,
        options: &SttOptions,
    ) -> anyhow::Result<SttEvent> {
        self.stt_engine.transcribe(audio, sample_rate, options).await
    }

    /// Real-time streaming speech transcription
    #[hook]
    async fn stt_transcribe_stream(
        &self,
        _ctx: &PluginContext,
        audio: tokio::sync::mpsc::Receiver<Vec<u8>>,
        events: tokio::sync::mpsc::Sender<SttEvent>,
        sample_rate: u32,
        options: SttOptions,
    ) -> anyhow::Result<()> {
        self.stt_engine
            .transcribe_stream(audio, events, sample_rate, options)
            .await
    }

    /// Load the recognizer model when activated
    #[hook]
    async fn stt_load(&self, ctx: &PluginContext, _req: SttLoadRequest) -> anyhow::Result<()> {
        let _ = ctx.host().log_info("Загрузка модели Vosk в память...").await;
        let _ = self.stt_engine.reload_model().await;
        Ok(())
    }

    /// Drop the recognizer model from memory to free RAM
    #[hook]
    async fn stt_unload(&self, ctx: &PluginContext) -> anyhow::Result<()> {
        let _ = ctx.host().log_info("Выгрузка модели Vosk из памяти").await;
        self.stt_engine.unload().await;
        Ok(())
    }

    /// Report model readiness to Astra daemon
    #[hook]
    async fn stt_load_state(&self, _ctx: &PluginContext) -> anyhow::Result<SttLoadState> {
        if self.stt_engine.is_ready().await {
            Ok(SttLoadState::Ready)
        } else if self.models_manager.get_active_model_path().is_some() {
            Ok(SttLoadState::Unloaded)
        } else {
            Ok(SttLoadState::NotNeeded)
        }
    }

    /// Daemon notifies plugin when user changes interface language in Astra
    #[hook]
    async fn on_language_changed(&self, ctx: &PluginContext, language: &str) {
        let mut l = self.app_language.write().await;
        *l = language.to_string();
        let _ = ctx
            .host()
            .log_info(&format!("Язык интерфейса Astra изменён на: {}", language))
            .await;
    }

    /// Voice page section contribution with buttons [Скачать] and [Удалить]
    #[hook]
    async fn ui_contributions(&self) -> Vec<UiContribution> {
        let mut contrib = UiContribution::slot("voice.custom", "index.html");
        contrib.label = "Vosk Models (STT)".into();
        contrib.transparent = true;
        contrib.height = 0;
        vec![contrib]
    }

    /// Get models state for the UI
    #[ui_call]
    async fn get_state(&self) -> Result<String, ToolError> {
        let models = self.models_manager.list_models();
        let progress = self.models_manager.get_progress();
        let active_id = self.models_manager.get_active_model_id();
        let lang = self.app_language.read().await.clone();

        let val = serde_json::json!({
            "active_model_id": active_id,
            "download_progress": progress,
            "models": models,
            "app_language": lang,
        });

        serde_json::to_string(&val).map_err(ToolError::from)
    }

    /// Get models status (alias for get_state)
    #[ui_call]
    async fn get_status(&self) -> Result<String, ToolError> {
        self.get_state().await
    }

    /// Get current download progress
    #[ui_call]
    async fn get_download_progress(&self) -> Result<String, ToolError> {
        let progress = self.models_manager.get_progress();
        serde_json::to_string(&progress).map_err(ToolError::from)
    }

    /// Download a model by ID
    #[ui_call]
    async fn download_model(&self, ctx: &PluginContext, args: ModelActionArgs) -> Result<String, ToolError> {
        let _ = ctx.host().log_info(&format!("Скачивание модели Vosk: {}", args.model_id)).await;
        let _ = self.models_manager.start_download(args.model_id, None);
        Ok(r#"{"status":"downloading"}"#.into())
    }

    /// Cancel current model download
    #[ui_call]
    async fn cancel_download(&self, ctx: &PluginContext) -> Result<String, ToolError> {
        let _ = ctx.host().log_info("Отмена скачивания модели Vosk").await;
        self.models_manager.cancel_download();
        Ok(r#"{"status":"cancelled"}"#.into())
    }

    /// Delete a model by ID
    #[ui_call]
    async fn delete_model(&self, ctx: &PluginContext, args: ModelActionArgs) -> Result<String, ToolError> {
        let _ = ctx.host().log_info(&format!("Удаление модели Vosk: {}", args.model_id)).await;
        self.models_manager.delete_model(&args.model_id)
            .map_err(ToolError::from)?;
        let _ = self.stt_engine.reload_model().await;
        Ok(r#"{"status":"deleted"}"#.into())
    }

    /// Set active model
    #[ui_call]
    async fn set_active_model(&self, ctx: &PluginContext, args: ModelActionArgs) -> Result<String, ToolError> {
        let _ = ctx.host().log_info(&format!("Активация модели Vosk: {}", args.model_id)).await;
        self.models_manager.set_active_model(&args.model_id)
            .map_err(ToolError::from)?;
        let _ = self.stt_engine.reload_model().await;
        Ok(r#"{"status":"activated"}"#.into())
    }

    /// Select active model (alias for set_active_model)
    #[ui_call]
    async fn select_model(&self, ctx: &PluginContext, args: ModelActionArgs) -> Result<String, ToolError> {
        self.set_active_model(ctx, args).await
    }
}

astra::main!(VoskStt::default());

#[cfg(test)]
mod tests {
    use super::*;
    use astra_plugin_sdk::testing::Harness;

    #[tokio::test]
    async fn it_starts_and_answers() {
        let h = Harness::new(VoskStt::default())
            .with_config(json!({}))
            .start()
            .await
            .unwrap();

        let langs = h.stt_languages().await;
        assert!(langs.contains(&"ru".into()));
        assert!(langs.contains(&"en".into()));

        let contribs = h.ui_contributions().await;
        assert_eq!(contribs.len(), 1);
        assert_eq!(contribs[0].slot, "voice.custom");
    }

    #[tokio::test]
    async fn it_lists_models_and_handles_state() {
        let base_dir = std::env::current_dir().unwrap();
        let mgr = ModelsManager::new(base_dir);
        let models = mgr.list_models();
        assert!(!models.is_empty());
        let ru_model = models.iter().find(|m| m.id == "vosk-model-small-ru-0.22");
        assert!(ru_model.is_some());
    }

    #[tokio::test]
    #[cfg(target_os = "windows")]
    async fn it_loads_vosk_model_successfully() {
        let base_dir = std::env::current_dir().unwrap();
        let mgr = ModelsManager::new(base_dir);
        if let Some(path) = mgr.get_active_model_path() {
            let path_str = path.to_str().expect("valid path str");
            let model = vosk_dyn::Model::new(path_str);
            assert!(model.is_some(), "Vosk model loaded successfully from {}", path_str);
        }
    }

    #[tokio::test]
    #[cfg(target_os = "windows")]
    async fn it_downloads_and_extracts_and_loads_model_end_to_end() {
        let temp_dir = tempfile::tempdir().unwrap();
        let mgr = ModelsManager::new(temp_dir.path().to_path_buf());
        
        let test_model_id = "vosk-model-small-en-us-0.15";
        println!("Starting download test for {}", test_model_id);
        
        mgr.start_download(test_model_id.to_string(), None).unwrap();
        
        // Wait for download to finish (max 60s)
        let mut finished = false;
        for _ in 0..120 {
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            let prog = mgr.get_progress();
            if !prog.is_downloading {
                if let Some(err) = prog.error {
                    panic!("Download failed with error: {}", err);
                }
                finished = true;
                break;
            }
        }
        
        assert!(finished, "Download timed out");
        assert!(mgr.is_model_downloaded(test_model_id), "Model should be marked as downloaded");
        
        let model_path = mgr.get_model_path(test_model_id).expect("Model path exists");
        let short_path = models_manager::to_short_path(&model_path);
        let path_str = short_path.to_str().unwrap();
        let model = vosk_dyn::Model::new(path_str);
        assert!(model.is_some(), "Downloaded model loads successfully in Vosk engine");
        
        // Test delete
        mgr.delete_model(test_model_id).unwrap();
        assert!(!mgr.is_model_downloaded(test_model_id), "Model should be deleted");
    }
}
