//! Gives the Windows program its icon (the window takes it from there too).
fn main() {
    println!("cargo:rerun-if-changed=assets/aletsch.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/aletsch.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/aletsch.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("the icon could not be put into the program");
    }
}
