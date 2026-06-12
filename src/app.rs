use crate::app_icons::{normalize_path, AppIconCache};
use crate::connection::{collect_connections, ConnDirection, ConnectionEntry};
use crate::export::{
    export_connections_csv, export_firewall_brief_txt, export_history_csv, export_history_json,
    export_port_inventory_csv, export_port_inventory_json,
};
use crate::filter::FilterSettings;
use crate::group::{group_connections, AppGroup, AUTO_COLLAPSE_THRESHOLD};
use crate::history::{group_history_by_app, ConnectionHistory};
use crate::i18n::{I18n, Language};
use crate::icon::VERSION;
use crate::platform::{self, TRAY_SHOW_REQUEST};
use crate::port_report::{build_port_inventory, ApplicationPortProfile, PortInventoryReport};
use crate::tray;
use eframe::egui;
use std::collections::HashSet;
use std::sync::atomic::Ordering;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Connections,
    PortInventory,
    History,
    Settings,
}

pub struct NetScopeApp {
    tab: Tab,
    lang: Language,
    all_entries: Vec<ConnectionEntry>,
    port_report: PortInventoryReport,
    filter: FilterSettings,
    last_refresh: Option<String>,
    last_error: Option<String>,
    auto_refresh: bool,
    refresh_interval_secs: f32,
    time_since_refresh: f32,
    status_message: Option<(String, f32)>,
    whitelist_input: String,
    blacklist_input: String,
    selected_app_key: Option<String>,
    icon_cache: AppIconCache,
    last_window_title: Option<String>,
    expanded_groups: HashSet<String>,
    collapsed_groups: HashSet<String>,
    history: ConnectionHistory,
    history_search: String,
    history_expanded: HashSet<String>,
    history_collapsed: HashSet<String>,
    locked_outer_width: i32,
    locked_outer_height: i32,
    last_pixels_per_point: f32,
    window_size_ready: bool,
    size_lock_cooldown: u8,
    ppp_stable_frames: u8,
    tray: Option<tray::TrayHandle>,
}

impl NetScopeApp {
    pub fn new(tray: Option<tray::TrayHandle>) -> Self {
        let lang = Language::detect_default();
        let filter = FilterSettings::default();
        Self {
            tab: Tab::Connections,
            lang,
            all_entries: Vec::new(),
            port_report: build_port_inventory(&[], &filter),
            filter,
            last_refresh: None,
            last_error: None,
            auto_refresh: true,
            refresh_interval_secs: 2.0,
            time_since_refresh: 0.0,
            status_message: None,
            whitelist_input: String::new(),
            blacklist_input: String::new(),
            selected_app_key: None,
            icon_cache: AppIconCache::new(),
            last_window_title: None,
            expanded_groups: HashSet::new(),
            collapsed_groups: HashSet::new(),
            history: ConnectionHistory::load_or_new(),
            history_search: String::new(),
            history_expanded: HashSet::new(),
            history_collapsed: HashSet::new(),
            locked_outer_width: 0,
            locked_outer_height: 0,
            last_pixels_per_point: 1.0,
            window_size_ready: false,
            size_lock_cooldown: 0,
            ppp_stable_frames: 0,
            tray,
        }
    }

    /// 跨屏时锁定窗口物理像素尺寸，避免 egui/winit DPI 换算与 InnerSize 形成反馈环。
    fn stabilize_window_size(&mut self, ctx: &egui::Context) {
        const SIZE_DRIFT_PX: i32 = 4;
        const COOLDOWN_FRAMES: u8 = 6;
        const PPP_STABLE_FRAMES: u8 = 3;

        let ppp = ctx.input(|i| i.pixels_per_point);
        let Some((outer_w, outer_h)) = platform::get_window_outer_size() else {
            return;
        };

        if !self.window_size_ready {
            self.locked_outer_width = outer_w;
            self.locked_outer_height = outer_h;
            self.last_pixels_per_point = ppp;
            self.window_size_ready = true;
            return;
        }

        let ppp_changed = (ppp - self.last_pixels_per_point).abs() > 0.01;
        if ppp_changed {
            self.last_pixels_per_point = ppp;
            self.ppp_stable_frames = 0;
            platform::set_window_outer_size(self.locked_outer_width, self.locked_outer_height);
            self.size_lock_cooldown = COOLDOWN_FRAMES;
            return;
        }

        if self.size_lock_cooldown > 0 {
            self.size_lock_cooldown -= 1;
            self.ppp_stable_frames = 0;
            let dw = (outer_w - self.locked_outer_width).abs();
            let dh = (outer_h - self.locked_outer_height).abs();
            if dw > SIZE_DRIFT_PX || dh > SIZE_DRIFT_PX {
                platform::set_window_outer_size(self.locked_outer_width, self.locked_outer_height);
            }
            return;
        }

        self.ppp_stable_frames = self.ppp_stable_frames.saturating_add(1);
        if self.ppp_stable_frames >= PPP_STABLE_FRAMES {
            let dw = (outer_w - self.locked_outer_width).abs();
            let dh = (outer_h - self.locked_outer_height).abs();
            if dw > SIZE_DRIFT_PX || dh > SIZE_DRIFT_PX {
                self.locked_outer_width = outer_w;
                self.locked_outer_height = outer_h;
            }
        }
    }

    fn handle_tray_and_close(&mut self, ctx: &egui::Context) {
        if TRAY_SHOW_REQUEST.swap(false, Ordering::SeqCst) {
            ctx.request_repaint();
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            platform::hide_main_window();
        }
    }

    fn update_tray_status(&self, i18n: I18n) {
        let tooltip = if self.history.is_recording() {
            i18n.tray_tooltip_recording(self.history.unique_count(), self.filtered_entries().len())
        } else {
            i18n.tray_tooltip_idle(self.filtered_entries().len())
        };
        if let Some(tray) = &self.tray {
            tray.set_tooltip(&tooltip);
        }
    }

    fn is_history_group_expanded(&self, path: &str, count: usize) -> bool {
        if self.history_expanded.contains(path) {
            return true;
        }
        if self.history_collapsed.contains(path) {
            return false;
        }
        count < AUTO_COLLAPSE_THRESHOLD
    }

    fn is_group_expanded(&self, group: &AppGroup) -> bool {
        if self.expanded_groups.contains(&group.key) {
            return true;
        }
        if self.collapsed_groups.contains(&group.key) {
            return false;
        }
        group.connections.len() < AUTO_COLLAPSE_THRESHOLD
    }

    fn toggle_group(&mut self, key: &str, currently_expanded: bool) {
        if currently_expanded {
            self.expanded_groups.remove(key);
            self.collapsed_groups.insert(key.to_string());
        } else {
            self.collapsed_groups.remove(key);
            self.expanded_groups.insert(key.to_string());
        }
    }

    fn i18n(&self) -> I18n {
        I18n::new(self.lang)
    }

    fn refresh(&mut self) {
        let i18n = self.i18n();
        match collect_connections() {
            Ok(entries) => {
                self.all_entries = entries;
                self.history.ingest(&self.all_entries);
                self.port_report = build_port_inventory(&self.all_entries, &self.filter);
                self.last_refresh = Some(chrono::Local::now().format("%H:%M:%S").to_string());
                self.last_error = None;
            }
            Err(e) => {
                self.last_error = Some(i18n.err_read_sockets(&e));
            }
        }
    }

    fn filtered_entries(&self) -> Vec<&ConnectionEntry> {
        self.filter.apply(&self.all_entries)
    }

    fn collect_icon_paths(&self) -> Vec<String> {
        let mut paths = HashSet::new();
        for entry in &self.all_entries {
            if !entry.process_path.is_empty() {
                paths.insert(entry.process_path.clone());
            }
        }
        for record in self.history.records.values() {
            if !record.process_path.is_empty() {
                paths.insert(record.process_path.clone());
            }
        }
        for app in &self.port_report.applications {
            if !app.process_path.is_empty() {
                paths.insert(app.process_path.clone());
            }
        }
        let mut paths: Vec<_> = paths.into_iter().collect();
        paths.sort_by_key(|path| normalize_path(path));
        paths
    }

    fn clear_process_focus(&mut self) {
        self.filter.process_whitelist.clear();
        self.whitelist_input.clear();
        self.port_report = build_port_inventory(&self.all_entries, &self.filter);
    }

    fn app_key(app: &ApplicationPortProfile) -> String {
        if !app.process_path.is_empty() {
            normalize_path(&app.process_path)
        } else {
            app.process_name.to_lowercase()
        }
    }

    fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some((msg.into(), 4.0));
    }

    fn export_with_dialog<F>(&mut self, default_name: &str, export_fn: F)
    where
        F: FnOnce(&std::path::Path) -> Result<(), String>,
    {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name(default_name)
            .save_file()
        {
            let i18n = self.i18n();
            match export_fn(&path) {
                Ok(()) => self.set_status(i18n.exported(&path.display().to_string())),
                Err(e) => self.last_error = Some(e),
            }
        }
    }
}

impl eframe::App for NetScopeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let i18n = self.i18n();

        let window_title = i18n.window_title(VERSION);
        if self.last_window_title.as_deref() != Some(window_title.as_str()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(window_title.clone()));
            self.last_window_title = Some(window_title);
        }

        self.stabilize_window_size(ctx);
        self.handle_tray_and_close(ctx);

        if self.all_entries.is_empty() && self.last_error.is_none() {
            self.refresh();
        }

        let icon_paths = self.collect_icon_paths();
        self.icon_cache.queue_preload(&icon_paths);
        self.icon_cache.process_pending(ctx, 2);

        let dt = ctx.input(|i| i.unstable_dt);
        self.time_since_refresh += dt;
        if self.auto_refresh && self.time_since_refresh >= self.refresh_interval_secs {
            self.refresh();
            self.time_since_refresh = 0.0;
        }

        if let Some((_, ref mut ttl)) = self.status_message {
            *ttl -= dt;
            if *ttl <= 0.0 {
                self.status_message = None;
            }
        }

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(i18n.app_heading(VERSION));
                ui.separator();
                ui.selectable_value(&mut self.tab, Tab::Connections, i18n.tab_connections());
                ui.selectable_value(&mut self.tab, Tab::PortInventory, i18n.tab_port_inventory());
                ui.selectable_value(&mut self.tab, Tab::History, i18n.tab_history());
                ui.selectable_value(&mut self.tab, Tab::Settings, i18n.tab_settings());
                ui.separator();
                if ui.button(i18n.refresh_now()).clicked() {
                    self.refresh();
                    self.time_since_refresh = 0.0;
                }
                ui.checkbox(&mut self.auto_refresh, i18n.auto_refresh());
                let mut recording = self.history.is_recording();
                if ui
                    .checkbox(&mut recording, i18n.recording_enabled())
                    .changed()
                {
                    self.history.set_recording(recording);
                }
                ui.separator();
                ui.label(i18n.language());
                ui.selectable_value(&mut self.lang, Language::Zh, Language::Zh.label());
                ui.selectable_value(&mut self.lang, Language::En, Language::En.label());
            });
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let filtered = self.filtered_entries();
                ui.label(i18n.status_summary(
                    self.all_entries.len(),
                    filtered.len(),
                    self.port_report.summary.application_count,
                ));
                if let Some(t) = &self.last_refresh {
                    ui.separator();
                    ui.label(i18n.updated_at(t));
                }
                if let Some((msg, _)) = &self.status_message {
                    ui.separator();
                    ui.colored_label(egui::Color32::from_rgb(80, 180, 80), msg);
                }
                if self.history.is_recording() {
                    ui.separator();
                    ui.colored_label(
                        egui::Color32::from_rgb(220, 60, 60),
                        i18n.recording_on_status(self.history.unique_count()),
                    );
                }
                if let Some(err) = &self.last_error {
                    ui.separator();
                    ui.colored_label(egui::Color32::RED, err);
                }
            });
        });

        self.update_tray_status(i18n);

        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            Tab::Connections => self.show_connections(ui),
            Tab::PortInventory => self.show_port_inventory(ui),
            Tab::History => self.show_history(ui),
            Tab::Settings => self.show_settings(ui),
        });

        let repaint_ms = if self.tab == Tab::History { 2000 } else { 500 };
        ctx.request_repaint_after(std::time::Duration::from_millis(repaint_ms));
    }
}

impl NetScopeApp {
    fn show_connections(&mut self, ui: &mut egui::Ui) {
        let i18n = self.i18n();

        ui.horizontal(|ui| {
            ui.label(i18n.search());
            ui.text_edit_singleline(&mut self.filter.search_query);
            ui.separator();
            ui.checkbox(&mut self.filter.hide_system_processes, i18n.hide_system());
            ui.checkbox(&mut self.filter.established_only, i18n.established_only());
            ui.checkbox(&mut self.filter.hide_localhost, i18n.hide_localhost());
            if ui.button(i18n.export_connections()).clicked() {
                let entries: Vec<&ConnectionEntry> = self.filtered_entries();
                let snapshot: Vec<ConnectionEntry> = entries.into_iter().cloned().collect();
                let export_i18n = i18n;
                self.export_with_dialog("connections.csv", move |path| {
                    let refs: Vec<&ConnectionEntry> = snapshot.iter().collect();
                    export_connections_csv(path, &refs, export_i18n)
                });
            }
        });

        if !self.filter.process_whitelist.is_empty() {
            let focus_name = self.filter.process_whitelist.join(", ");
            ui.horizontal(|ui| {
                ui.colored_label(
                    egui::Color32::from_rgb(220, 160, 60),
                    i18n.focusing_on(&focus_name),
                );
                if ui.button(i18n.show_all()).clicked() {
                    self.clear_process_focus();
                }
            });
        }

        ui.add_space(6.0);
        self.port_report = build_port_inventory(&self.all_entries, &self.filter);

        let entries: Vec<ConnectionEntry> = self.filtered_entries().into_iter().cloned().collect();
        let groups = group_connections(entries);
        let mut focus_process: Option<String> = None;

        ui.horizontal(|ui| {
            if ui.button(i18n.expand_all()).clicked() {
                self.collapsed_groups.clear();
                self.expanded_groups = groups.iter().map(|g| g.key.clone()).collect();
            }
            if ui.button(i18n.collapse_all()).clicked() {
                self.expanded_groups.clear();
                self.collapsed_groups = groups.iter().map(|g| g.key.clone()).collect();
            }
        });

        ui.add_space(4.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            for group in &groups {
                let expanded = self.is_group_expanded(group);
                let header_id = ui.make_persistent_id(&group.key);

                egui::Frame::group(ui.style())
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let toggle = ui
                                .add(
                                    egui::Button::new(if expanded { "▼" } else { "▶" })
                                        .frame(false),
                                )
                                .clicked();
                            if toggle {
                                let key = group.key.clone();
                                let exp = expanded;
                                self.toggle_group(&key, exp);
                            }

                            self.icon_cache.show_icon(ui, &group.process_path, 20.0);

                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.strong(&group.process_name);
                                    ui.label(format!("PID {}", group.pid));
                                    ui.separator();
                                    ui.label(i18n.conn_count(group.connections.len()));
                                });
                                if !expanded {
                                    let preview = group.remote_preview(3);
                                    if !preview.is_empty() {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                egui::RichText::new(i18n.remote_preview_label())
                                                    .weak(),
                                            );
                                            for (i, target) in preview.iter().enumerate() {
                                                if i > 0 {
                                                    ui.label(egui::RichText::new("·").weak());
                                                }
                                                ui.label(
                                                    egui::RichText::new(target).weak().small(),
                                                );
                                            }
                                            let remaining = group
                                                .connections
                                                .iter()
                                                .filter(|c| c.remote_port > 0)
                                                .count()
                                                .saturating_sub(preview.len());
                                            if remaining > 0 {
                                                ui.label(
                                                    egui::RichText::new(
                                                        i18n.more_connections(remaining),
                                                    )
                                                    .weak()
                                                    .small(),
                                                );
                                            }
                                        });
                                    }
                                    if !group.process_path.is_empty() {
                                        ui.label(
                                            egui::RichText::new(truncate(&group.process_path, 80))
                                                .weak()
                                                .small(),
                                        );
                                    }
                                }
                            });

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button(i18n.focus_app()).clicked() {
                                        focus_process = Some(group.process_name.clone());
                                    }
                                },
                            );
                        });

                        if expanded {
                            ui.add_space(4.0);
                            ui.separator();
                            ui.add_space(4.0);

                            egui::Grid::new(egui::Id::new(("conn_sub", &group.key)))
                                .num_columns(5)
                                .spacing([14.0, 3.0])
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.strong(i18n.col_direction());
                                    ui.strong(i18n.col_protocol());
                                    ui.strong(i18n.col_local());
                                    ui.strong(i18n.col_remote());
                                    ui.strong(i18n.col_state());
                                    ui.end_row();

                                    for entry in &group.connections {
                                        direction_label(ui, i18n, entry.direction());
                                        ui.label(&entry.protocol);
                                        ui.label(format!(
                                            "{}:{}",
                                            entry.local_addr, entry.local_port
                                        ));
                                        if entry.remote_port > 0 {
                                            ui.label(format!(
                                                "{}:{}",
                                                entry.remote_addr, entry.remote_port
                                            ));
                                        } else {
                                            ui.label("-");
                                        }
                                        ui.label(&entry.state);
                                        ui.end_row();
                                    }
                                });

                            if !group.process_path.is_empty() {
                                ui.add_space(2.0);
                                ui.label(egui::RichText::new(&group.process_path).weak().small());
                            }
                        }
                    });

                ui.add_space(4.0);
                let _ = header_id;
            }
        });

        if let Some(name) = focus_process {
            self.filter.process_whitelist = vec![name.clone()];
            self.whitelist_input = name;
            self.port_report = build_port_inventory(&self.all_entries, &self.filter);
        }
    }

    fn show_port_inventory(&mut self, ui: &mut egui::Ui) {
        let i18n = self.i18n();
        self.port_report = build_port_inventory(&self.all_entries, &self.filter);

        let selected_still_exists = self.selected_app_key.as_ref().is_some_and(|selected| {
            self.port_report
                .applications
                .iter()
                .any(|app| Self::app_key(app) == *selected)
        });
        if !selected_still_exists {
            self.selected_app_key = self.port_report.applications.first().map(Self::app_key);
        }

        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(i18n.port_inventory_hint())
                        .color(egui::Color32::from_gray(100)),
                );
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if ui.button(i18n.export_json()).clicked() {
                        let report = self.port_report.clone();
                        let export_i18n = i18n;
                        self.export_with_dialog("firewall-ports.json", move |path| {
                            export_port_inventory_json(path, &report, export_i18n)
                        });
                    }
                    if ui.button(i18n.export_csv()).clicked() {
                        let report = self.port_report.clone();
                        let export_i18n = i18n;
                        self.export_with_dialog("firewall-ports.csv", move |path| {
                            export_port_inventory_csv(path, &report, export_i18n)
                        });
                    }
                    if ui.button(i18n.export_txt()).clicked() {
                        let report = self.port_report.clone();
                        let export_i18n = i18n;
                        self.export_with_dialog("firewall-ports.txt", move |path| {
                            export_firewall_brief_txt(path, &report, export_i18n)
                        });
                    }
                });

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(i18n.host_label(&self.port_report.hostname)).weak(),
                    );
                    ui.separator();
                    ui.label(
                        egui::RichText::new(i18n.generated_label(&self.port_report.generated_at))
                            .weak(),
                    );
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    stat_chip(
                        ui,
                        i18n.stat_apps(self.port_report.summary.application_count),
                        egui::Color32::from_rgb(59, 130, 246),
                    );
                    ui.add_space(6.0);
                    stat_chip(
                        ui,
                        i18n.stat_listen_ports(self.port_report.summary.total_listen_ports),
                        egui::Color32::from_rgb(34, 197, 94),
                    );
                    ui.add_space(6.0);
                    stat_chip(
                        ui,
                        i18n.stat_outbound_targets(self.port_report.summary.total_outbound_targets),
                        egui::Color32::from_rgb(249, 115, 22),
                    );
                });
            });

        ui.add_space(10.0);

        let split_height = ui.available_height();
        ui.allocate_ui(egui::vec2(ui.available_width(), split_height), |ui| {
            egui::SidePanel::left("port_inv_sidebar")
                .resizable(true)
                .default_width(300.0)
                .min_width(260.0)
                .max_width(420.0)
                .show_inside(ui, |ui| {
                    ui.add_space(6.0);
                    ui.heading(i18n.app_list());
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for app in &self.port_report.applications {
                            let app_key = Self::app_key(app);
                            let selected =
                                self.selected_app_key.as_deref() == Some(app_key.as_str());
                            let fill = if selected {
                                egui::Color32::from_rgb(219, 234, 254)
                            } else {
                                egui::Color32::TRANSPARENT
                            };
                            let stroke = if selected {
                                egui::Stroke::new(1.5, egui::Color32::from_rgb(59, 130, 246))
                            } else {
                                egui::Stroke::NONE
                            };

                            let response = egui::Frame::new()
                                .fill(fill)
                                .stroke(stroke)
                                .inner_margin(egui::Margin::symmetric(10, 8))
                                .corner_radius(6.0)
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        self.icon_cache.show_icon(ui, &app.process_path, 28.0);
                                        ui.add_space(4.0);
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(&app.process_name).strong(),
                                            );
                                            ui.add_space(2.0);
                                            ui.horizontal(|ui| {
                                                badge(
                                                    ui,
                                                    &i18n.badge_inbound(app.listen_ports.len()),
                                                    egui::Color32::from_rgb(34, 197, 94),
                                                );
                                                ui.add_space(4.0);
                                                badge(
                                                    ui,
                                                    &i18n
                                                        .badge_outbound(app.outbound_targets.len()),
                                                    egui::Color32::from_rgb(249, 115, 22),
                                                );
                                            });
                                        });
                                    });
                                })
                                .response
                                .interact(egui::Sense::click());

                            if response.clicked() {
                                self.selected_app_key = Some(app_key);
                            }
                            ui.add_space(6.0);
                        }
                    });
                });

            egui::CentralPanel::default()
                .frame(
                    egui::Frame::default()
                        .inner_margin(egui::Margin::symmetric(16, 12))
                        .fill(ui.style().visuals.panel_fill),
                )
                .show_inside(ui, |ui| {
                    self.show_port_inventory_detail(ui, i18n);
                });
        });
    }

    fn show_port_inventory_detail(&mut self, ui: &mut egui::Ui, i18n: I18n) {
        let Some(selected_key) = self.selected_app_key.as_deref() else {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.3);
                ui.label(
                    egui::RichText::new(i18n.select_app_hint())
                        .size(16.0)
                        .weak(),
                );
            });
            return;
        };

        let app = match self
            .port_report
            .applications
            .iter()
            .find(|app| Self::app_key(app) == selected_key)
        {
            Some(app) => app.clone(),
            None => return,
        };

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal(|ui| {
                self.icon_cache.show_icon(ui, &app.process_path, 36.0);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.heading(&app.process_name);
                    if !app.process_path.is_empty() {
                        ui.label(egui::RichText::new(&app.process_path).weak().small());
                    }
                });
            });

            ui.add_space(16.0);

            ui.label(
                egui::RichText::new(i18n.inbound_ports())
                    .strong()
                    .size(15.0),
            );
            ui.add_space(6.0);
            if app.listen_ports.is_empty() {
                ui.label(i18n.no_listen_ports());
            } else {
                egui::Frame::group(ui.style())
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        egui::Grid::new("inbound_grid")
                            .num_columns(3)
                            .spacing([24.0, 6.0])
                            .striped(true)
                            .show(ui, |ui| {
                                ui.strong(i18n.col_protocol());
                                ui.strong(i18n.col_port());
                                ui.strong(i18n.col_bind());
                                ui.end_row();
                                for p in &app.listen_ports {
                                    ui.label(&p.protocol);
                                    ui.label(p.port.to_string());
                                    ui.label(&p.bind_address);
                                    ui.end_row();
                                }
                            });
                    });
            }

            ui.add_space(16.0);

            ui.label(
                egui::RichText::new(i18n.outbound_targets())
                    .strong()
                    .size(15.0),
            );
            ui.add_space(6.0);
            if app.outbound_targets.is_empty() {
                ui.label(i18n.no_outbound());
            } else {
                egui::Frame::group(ui.style())
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        egui::Grid::new("outbound_grid")
                            .num_columns(4)
                            .spacing([20.0, 6.0])
                            .striped(true)
                            .show(ui, |ui| {
                                ui.strong(i18n.col_protocol());
                                ui.strong(i18n.col_remote_host());
                                ui.strong(i18n.col_port());
                                ui.strong(i18n.col_connections());
                                ui.end_row();
                                for t in &app.outbound_targets {
                                    ui.label(&t.protocol);
                                    ui.label(&t.remote_host);
                                    ui.label(t.remote_port.to_string());
                                    ui.label(t.connection_count.to_string());
                                    ui.end_row();
                                }
                            });
                    });
            }

            if !app.firewall_rules.ingress_allow.is_empty()
                || !app.firewall_rules.egress_allow.is_empty()
            {
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new(i18n.suggested_rules())
                        .strong()
                        .size(15.0),
                );
                ui.add_space(6.0);
                egui::Frame::group(ui.style())
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        for rule in &app.firewall_rules.ingress_allow {
                            ui.label(i18n.rule_ingress(rule));
                        }
                        for rule in &app.firewall_rules.egress_allow {
                            ui.label(i18n.rule_egress(rule));
                        }
                    });
            }
        });
    }

    fn show_history(&mut self, ui: &mut egui::Ui) {
        let i18n = self.i18n();

        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(i18n.history_hint()).color(egui::Color32::from_gray(100)),
                );
                ui.add_space(8.0);
                ui.label(i18n.history_summary(
                    self.history.unique_count(),
                    self.history.total_hits(),
                    &self.history.session_started,
                ));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let mut recording = self.history.is_recording();
                    if ui
                        .checkbox(&mut recording, i18n.recording_enabled())
                        .changed()
                    {
                        self.history.set_recording(recording);
                    }
                    if ui.button(i18n.export_history_csv()).clicked() {
                        let history = self.history.clone();
                        let export_i18n = i18n;
                        self.export_with_dialog("connection-history.csv", move |path| {
                            export_history_csv(path, &history, export_i18n)
                        });
                    }
                    if ui.button(i18n.export_history_json()).clicked() {
                        let history = self.history.clone();
                        let export_i18n = i18n;
                        self.export_with_dialog("connection-history.json", move |path| {
                            export_history_json(path, &history, export_i18n)
                        });
                    }
                    if ui.button(i18n.clear_history()).clicked() {
                        self.history.clear();
                        self.history_expanded.clear();
                        self.history_collapsed.clear();
                    }
                });
            });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(i18n.search());
            ui.text_edit_singleline(&mut self.history_search);
        });
        ui.add_space(6.0);

        let records: Vec<_> = self
            .history
            .records_for_filter(&self.history_search)
            .into_iter()
            .cloned()
            .collect();
        if records.is_empty() {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(i18n.history_empty()).weak());
            });
            return;
        }

        let groups = group_history_by_app(records);
        let mut toggle_key: Option<(String, bool)> = None;

        egui::ScrollArea::vertical().show(ui, |ui| {
            for (name, path, recs) in &groups {
                let expanded = self.is_history_group_expanded(path, recs.len());

                ui.push_id(path, |ui| {
                    egui::Frame::group(ui.style())
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(if expanded { "▼" } else { "▶" })
                                            .frame(false),
                                    )
                                    .clicked()
                                {
                                    toggle_key = Some((path.clone(), expanded));
                                }
                                self.icon_cache.show_icon(ui, path, 24.0);
                                ui.vertical(|ui| {
                                    ui.strong(name);
                                    ui.label(
                                        egui::RichText::new(i18n.conn_count(recs.len()))
                                            .weak()
                                            .small(),
                                    );
                                });
                            });

                            if expanded {
                                ui.add_space(6.0);
                                ui.separator();
                                ui.add_space(4.0);
                                egui::Grid::new(egui::Id::new(("hist", path.as_str())))
                                    .num_columns(8)
                                    .spacing([14.0, 4.0])
                                    .striped(true)
                                    .show(ui, |ui| {
                                        ui.strong(i18n.col_protocol());
                                        ui.strong(i18n.col_direction());
                                        ui.strong(i18n.col_local());
                                        ui.strong(i18n.col_remote());
                                        ui.strong(i18n.col_first_seen());
                                        ui.strong(i18n.col_last_seen());
                                        ui.strong(i18n.col_hit_count());
                                        ui.strong(i18n.col_state());
                                        ui.end_row();

                                        for r in recs {
                                            ui.label(&r.protocol);
                                            ui.label(&r.direction);
                                            ui.label(format!("{}:{}", r.local_addr, r.local_port));
                                            if r.remote_port > 0 {
                                                ui.label(format!(
                                                    "{}:{}",
                                                    r.remote_addr, r.remote_port
                                                ));
                                            } else {
                                                ui.label("-");
                                            }
                                            ui.label(&r.first_seen);
                                            ui.label(&r.last_seen);
                                            ui.label(r.hit_count.to_string());
                                            ui.label(&r.state);
                                            ui.end_row();
                                        }
                                    });
                            }
                        });
                    ui.add_space(6.0);
                });
            }
        });

        if let Some((key, was_expanded)) = toggle_key {
            if was_expanded {
                self.history_expanded.remove(&key);
                self.history_collapsed.insert(key);
            } else {
                self.history_collapsed.remove(&key);
                self.history_expanded.insert(key);
            }
        }
    }

    fn show_settings(&mut self, ui: &mut egui::Ui) {
        let i18n = self.i18n();

        ui.heading(i18n.settings_title());
        ui.add_space(8.0);

        ui.label(i18n.language());
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.lang, Language::Zh, Language::Zh.label());
            ui.selectable_value(&mut self.lang, Language::En, Language::En.label());
        });

        ui.add_space(8.0);
        ui.checkbox(
            &mut self.filter.hide_system_processes,
            i18n.hide_system_detail(),
        );
        ui.checkbox(
            &mut self.filter.established_only,
            i18n.established_only_detail(),
        );
        ui.checkbox(
            &mut self.filter.hide_localhost,
            i18n.hide_localhost_detail(),
        );
        ui.checkbox(&mut self.filter.hide_listening, i18n.hide_listening());

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(i18n.refresh_interval());
            ui.add(egui::Slider::new(&mut self.refresh_interval_secs, 1.0..=30.0).step_by(1.0));
        });

        ui.add_space(12.0);
        ui.heading(i18n.whitelist_title());
        ui.label(i18n.whitelist_hint());
        ui.text_edit_singleline(&mut self.whitelist_input);
        if ui.button(i18n.apply_whitelist()).clicked() {
            self.filter.process_whitelist = self
                .whitelist_input
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            self.port_report = build_port_inventory(&self.all_entries, &self.filter);
        }

        ui.add_space(8.0);
        ui.heading(i18n.blacklist_title());
        ui.label(i18n.blacklist_hint());
        ui.text_edit_singleline(&mut self.blacklist_input);
        if ui.button(i18n.apply_blacklist()).clicked() {
            self.filter.process_blacklist = self
                .blacklist_input
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            self.port_report = build_port_inventory(&self.all_entries, &self.filter);
        }

        ui.add_space(12.0);
        if ui.button(i18n.reset_filters()).clicked() {
            self.filter = FilterSettings::default();
            self.whitelist_input.clear();
            self.blacklist_input.clear();
            self.port_report = build_port_inventory(&self.all_entries, &self.filter);
        }

        ui.add_space(16.0);
        ui.separator();
        ui.label(i18n.admin_hint());
    }
}

fn direction_label(ui: &mut egui::Ui, i18n: I18n, dir: ConnDirection) {
    let (text, color) = match dir {
        ConnDirection::Outbound => (
            i18n.direction_outbound(),
            egui::Color32::from_rgb(37, 99, 235),
        ),
        ConnDirection::Inbound => (
            i18n.direction_inbound(),
            egui::Color32::from_rgb(234, 88, 12),
        ),
        ConnDirection::Listening => (
            i18n.direction_listening(),
            egui::Color32::from_rgb(22, 163, 74),
        ),
        ConnDirection::Other => (i18n.direction_other(), egui::Color32::GRAY),
    };
    ui.colored_label(color, text);
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max).collect::<String>())
    }
}

fn stat_chip(ui: &mut egui::Ui, text: String, color: egui::Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.12))
        .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.35)))
        .inner_margin(egui::Margin::symmetric(10, 5))
        .corner_radius(12.0)
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).color(color).strong());
        });
}

fn badge(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.15))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .corner_radius(4.0)
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).color(color).small());
        });
}
