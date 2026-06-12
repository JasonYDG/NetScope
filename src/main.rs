#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod app_icons;
mod connection;
mod export;
mod filter;
mod fonts;
mod group;
mod history;
mod i18n;
mod icon;
mod platform;
mod port_report;
mod single_instance;
mod tray;

fn main() -> eframe::Result<()> {
    let Some(_instance) = single_instance::AppInstance::acquire() else {
        return Ok(());
    };

    let tray_handle = tray::init_tray().ok();

    let app_icon = icon::load_app_icon();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 720.0])
            .with_min_inner_size([900.0, 500.0])
            .with_resizable(true)
            .with_icon(app_icon),
        ..Default::default()
    };

    eframe::run_native(
        "NetScope",
        options,
        Box::new(|cc| {
            platform::capture_window_handle_from_cc(cc);
            fonts::setup_fonts(&cc.egui_ctx);
            Ok(Box::new(app::NetScopeApp::new(tray_handle)))
        }),
    )
}
