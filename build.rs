//! Gives the Windows program its icon (the window takes it from there too).
fn main() {
    println!("cargo:rerun-if-changed=assets/aletsch.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/aletsch.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // The window library brings a manifest of its own, and Microsoft's linker takes only one:
        // there ours is added to it afterwards (see .github/workflows/release.yml).
        let one_only = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
            && std::env::var_os("CARGO_FEATURE_GUI").is_some();
        let without: &[&str] = if one_only { &["WITHOUT_MANIFEST"] } else { &[] };
        embed_resource::compile("assets/aletsch.rc", without)
            .manifest_optional()
            .expect("the icon could not be put into the program");
    }
}
