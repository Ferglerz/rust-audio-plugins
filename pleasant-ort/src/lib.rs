use std::{path::PathBuf, sync::OnceLock};

fn runtime_path() -> Result<PathBuf, String> {
    #[cfg(target_os = "macos")]
    {
        // SAFETY: dladdr only inspects an address in this loaded image. It fills the
        // initialized Dl_info and its filename remains valid while this image is loaded.
        let mut info: libc::Dl_info = unsafe { std::mem::zeroed() };
        if unsafe { libc::dladdr(runtime_path as *const () as *const _, &mut info) } != 0
            && !info.dli_fname.is_null()
        {
            let path = unsafe { std::ffi::CStr::from_ptr(info.dli_fname) };
            let image = PathBuf::from(path.to_string_lossy().as_ref());
            if let Some(macos) = image
                .parent()
                .filter(|p| p.file_name().is_some_and(|n| n == "MacOS"))
            {
                return Ok(macos.join("../Frameworks/libonnxruntime.dylib"));
            }
        }
        // Cargo tests and unbundled development builds only. Installed bundles always
        // resolve their own Frameworks directory, even when its runtime is missing.
        Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../dereverb/runtime/libonnxruntime.dylib"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        std::env::var_os("ORT_DYLIB_PATH")
            .map(PathBuf::from)
            .ok_or_else(|| "Set ORT_DYLIB_PATH to ONNX Runtime 1.23.2 or later".into())
    }
}

pub fn initialize() -> Result<(), String> {
    static RUNTIME: OnceLock<Result<(), String>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            ort::init_from(runtime_path()?)
                .map_err(|e| e.to_string())?
                .with_name("Pleasant Audio")
                .with_telemetry(false)
                .commit();
            Ok(())
        })
        .clone()
}
