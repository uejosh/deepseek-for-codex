fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        winresource::WindowsResource::new()
            .set("ProductName", "DeepSeek for Codex")
            .set("FileDescription", "DeepSeek for Codex")
            .set_icon("assets/icon.ico")
            .compile()
            .expect("Windows resource compilation failed");
    }
}
