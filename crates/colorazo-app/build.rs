//! Windows only: builds the program's name, description, version (and icon) into the .exe, so Explorer's
//! Properties › Details shows them and code signing can check them. Other systems need nothing here.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../packaging/icons/colorazo.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../packaging/icons/colorazo.ico");
    res.set("ProductName", "Colorazo");
    res.set("FileDescription", "Colorazo colour-effects photo editor");
    res.set("LegalCopyright", "Apache License 2.0");
    // FileVersion and ProductVersion come from the workspace version (Cargo.toml).
    res.compile()
        .expect("embedding the Windows version resource (needs rc.exe from the Windows SDK)");
}
