// Incrusta el icono de la app en el .exe de Windows (lo que ve el Explorador, la barra de tareas y los accesos).
// En macOS y Linux el icono se gestiona con el bundle (.app) y el lanzador (.desktop) y no se necesita aquí.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon/musicjavi.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon/musicjavi.ico");
        res.set("ProductName", "musicJavi");
        res.set("FileDescription", "musicJavi · Conversor de audio y vídeo");
        res.compile().expect("no se pudo incrustar el icono en el .exe");
    }
}
