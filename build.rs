fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/padlink.ico");
        res.set("ProductName", "PadLink");
        res.set(
            "FileDescription",
            "PadLink - HP Android jadi Stream Deck untuk PC Windows",
        );
        res.set("CompanyName", "DmsLabs");
        if let Err(e) = res.compile() {
            println!("cargo:warning=winresource skipped: {e}");
        }
    }
}
