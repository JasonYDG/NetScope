use eframe::egui;

/// 加载支持中文的系统字体，修复 egui 默认字体无法显示 CJK 导致的乱码。
pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    if let Some((name, data, index)) = load_cjk_font() {
        let mut font_data = egui::FontData::from_owned(data);
        font_data.index = index;
        fonts.font_data.insert(name.clone(), font_data.into());
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, name.clone());
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, name);
    }

    ctx.set_fonts(fonts);
}

fn load_cjk_font() -> Option<(String, Vec<u8>, u32)> {
    #[cfg(windows)]
    {
        let candidates: &[(&str, u32)] = &[
            (r"C:\Windows\Fonts\msyh.ttc", 0),
            (r"C:\Windows\Fonts\msyhbd.ttc", 0),
            (r"C:\Windows\Fonts\simhei.ttf", 0),
            (r"C:\Windows\Fonts\simsun.ttc", 0),
            (r"C:\Windows\Fonts\mingliu.ttc", 0),
        ];
        for (path, index) in candidates {
            if let Ok(data) = std::fs::read(path) {
                return Some(("cjk".to_owned(), data, *index));
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let candidates = [
            "/System/Library/Fonts/PingFang.ttc",
            "/System/Library/Fonts/STHeiti Light.ttc",
            "/Library/Fonts/Arial Unicode.ttf",
        ];
        for path in candidates {
            if let Ok(data) = std::fs::read(path) {
                return Some(("cjk".to_owned(), data, 0));
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let candidates = [
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        ];
        for path in candidates {
            if let Ok(data) = std::fs::read(path) {
                return Some(("cjk".to_owned(), data, 0));
            }
        }
    }

    None
}
