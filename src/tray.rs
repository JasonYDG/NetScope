use crate::platform::{quit_application, show_main_window, TRAY_SHOW_REQUEST};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};

pub struct TrayHandle {
    _icon: tray_icon::TrayIcon,
}

pub fn init_tray() -> Result<TrayHandle, String> {
    let icon = tray_icon::Icon::from_rgba(include_icon_rgba(), ICON_W, ICON_H)
        .map_err(|e| e.to_string())?;

    let menu = Menu::new();
    let show = MenuItem::new("打开 NetScope / Show", true, None);
    let quit = MenuItem::new("退出 / Quit", true, None);
    menu.append(&show).map_err(|e| e.to_string())?;
    menu.append(&PredefinedMenuItem::separator())
        .map_err(|e| e.to_string())?;
    menu.append(&quit).map_err(|e| e.to_string())?;

    let show_id = show.id().clone();
    let quit_id = quit.id().clone();

    let icon = tray_icon::TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("NetScope")
        .with_icon(icon)
        .build()
        .map_err(|e| e.to_string())?;

    // 托盘回调可能在窗口隐藏、UI 循环暂停时触发，必须在此线程直接执行。
    std::thread::spawn(move || {
        let menu_channel = MenuEvent::receiver();
        loop {
            if let Ok(event) = menu_channel.recv() {
                if event.id == show_id {
                    show_main_window();
                    TRAY_SHOW_REQUEST.store(true, std::sync::atomic::Ordering::SeqCst);
                } else if event.id == quit_id {
                    quit_application();
                }
            }
        }
    });

    Ok(TrayHandle { _icon: icon })
}

impl TrayHandle {
    pub fn set_tooltip(&self, text: &str) {
        let _ = self._icon.set_tooltip(Some(text));
    }
}

const ICON_W: u32 = 32;
const ICON_H: u32 = 32;

fn include_icon_rgba() -> Vec<u8> {
    let img = image::load_from_memory(include_bytes!("../assets/icon.png")).expect("tray icon");
    let rgba = image::imageops::resize(
        &img.to_rgba8(),
        ICON_W,
        ICON_H,
        image::imageops::FilterType::Triangle,
    );
    rgba.into_raw()
}
