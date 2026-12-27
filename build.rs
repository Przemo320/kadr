fn main() {
    println!("cargo:rerun-if-changed=assets/kadr.ico");
    println!("cargo:rerun-if-env-changed=KADR_APP_VERSION");
    let ver = std::env::var("KADR_APP_VERSION")
        .ok()
        .map(|s| s.trim().trim_start_matches(['v', 'V']).to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
    println!("cargo:rustc-env=KADR_APP_VERSION={ver}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::path::Path::new("assets/kadr.ico").exists()
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/kadr.ico")
            .set("ProductName", "Kadr")
            .set("FileDescription", "Kadr – grafiki do Google Play")
            .set("ProductVersion", &ver)
            .set("FileVersion", &ver);
        if std::env::var("HOST").unwrap().contains("linux") {
            res.set_windres_path("x86_64-w64-mingw32-windres")
                .set_ar_path("x86_64-w64-mingw32-ar");
        }
        res.compile().expect("Błąd zasobów ikony Kadr");
    }
}
