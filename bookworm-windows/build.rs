fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winresource::WindowsResource::new();
        res.set("CompanyName", "Abhijeet Yadav")
            .set("ProductName", "Bookworm")
            .set("FileDescription", "Bookworm eBook Reader")
            .set("LegalCopyright", "Copyright 2026 Abhijeet Yadav")
            .set("OriginalFilename", "bookworm.exe");

        if let Err(e) = res.compile() {
            eprintln!("winresource error: {e}");
            std::process::exit(1);
        }
    }
}
