fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/oxide.ico");
        res.set("ProductName", "Oxide Browser");
        res.set("FileDescription", "Oxide - Hızlı ve hafif Rust tarayıcı");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Could not embed Windows icon: {e}");
        }
    }
    println!("cargo:rerun-if-changed=assets/oxide.ico");
}
