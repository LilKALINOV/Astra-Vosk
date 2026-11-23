use anyhow::{anyhow, Context, Result};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Metadata about a Vosk model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub language: String,
    pub language_name: String,
    pub size_mb: u32,
    pub url: String,
    pub description: String,
    pub recommended: bool,
    pub downloaded: bool,
    pub active: bool,
}

/// Download state reported to the UI
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DownloadProgress {
    pub is_downloading: bool,
    pub model_id: Option<String>,
    pub progress_percent: u8,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub speed_mb_s: f32,
    pub eta_seconds: u32,
    pub status: String,
    pub stats_line: String,
    pub error: Option<String>,
}

/// Persisted plugin configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PluginConfig {
    pub active_model_id: Option<String>,
    #[serde(default = "default_language")]
    pub language: String,
}

fn default_language() -> String {
    "ru".to_string()
}

/// Catalog of lightweight Vosk models
pub fn preset_models() -> Vec<ModelInfo> {
    vec![
        ModelInfo {
            id: "vosk-model-small-ru-0.22".into(),
            name: "Vosk Small Russian".into(),
            language: "ru".into(),
            language_name: "Русский".into(),
            size_mb: 45,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-ru-0.22.zip".into(),
            description: "Быстрая и точная легковесная модель для русского языка (45 МБ)".into(),
            recommended: true,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-en-us-0.15".into(),
            name: "Vosk Small English (US)".into(),
            language: "en".into(),
            language_name: "English (US)".into(),
            size_mb: 40,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-en-us-0.15.zip".into(),
            description: "Быстрая легковесная модель для американского английского (40 МБ)".into(),
            recommended: true,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-de-0.15".into(),
            name: "Vosk Small German".into(),
            language: "de".into(),
            language_name: "Deutsch".into(),
            size_mb: 45,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-de-0.15.zip".into(),
            description: "Легковесная модель для немецкого языка (45 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-fr-0.22".into(),
            name: "Vosk Small French".into(),
            language: "fr".into(),
            language_name: "Français".into(),
            size_mb: 41,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-fr-0.22.zip".into(),
            description: "Легковесная модель для французского языка (41 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-es-0.42".into(),
            name: "Vosk Small Spanish".into(),
            language: "es".into(),
            language_name: "Español".into(),
            size_mb: 39,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-es-0.42.zip".into(),
            description: "Легковесная модель для испанского языка (39 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-it-0.22".into(),
            name: "Vosk Small Italian".into(),
            language: "it".into(),
            language_name: "Italiano".into(),
            size_mb: 48,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-it-0.22.zip".into(),
            description: "Легковесная модель для итальянского языка (48 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-uk-v3-nano".into(),
            name: "Vosk Small Ukrainian (Nano)".into(),
            language: "uk".into(),
            language_name: "Українська".into(),
            size_mb: 73,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-uk-v3-nano.zip".into(),
            description: "Компактная Nano модель для украинского языка (73 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-tr-0.3".into(),
            name: "Vosk Small Turkish".into(),
            language: "tr".into(),
            language_name: "Türkçe".into(),
            size_mb: 35,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-tr-0.3.zip".into(),
            description: "Легковесная модель для турецкого языка (35 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-pt-0.3".into(),
            name: "Vosk Small Portuguese".into(),
            language: "pt".into(),
            language_name: "Português".into(),
            size_mb: 31,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-pt-0.3.zip".into(),
            description: "Легковесная модель для португальского языка (31 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-pl-0.22".into(),
            name: "Vosk Small Polish".into(),
            language: "pl".into(),
            language_name: "Polski".into(),
            size_mb: 50,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-pl-0.22.zip".into(),
            description: "Легковесная модель для польского языка (50 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-ja-0.22".into(),
            name: "Vosk Small Japanese".into(),
            language: "ja".into(),
            language_name: "日本語".into(),
            size_mb: 48,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-ja-0.22.zip".into(),
            description: "Легковесная модель для японского языка (48 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-cn-0.22".into(),
            name: "Vosk Small Chinese".into(),
            language: "cn".into(),
            language_name: "中文".into(),
            size_mb: 42,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-cn-0.22.zip".into(),
            description: "Легковесная модель для китайского языка (42 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-ko-0.22".into(),
            name: "Vosk Small Korean".into(),
            language: "ko".into(),
            language_name: "한국어".into(),
            size_mb: 82,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-ko-0.22.zip".into(),
            description: "Легковесная модель для корейского языка (82 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-uz-0.22".into(),
            name: "Vosk Small Uzbek".into(),
            language: "uz".into(),
            language_name: "O'zbek".into(),
            size_mb: 49,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-uz-0.22.zip".into(),
            description: "Легковесная модель для узбекского языка (49 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
        ModelInfo {
            id: "vosk-model-small-kz-0.42".into(),
            name: "Vosk Small Kazakh".into(),
            language: "kk".into(),
            language_name: "Қазақ".into(),
            size_mb: 58,
            url: "https://alphacephei.com/vosk/models/vosk-model-small-kz-0.42.zip".into(),
            description: "Легковесная модель для казахского языка (58 МБ)".into(),
            recommended: false,
            downloaded: false,
            active: false,
        },
    ]
}

#[derive(Clone)]
pub struct ModelsManager {
    _base_dir: PathBuf,
    models_dir: PathBuf,
    config_file: PathBuf,
    pub progress: Arc<Mutex<DownloadProgress>>,
    pub cancel_flag: Arc<AtomicBool>,
}

impl ModelsManager {
    pub fn new(base_dir: PathBuf) -> Self {
        let models_dir = base_dir.join("models");
        let config_file = base_dir.join("vosk_config.json");
        let _ = fs::create_dir_all(&models_dir);

        Self {
            _base_dir: base_dir,
            models_dir,
            config_file,
            progress: Arc::new(Mutex::new(DownloadProgress::default())),
            cancel_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Read configuration
    pub fn get_config(&self) -> PluginConfig {
        if let Ok(file) = File::open(&self.config_file) {
            let reader = BufReader::new(file);
            if let Ok(config) = serde_json::from_reader(reader) {
                return config;
            }
        }
        PluginConfig::default()
    }

    /// Get current active model ID
    pub fn get_active_model_id(&self) -> Option<String> {
        self.get_config().active_model_id
    }

    /// Get current download progress
    pub fn get_progress(&self) -> DownloadProgress {
        self.progress.lock().unwrap().clone()
    }

    /// Persist configuration
    pub fn save_config(&self, config: &PluginConfig) -> Result<()> {
        let json = serde_json::to_string_pretty(config)?;
        fs::write(&self.config_file, json)?;
        Ok(())
    }

    /// Check if a model directory is downloaded and contains Vosk files
    pub fn is_model_downloaded(&self, model_id: &str) -> bool {
        let path = self.models_dir.join(model_id);
        if !path.exists() || !path.is_dir() {
            return false;
        }
        self.find_model_root(&path).is_some()
    }

    /// Resolves the actual root folder of the model (handles nested directory extracted from ZIP)
    pub fn find_model_root(&self, path: &Path) -> Option<PathBuf> {
        if !path.exists() || !path.is_dir() {
            return None;
        }

        // Direct check: Vosk model contains at least one of am, conf, graph, final.mdl or ivector
        if path.join("am").exists()
            || path.join("conf").exists()
            || path.join("graph").exists()
            || path.join("final.mdl").exists()
            || path.join("HCLG.fst").exists()
        {
            return Some(path.to_path_buf());
        }

        // Check if there is a single subdirectory with the files
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let sub_path = entry.path();
                if sub_path.is_dir() {
                    if sub_path.join("am").exists()
                        || sub_path.join("conf").exists()
                        || sub_path.join("graph").exists()
                        || sub_path.join("final.mdl").exists()
                        || sub_path.join("HCLG.fst").exists()
                    {
                        return Some(sub_path);
                    }
                }
            }
        }

        // If directory has any files at all, accept it as potential model root
        if let Ok(mut entries) = fs::read_dir(path) {
            if entries.next().is_some() {
                return Some(path.to_path_buf());
            }
        }

        None
    }

    /// List all models: presets + any downloaded custom models
    pub fn list_models(&self) -> Vec<ModelInfo> {
        let config = self.get_config();
        let mut models = preset_models();

        // Mark downloaded and active status for preset models
        for m in &mut models {
            m.downloaded = self.is_model_downloaded(&m.id);
            m.active = config.active_model_id.as_deref() == Some(&m.id);
        }

        // Look for any custom directories in models/
        if let Ok(entries) = fs::read_dir(&self.models_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(dir_name) = path.file_name().and_then(|s| s.to_str()) {
                        // Check if it's not already in preset list
                        if !models.iter().any(|m| m.id == dir_name) {
                            if self.find_model_root(&path).is_some() {
                                models.push(ModelInfo {
                                    id: dir_name.to_string(),
                                    name: dir_name.replace('-', " "),
                                    language: "custom".into(),
                                    language_name: "Пользовательская".into(),
                                    size_mb: 0,
                                    url: "".into(),
                                    description: "Пользовательская модель Vosk".into(),
                                    recommended: false,
                                    downloaded: true,
                                    active: config.active_model_id.as_deref() == Some(dir_name),
                                });
                            }
                        }
                    }
                }
            }
        }

        // If no model is explicitly active, but some models are downloaded, make the first downloaded one active
        let has_active = models.iter().any(|m| m.active && m.downloaded);
        if !has_active {
            if let Some(first_downloaded) = models.iter_mut().find(|m| m.downloaded) {
                first_downloaded.active = true;
                let mut new_config = config;
                new_config.active_model_id = Some(first_downloaded.id.clone());
                let _ = self.save_config(&new_config);
            }
        }

        models
    }

    /// Path to a specific model directory
    #[allow(dead_code)]
    pub fn get_model_path(&self, model_id: &str) -> Option<PathBuf> {
        let path = self.models_dir.join(model_id);
        if let Some(root) = self.find_model_root(&path) {
            return Some(to_short_path(&root));
        }
        None
    }

    /// Path to the active model directory for Vosk engine
    pub fn get_active_model_path(&self) -> Option<PathBuf> {
        let config = self.get_config();
        if let Some(ref id) = config.active_model_id {
            let path = self.models_dir.join(id);
            if let Some(root) = self.find_model_root(&path) {
                return Some(to_short_path(&root));
            }
        }

        // Fallback: look for any downloaded model
        let models = self.list_models();
        for m in models {
            if m.downloaded {
                let path = self.models_dir.join(&m.id);
                if let Some(root) = self.find_model_root(&path) {
                    return Some(to_short_path(&root));
                }
            }
        }

        None
    }

    /// Set a model as active
    pub fn set_active_model(&self, model_id: &str) -> Result<()> {
        if !self.is_model_downloaded(model_id) {
            return Err(anyhow!("Модель {} еще не скачана", model_id));
        }

        let mut config = self.get_config();
        config.active_model_id = Some(model_id.to_string());

        // Also update language if matched
        let presets = preset_models();
        if let Some(preset) = presets.iter().find(|m| m.id == model_id) {
            config.language = preset.language.clone();
        }

        self.save_config(&config)?;
        Ok(())
    }

    /// Delete a model from disk
    pub fn delete_model(&self, model_id: &str) -> Result<()> {
        let path = self.models_dir.join(model_id);
        if path.exists() {
            fs::remove_dir_all(&path)
                .with_context(|| format!("Не удалось удалить директорию модели {:?}", path))?;
        }

        // Remove any leftover zip/tmp
        let zip_path = self.models_dir.join(format!("{}.zip", model_id));
        let _ = fs::remove_file(zip_path);
        let tmp_path = self.models_dir.join(format!("{}.zip.tmp", model_id));
        let _ = fs::remove_file(tmp_path);

        // Update active model if needed
        let mut config = self.get_config();
        if config.active_model_id.as_deref() == Some(model_id) {
            config.active_model_id = None;
            let _ = self.save_config(&config);
        }

        Ok(())
    }

    /// Cancel any currently active download
    pub fn cancel_download(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        let mut prog = self.progress.lock().unwrap();
        *prog = DownloadProgress::default();
    }

    /// Start downloading a model by id or URL in the background
    pub fn start_download(
        &self,
        model_id: String,
        custom_url: Option<String>,
    ) -> Result<()> {
        self.cancel_flag.store(false, Ordering::SeqCst);
        {
            let mut prog = self.progress.lock().unwrap();
            if prog.is_downloading {
                return Err(anyhow!("Загрузка другой модели уже выполняется"));
            }
            prog.is_downloading = true;
            prog.model_id = Some(model_id.clone());
            prog.progress_percent = 0;
            prog.downloaded_bytes = 0;
            prog.total_bytes = 0;
            prog.status = "Подключение к серверу...".into();
            prog.stats_line = "0%".into();
            prog.error = None;
        }

        // Determine URL
        let url = if let Some(u) = custom_url {
            if u.starts_with("http://") || u.starts_with("https://") {
                u
            } else {
                format!("https://alphacephei.com/vosk/models/{}.zip", u)
            }
        } else {
            let presets = preset_models();
            presets
                .iter()
                .find(|m| m.id == model_id)
                .map(|m| m.url.clone())
                .unwrap_or_else(|| {
                    format!("https://alphacephei.com/vosk/models/{}.zip", model_id)
                })
        };

        let manager = self.clone();
        tokio::spawn(async move {
            if let Err(err) = manager.download_and_extract(&model_id, &url).await {
                let mut prog = manager.progress.lock().unwrap();
                prog.is_downloading = false;
                prog.error = Some(err.to_string());
                prog.status = format!("Ошибка: {}", err);
            }
        });

        Ok(())
    }

    async fn download_and_extract(&self, model_id: &str, url: &str) -> Result<()> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(300))
            .build()?;

        {
            let mut prog = self.progress.lock().unwrap();
            prog.status = format!("Загрузка {}...", model_id);
        }

        let res = client
            .get(url)
            .send()
            .await
            .with_context(|| format!("Не удалось скачать модель по адресу {}", url))?;

        if !res.status().is_success() {
            return Err(anyhow!("HTTP error {}: {}", res.status(), url));
        }

        let total_size = res.content_length().unwrap_or(0);
        {
            let mut prog = self.progress.lock().unwrap();
            prog.total_bytes = total_size;
            prog.status = "Скачивание архива...".into();
        }

        let zip_temp = self.models_dir.join(format!("{}.zip.tmp", model_id));
        let mut file = tokio::fs::File::create(&zip_temp).await?;
        let mut stream = res.bytes_stream();
        let mut downloaded: u64 = 0;

        let _start_time = std::time::Instant::now();
        let mut last_calc_time = std::time::Instant::now();
        let mut last_bytes = 0u64;
        let mut current_speed = 0.0f32;

        use tokio::io::AsyncWriteExt;
        while let Some(chunk_res) = stream.next().await {
            if self.cancel_flag.load(Ordering::SeqCst) {
                drop(file);
                let _ = fs::remove_file(&zip_temp);
                let mut prog = self.progress.lock().unwrap();
                *prog = DownloadProgress::default();
                return Ok(());
            }

            let chunk = chunk_res?;
            file.write_all(&chunk).await?;
            downloaded += chunk.len() as u64;

            let elapsed = last_calc_time.elapsed().as_secs_f32();
            if elapsed >= 0.2 {
                let speed_b = (downloaded.saturating_sub(last_bytes)) as f32 / elapsed;
                current_speed = speed_b / (1024.0 * 1024.0);
                last_bytes = downloaded;
                last_calc_time = std::time::Instant::now();
            }

            let mut prog = self.progress.lock().unwrap();
            prog.downloaded_bytes = downloaded;
            if total_size > 0 {
                let pct = (downloaded as f64 / total_size as f64) * 100.0;
                prog.progress_percent = pct.min(100.0) as u8;

                let remaining = total_size.saturating_sub(downloaded);
                let eta_sec = if current_speed > 0.05 {
                    (remaining as f32 / (current_speed * 1024.0 * 1024.0)) as u32
                } else {
                    0
                };
                prog.speed_mb_s = current_speed;
                prog.eta_seconds = eta_sec;
                prog.stats_line = format!("{:.1}% · {:.1} МБ/с · {}с", pct, current_speed, eta_sec);
            }
        }
        file.flush().await?;
        drop(file);

        if self.cancel_flag.load(Ordering::SeqCst) {
            let _ = fs::remove_file(&zip_temp);
            return Ok(());
        }

        // Rename tmp to zip
        let zip_final = self.models_dir.join(format!("{}.zip", model_id));
        let _ = fs::remove_file(&zip_final);
        fs::rename(&zip_temp, &zip_final)?;

        {
            let mut prog = self.progress.lock().unwrap();
            prog.status = "Распаковка модели...".into();
            prog.stats_line = "Распаковка...".into();
            prog.progress_percent = 99;
        }

        // Extract ZIP
        let target_dir = self.models_dir.join(model_id);
        let _ = fs::create_dir_all(&target_dir);

        let zip_file = File::open(&zip_final)?;
        let mut archive = zip::ZipArchive::new(zip_file)?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i)?;
            let outpath = match file.enclosed_name() {
                Some(path) => target_dir.join(path),
                None => continue,
            };

            if file.is_dir() {
                fs::create_dir_all(&outpath)?;
            } else {
                if let Some(p) = outpath.parent() {
                    if !p.exists() {
                        fs::create_dir_all(p)?;
                    }
                }
                let mut outfile = File::create(&outpath)?;
                std::io::copy(&mut file, &mut outfile)?;
            }
        }

        // Clean up zip file
        let _ = fs::remove_file(&zip_final);

        // Set as active if no active model
        let mut config = self.get_config();
        if config.active_model_id.is_none() {
            config.active_model_id = Some(model_id.to_string());
            let presets = preset_models();
            if let Some(p) = presets.iter().find(|m| m.id == model_id) {
                config.language = p.language.clone();
            }
            let _ = self.save_config(&config);
        }

        {
            let mut prog = self.progress.lock().unwrap();
            prog.is_downloading = false;
            prog.progress_percent = 100;
            prog.status = "Модель успешно установлена!".into();
        }

        Ok(())
    }
}

/// Convert a path to Windows 8.3 short path to avoid ANSI/UTF-8 issues in Kaldi C++
#[cfg(target_os = "windows")]
pub fn to_short_path(path: &Path) -> PathBuf {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};

    unsafe extern "system" {
        fn GetShortPathNameW(
            lpszLongPath: *const u16,
            lpszShortPath: *mut u16,
            cchBuffer: u32,
        ) -> u32;
    }

    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut buffer: Vec<u16> = vec![0; 1024];
    let len = unsafe {
        GetShortPathNameW(wide.as_ptr(), buffer.as_mut_ptr(), buffer.len() as u32)
    };

    if len > 0 && (len as usize) < buffer.len() {
        buffer.truncate(len as usize);
        PathBuf::from(OsString::from_wide(&buffer))
    } else {
        path.to_path_buf()
    }
}

#[cfg(not(target_os = "windows"))]
pub fn to_short_path(path: &Path) -> PathBuf {
    path.to_path_buf()
}

