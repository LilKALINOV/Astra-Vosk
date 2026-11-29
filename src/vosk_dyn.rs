use std::ffi::{CStr, CString};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::sync::OnceLock;

// Embedded runtime ZIP with libvosk.dll, libgcc_s_seh-1.dll, libstdc++-6.dll, libwinpthread-1.dll
#[allow(dead_code)]
static VOSK_RUNTIME_ZIP: &[u8] = include_bytes!("../lib/windows-x64/vosk_runtime.zip");

#[cfg(target_os = "windows")]
unsafe extern "system" {
    fn LoadLibraryW(lpLibFileName: *const u16) -> *mut std::ffi::c_void;
    fn GetProcAddress(hModule: *mut std::ffi::c_void, lpProcName: *const u8) -> *const std::ffi::c_void;
    fn SetDllDirectoryW(lpPathName: *const u16) -> i32;
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct VoskApi {
    pub set_log_level: unsafe extern "C" fn(log_level: i32),
    pub model_new: unsafe extern "C" fn(model_path: *const i8) -> *mut std::ffi::c_void,
    pub model_free: unsafe extern "C" fn(model: *mut std::ffi::c_void),
    pub recognizer_new: unsafe extern "C" fn(model: *mut std::ffi::c_void, sample_rate: f32) -> *mut std::ffi::c_void,
    pub recognizer_accept_waveform_s: unsafe extern "C" fn(recognizer: *mut std::ffi::c_void, data: *const i16, length: i32) -> i32,
    pub recognizer_result: unsafe extern "C" fn(recognizer: *mut std::ffi::c_void) -> *const i8,
    pub recognizer_partial_result: unsafe extern "C" fn(recognizer: *mut std::ffi::c_void) -> *const i8,
    pub recognizer_final_result: unsafe extern "C" fn(recognizer: *mut std::ffi::c_void) -> *const i8,
    pub recognizer_reset: unsafe extern "C" fn(recognizer: *mut std::ffi::c_void),
    pub recognizer_free: unsafe extern "C" fn(recognizer: *mut std::ffi::c_void),
}

unsafe impl Send for VoskApi {}
unsafe impl Sync for VoskApi {}

static VOSK_API: OnceLock<Option<VoskApi>> = OnceLock::new();

/// Ensure all runtime DLLs are extracted and load libvosk.dll
pub fn get_api() -> Option<&'static VoskApi> {
    VOSK_API.get_or_init(|| init_api()).as_ref()
}

#[cfg(target_os = "windows")]
fn to_wide_chars(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(target_os = "windows")]
fn get_runtime_dir() -> PathBuf {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        PathBuf::from(local_app_data).join("Astra").join("vosk_runtime")
    } else {
        std::env::temp_dir().join("astra_vosk_runtime")
    }
}

#[cfg(target_os = "windows")]
fn ensure_dlls_extracted(runtime_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let main_dll = runtime_dir.join("libvosk.dll");
    if main_dll.exists() {
        return Ok(());
    }

    fs::create_dir_all(runtime_dir)?;
    let cursor = Cursor::new(VOSK_RUNTIME_ZIP);
    let mut archive = zip::ZipArchive::new(cursor)?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = match file.enclosed_name() {
            Some(path) => runtime_dir.join(path),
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
            let mut outfile = fs::File::create(&outpath)?;
            std::io::copy(&mut file, &mut outfile)?;
        }
    }

    Ok(())
}

#[cfg(target_os = "windows")]
fn init_api() -> Option<VoskApi> {
    let runtime_dir = get_runtime_dir();
    let _ = ensure_dlls_extracted(&runtime_dir);

    // Also check current executable directory
    let mut search_paths = vec![runtime_dir];
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            search_paths.push(exe_dir.to_path_buf());
            search_paths.push(exe_dir.join("lib").join("windows-x64"));
        }
    }

    let mut handle = std::ptr::null_mut();

    for dir in &search_paths {
        let dll_path = dir.join("libvosk.dll");
        if dll_path.exists() {
            // Set DLL directory so Windows loader finds companion DLLs (libstdc++-6.dll, etc.)
            let wide_dir = to_wide_chars(&dir.to_string_lossy());
            unsafe {
                SetDllDirectoryW(wide_dir.as_ptr());
            }

            let wide_path = to_wide_chars(&dll_path.to_string_lossy());
            let h = unsafe { LoadLibraryW(wide_path.as_ptr()) };
            if !h.is_null() {
                handle = h;
                break;
            }
        }
    }

    if handle.is_null() {
        // Fallback: try loading directly from PATH
        let wide_name = to_wide_chars("libvosk.dll");
        handle = unsafe { LoadLibraryW(wide_name.as_ptr()) };
    }

    if handle.is_null() {
        eprintln!("Failed to load libvosk.dll from any location");
        return None;
    }

    macro_rules! get_proc {
        ($name:literal) => {
            match unsafe { GetProcAddress(handle, concat!($name, "\0").as_ptr()) } {
                p if !p.is_null() => unsafe { std::mem::transmute(p) },
                _ => {
                    eprintln!("Failed to get symbol: {}", $name);
                    return None;
                }
            }
        };
    }

    let api = VoskApi {
        set_log_level: get_proc!("vosk_set_log_level"),
        model_new: get_proc!("vosk_model_new"),
        model_free: get_proc!("vosk_model_free"),
        recognizer_new: get_proc!("vosk_recognizer_new"),
        recognizer_accept_waveform_s: get_proc!("vosk_recognizer_accept_waveform_s"),
        recognizer_result: get_proc!("vosk_recognizer_result"),
        recognizer_partial_result: get_proc!("vosk_recognizer_partial_result"),
        recognizer_final_result: get_proc!("vosk_recognizer_final_result"),
        recognizer_reset: get_proc!("vosk_recognizer_reset"),
        recognizer_free: get_proc!("vosk_recognizer_free"),
    };

    Some(api)
}

#[cfg(not(target_os = "windows"))]
fn init_api() -> Option<VoskApi> {
    None
}

pub fn set_log_level(level: i32) {
    if let Some(api) = get_api() {
        unsafe { (api.set_log_level)(level) }
    }
}

pub struct Model {
    raw: NonNull<std::ffi::c_void>,
    api: VoskApi,
}

unsafe impl Send for Model {}
unsafe impl Sync for Model {}

impl Model {
    pub fn new(model_path: &str) -> Option<Self> {
        let api = *get_api()?;
        let c_path = CString::new(model_path).ok()?;
        let raw = unsafe { (api.model_new)(c_path.as_ptr()) };
        NonNull::new(raw).map(|raw| Self { raw, api })
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe { (self.api.model_free)(self.raw.as_ptr()) }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DecodingState {
    Running,
    Finalized,
    Failed,
}

pub struct Recognizer {
    raw: NonNull<std::ffi::c_void>,
    api: VoskApi,
}

unsafe impl Send for Recognizer {}
unsafe impl Sync for Recognizer {}

impl Recognizer {
    pub fn new(model: &Model, sample_rate: f32) -> Option<Self> {
        let api = model.api;
        let raw = unsafe { (api.recognizer_new)(model.raw.as_ptr(), sample_rate) };
        NonNull::new(raw).map(|raw| Self { raw, api })
    }

    pub fn accept_waveform(&mut self, data: &[i16]) -> DecodingState {
        let res = unsafe {
            (self.api.recognizer_accept_waveform_s)(
                self.raw.as_ptr(),
                data.as_ptr(),
                data.len() as i32,
            )
        };
        match res {
            1 => DecodingState::Finalized,
            0 => DecodingState::Running,
            _ => DecodingState::Failed,
        }
    }

    pub fn result(&mut self) -> String {
        unsafe {
            let ptr = (self.api.recognizer_result)(self.raw.as_ptr());
            parse_vosk_text(ptr)
        }
    }

    pub fn partial_result(&mut self) -> String {
        unsafe {
            let ptr = (self.api.recognizer_partial_result)(self.raw.as_ptr());
            parse_vosk_partial(ptr)
        }
    }

    pub fn final_result(&mut self) -> String {
        unsafe {
            let ptr = (self.api.recognizer_final_result)(self.raw.as_ptr());
            parse_vosk_text(ptr)
        }
    }

    #[allow(dead_code)]
    pub fn reset(&mut self) {
        unsafe { (self.api.recognizer_reset)(self.raw.as_ptr()) }
    }
}

impl Drop for Recognizer {
    fn drop(&mut self) {
        unsafe { (self.api.recognizer_free)(self.raw.as_ptr()) }
    }
}

unsafe fn parse_vosk_text(ptr: *const i8) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let cstr = unsafe { CStr::from_ptr(ptr) };
    let Ok(json_str) = cstr.to_str() else {
        return String::new();
    };

    // Vosk JSON format: {"text": "hello world"} or {"alternatives": [{"text": "hello world"}]}
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(json_str) {
        if let Some(text) = v.get("text").and_then(|t| t.as_str()) {
            return text.to_string();
        }
        if let Some(arr) = v.get("alternatives").and_then(|a| a.as_array()) {
            if let Some(first) = arr.first().and_then(|item| item.get("text")).and_then(|t| t.as_str()) {
                return first.to_string();
            }
        }
    }
    String::new()
}

unsafe fn parse_vosk_partial(ptr: *const i8) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let cstr = unsafe { CStr::from_ptr(ptr) };
    let Ok(json_str) = cstr.to_str() else {
        return String::new();
    };

    // Vosk JSON format: {"partial": "hello"}
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(json_str) {
        if let Some(partial) = v.get("partial").and_then(|p| p.as_str()) {
            return partial.to_string();
        }
    }
    String::new()
}
