include!("../../scripts/xtask_post_bundle.rs");

fn main() -> nih_plug_xtask::Result<()> {
    nih_plug_xtask::main()?;
    let mut args = std::env::args().skip(1);
    if !matches!(args.next().as_deref(), Some("bundle" | "bundle-universal")) {
        return Ok(());
    }
    let workspace = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    for arg in args {
        match arg.as_str() {
            "automixer" => bundle_voice_licenses(workspace, "Automixer")?,
            "damian-channel-strip" => bundle_voice_licenses(workspace, "Damian Channel Strip")?,
            "dereverb" => {
                let runtime = workspace.join("pleasant-ort/runtime/libonnxruntime.dylib");
                let licenses = workspace.join("dereverb/licenses");
                post_bundle(
                    workspace,
                    "Dereverb",
                    &[
                        BundleCopy {
                            source: &runtime,
                            dest_dir: "Contents/Frameworks",
                            sign_separately: true,
                        },
                        BundleCopy {
                            source: &licenses,
                            dest_dir: "Contents/Resources/licenses",
                            sign_separately: false,
                        },
                    ],
                )?;
            }
            _ => {}
        }
    }
    Ok(())
}
