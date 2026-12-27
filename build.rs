fn main() {
    println!("cargo:rerun-if-changed=assets/kadr.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::path::Path::new("assets/kadr.ico").exists()
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/kadr.ico")
            .set("ProductName", "Kadr")
            .set("FileDescription", "Kadr – grafiki do Google Play");
        if std::env::var("HOST").unwrap().contains("linux") {
            res.set_windres_path("x86_64-w64-mingw32-windres")
                .set_ar_path("x86_64-w64-mingw32-ar");
        }
        res.compile().expect("Błąd zasobów ikony Kadr");
    }
}
