// Icône et nom de l'exécutable Windows (sans effet sur Mac et Linux)
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Carnet");
        res.set("FileDescription", "Carnet");
        let _ = res.compile();
    }
}
