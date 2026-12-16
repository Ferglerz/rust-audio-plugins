use std::{env, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var_os("CARGO_FEATURE_VOCAL_PREVIEW").is_none() {
        return;
    }
    println!("cargo:rerun-if-env-changed=VOCAL_MODEL");
    // An explicit, local snapshot keeps model I/O off the audio thread. Never
    // search the filesystem or download weights when a host loads the plugin.
    let out = env::var_os("OUT_DIR").unwrap();
    let target = Path::new(&out).join("vocal.onnx");
    if let Some(path) = env::var_os("VOCAL_MODEL") {
        let path = Path::new(&path);
        assert!(path.is_absolute(), "VOCAL_MODEL must be an absolute path");
        println!("cargo:rerun-if-changed={}", path.display());
        std::fs::copy(path, target).expect("could not embed VOCAL_MODEL");
    } else {
        println!("cargo:warning=Vocal preview has no VOCAL_MODEL. Vocal will use aligned passthrough.");
        std::fs::write(target, []).unwrap();
    }
}
