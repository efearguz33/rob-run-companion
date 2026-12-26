fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "ROB RUN Companion");
        res.set("FileDescription", "ROB RUN Standalone Companion Tool");
        res.set("OriginalFilename", "ROBRUN_Companion.exe");
        res.set("LegalCopyright", "MIT License");
        if let Err(err) = res.compile() {
            println!("cargo:warning=Failed to compile Windows resources: {err}");
        }
    }
}
