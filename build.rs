// Windows exe'sine simge ve dosya bilgisi gömer.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set("ProductName", "Easy Video Shrinker")
            .set("FileDescription", "Easy Video Shrinker - Video & Photo Compressor")
            .set("CompanyName", "Efekan Ünsal")
            .set("LegalCopyright", "Efekan Ünsal");
        res.compile().expect("Windows kaynak dosyası derlenemedi");
    }
}
