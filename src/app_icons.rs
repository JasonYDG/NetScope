use eframe::egui;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;

const ICON_SIZE: u32 = 32;

enum IconState {
    Ready(egui::TextureHandle),
    Failed,
}

pub struct AppIconCache {
    states: HashMap<String, IconState>,
    pending: VecDeque<(String, String)>,
    queued_keys: HashSet<String>,
}

impl AppIconCache {
    pub fn new() -> Self {
        Self {
            states: HashMap::new(),
            pending: VecDeque::new(),
            queued_keys: HashSet::new(),
        }
    }

    pub fn queue_preload(&mut self, paths: &[String]) {
        for path in paths {
            let key = normalize_path(path);
            if self.states.contains_key(&key) {
                continue;
            }
            if !self.queued_keys.insert(key.clone()) {
                continue;
            }
            self.pending.push_back((key, path.clone()));
        }
    }

    /// 每帧最多加载少量图标，避免纹理图集剧烈更新导致闪烁。
    pub fn process_pending(&mut self, ctx: &egui::Context, max_per_frame: usize) {
        for _ in 0..max_per_frame {
            let Some((key, path)) = self.pending.pop_front() else {
                break;
            };
            self.queued_keys.remove(&key);
            if self.states.contains_key(&key) {
                continue;
            }
            match load_icon_pixels(&path, &key) {
                Some(pixels) => {
                    let image = egui::ColorImage::from_rgba_unmultiplied(
                        [ICON_SIZE as usize, ICON_SIZE as usize],
                        &pixels,
                    );
                    let handle =
                        ctx.load_texture(tex_id(&key), image, egui::TextureOptions::LINEAR);
                    self.states.insert(key, IconState::Ready(handle));
                }
                None => {
                    self.states.insert(key, IconState::Failed);
                }
            }
        }
    }

    pub fn show_icon(&self, ui: &mut egui::Ui, path: &str, size: f32) {
        ui.push_id(path, |ui| {
            if path.is_empty() {
                ui.add_space(size);
                return;
            }

            let key = normalize_path(path);
            match self.states.get(&key) {
                Some(IconState::Ready(handle)) => {
                    ui.add(
                        egui::Image::new(handle)
                            .fit_to_exact_size(egui::vec2(size, size))
                            .maintain_aspect_ratio(true),
                    );
                }
                Some(IconState::Failed) | None => {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
                    ui.painter().rect_filled(
                        rect,
                        4.0,
                        ui.style().visuals.widgets.inactive.bg_fill,
                    );
                }
            }
        });
    }
}

pub fn normalize_path(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

fn tex_id(key: &str) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut hasher);
    format!("app_icon_{:016x}", hasher.finish())
}

fn icon_cache_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(appdata).join("NetScope").join("icons");
        }
    }
    PathBuf::from("icons")
}

fn cache_file(key: &str) -> PathBuf {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut hasher);
    icon_cache_dir().join(format!("{:016x}.png", hasher.finish()))
}

fn load_icon_pixels(path: &str, key: &str) -> Option<Vec<u8>> {
    let cache = cache_file(key);
    if cache.exists() {
        if let Ok(bytes) = fs::read(&cache) {
            if let Ok(img) = image::load_from_memory(&bytes) {
                return Some(resize_to_icon(img.to_rgba8()));
            }
        }
    }

    let rgba = load_rgba_from_exe(path)?;
    let resized = resize_to_icon(rgba);
    if let Some(dir) = cache.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Some(img) = image::RgbaImage::from_raw(ICON_SIZE, ICON_SIZE, resized.clone()) {
        let _ = img.save(&cache);
    }
    Some(resized)
}

fn resize_to_icon(rgba: image::RgbaImage) -> Vec<u8> {
    let resized = image::imageops::resize(
        &rgba,
        ICON_SIZE,
        ICON_SIZE,
        image::imageops::FilterType::Triangle,
    );
    resized.into_raw()
}

fn load_rgba_from_exe(path: &str) -> Option<image::RgbaImage> {
    #[cfg(windows)]
    {
        use windows_icons::get_icon_by_path;
        get_icon_by_path(path).ok()
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        None
    }
}
