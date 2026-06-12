use eframe::egui;

pub fn load_app_icon() -> egui::IconData {
    let image = image::load_from_memory(include_bytes!("../assets/icon.png")).expect("icon png");
    let image = image.to_rgba8();
    let (width, height) = image.dimensions();
    egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
