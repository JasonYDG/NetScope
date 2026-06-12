#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Zh,
    En,
}

impl Language {
    pub fn label(self) -> &'static str {
        match self {
            Language::Zh => "中文",
            Language::En => "English",
        }
    }

    pub fn detect_default() -> Self {
        if let Ok(lang) = std::env::var("LANG") {
            if lang.to_lowercase().starts_with("zh") {
                return Language::Zh;
            }
        }
        #[cfg(windows)]
        {
            if let Ok(lang) = std::env::var("LANGUAGE") {
                if lang.to_lowercase().starts_with("zh") {
                    return Language::Zh;
                }
            }
        }
        Language::En
    }
}

#[derive(Clone, Copy)]
pub struct I18n {
    pub lang: Language,
}

impl I18n {
    pub fn new(lang: Language) -> Self {
        Self { lang }
    }

    pub fn window_title(self, version: &str) -> String {
        match self.lang {
            Language::Zh => format!("NetScope v{version} - 应用网络连接监控"),
            Language::En => format!("NetScope v{version} - Application Network Monitor"),
        }
    }

    pub fn app_heading(self, version: &str) -> String {
        format!("NetScope v{version}")
    }

    pub fn tab_connections(self) -> &'static str {
        match self.lang {
            Language::Zh => "连接监控",
            Language::En => "Connections",
        }
    }

    pub fn tab_port_inventory(self) -> &'static str {
        match self.lang {
            Language::Zh => "端口清单",
            Language::En => "Port Inventory",
        }
    }

    pub fn tab_history(self) -> &'static str {
        match self.lang {
            Language::Zh => "连接记录",
            Language::En => "History",
        }
    }

    pub fn tab_settings(self) -> &'static str {
        match self.lang {
            Language::Zh => "过滤设置",
            Language::En => "Filters",
        }
    }

    pub fn recording_enabled(self) -> &'static str {
        match self.lang {
            Language::Zh => "后台记录",
            Language::En => "Recording",
        }
    }

    pub fn history_hint(self) -> &'static str {
        match self.lang {
            Language::Zh => {
                "持续记录出现过的连接及时间，用于捕获间歇性、条件触发的网络活动。后台记录保存原始连接快照，不受当前显示过滤影响。"
            }
            Language::En => {
                "Accumulates connections over time to capture intermittent traffic. Recording stores raw connection snapshots and is not affected by display filters."
            }
        }
    }

    pub fn history_summary(self, unique: usize, hits: u64, started: &str) -> String {
        match self.lang {
            Language::Zh => {
                format!("会话始于 {started} | 累计 {unique} 条唯一连接 | 观测 {hits} 次")
            }
            Language::En => {
                format!("Session since {started} | {unique} unique | {hits} observations")
            }
        }
    }

    pub fn col_first_seen(self) -> &'static str {
        match self.lang {
            Language::Zh => "首次出现",
            Language::En => "First seen",
        }
    }

    pub fn col_last_seen(self) -> &'static str {
        match self.lang {
            Language::Zh => "最近出现",
            Language::En => "Last seen",
        }
    }

    pub fn col_hit_count(self) -> &'static str {
        match self.lang {
            Language::Zh => "观测次数",
            Language::En => "Observations",
        }
    }

    pub fn clear_history(self) -> &'static str {
        match self.lang {
            Language::Zh => "清空记录",
            Language::En => "Clear history",
        }
    }

    pub fn export_history_csv(self) -> &'static str {
        match self.lang {
            Language::Zh => "导出记录 CSV",
            Language::En => "Export history CSV",
        }
    }

    pub fn export_history_json(self) -> &'static str {
        match self.lang {
            Language::Zh => "导出记录 JSON",
            Language::En => "Export history JSON",
        }
    }

    pub fn recording_on_status(self, unique: usize) -> String {
        match self.lang {
            Language::Zh => format!("记录中 · 已累积 {unique} 条"),
            Language::En => format!("Recording · {unique} accumulated"),
        }
    }

    pub fn tray_tooltip_recording(self, unique: usize, active: usize) -> String {
        match self.lang {
            Language::Zh => format!("NetScope | 记录中 | 累积 {unique} | 当前 {active}"),
            Language::En => format!("NetScope | Recording | {unique} saved | {active} active"),
        }
    }

    pub fn tray_tooltip_idle(self, active: usize) -> String {
        match self.lang {
            Language::Zh => format!("NetScope | 当前 {active} 条连接"),
            Language::En => format!("NetScope | {active} active connections"),
        }
    }

    pub fn history_empty(self) -> &'static str {
        match self.lang {
            Language::Zh => "暂无记录，保持软件运行并开启后台记录即可自动累积。",
            Language::En => "No records yet. Keep the app running with recording enabled.",
        }
    }

    pub fn csv_history_headers(self) -> [&'static str; 12] {
        match self.lang {
            Language::Zh => [
                "进程名",
                "可执行路径",
                "协议",
                "方向",
                "本地地址",
                "本地端口",
                "远程地址",
                "远程端口",
                "状态",
                "首次出现",
                "最近出现",
                "观测次数",
            ],
            Language::En => [
                "Process",
                "Executable path",
                "Protocol",
                "Direction",
                "Local address",
                "Local port",
                "Remote address",
                "Remote port",
                "State",
                "First seen",
                "Last seen",
                "Observations",
            ],
        }
    }

    pub fn refresh_now(self) -> &'static str {
        match self.lang {
            Language::Zh => "立即刷新",
            Language::En => "Refresh",
        }
    }

    pub fn auto_refresh(self) -> &'static str {
        match self.lang {
            Language::Zh => "自动刷新",
            Language::En => "Auto refresh",
        }
    }

    pub fn language(self) -> &'static str {
        match self.lang {
            Language::Zh => "语言",
            Language::En => "Language",
        }
    }

    pub fn status_summary(self, total: usize, shown: usize, apps: usize) -> String {
        match self.lang {
            Language::Zh => format!("全部 {total} 条 | 显示 {shown} 条 | 应用 {apps} 个"),
            Language::En => format!("Total {total} | Showing {shown} | Apps {apps}"),
        }
    }

    pub fn updated_at(self, time: &str) -> String {
        match self.lang {
            Language::Zh => format!("更新于 {time}"),
            Language::En => format!("Updated at {time}"),
        }
    }

    pub fn exported(self, path: &str) -> String {
        match self.lang {
            Language::Zh => format!("已导出: {path}"),
            Language::En => format!("Exported: {path}"),
        }
    }

    pub fn search(self) -> &'static str {
        match self.lang {
            Language::Zh => "搜索:",
            Language::En => "Search:",
        }
    }

    pub fn hide_system(self) -> &'static str {
        match self.lang {
            Language::Zh => "隐藏系统进程",
            Language::En => "Hide system processes",
        }
    }

    pub fn established_only(self) -> &'static str {
        match self.lang {
            Language::Zh => "仅 ESTABLISHED",
            Language::En => "ESTABLISHED only",
        }
    }

    pub fn hide_localhost(self) -> &'static str {
        match self.lang {
            Language::Zh => "隐藏本地回环",
            Language::En => "Hide localhost",
        }
    }

    pub fn export_connections(self) -> &'static str {
        match self.lang {
            Language::Zh => "导出连接 CSV",
            Language::En => "Export connections CSV",
        }
    }

    pub fn col_direction(self) -> &'static str {
        match self.lang {
            Language::Zh => "方向",
            Language::En => "Direction",
        }
    }

    pub fn direction_outbound(self) -> &'static str {
        match self.lang {
            Language::Zh => "出站 →",
            Language::En => "Outbound →",
        }
    }

    pub fn direction_inbound(self) -> &'static str {
        match self.lang {
            Language::Zh => "入站 ←",
            Language::En => "Inbound ←",
        }
    }

    pub fn direction_listening(self) -> &'static str {
        match self.lang {
            Language::Zh => "监听 ⊙",
            Language::En => "Listen ⊙",
        }
    }

    pub fn direction_other(self) -> &'static str {
        match self.lang {
            Language::Zh => "其他",
            Language::En => "Other",
        }
    }

    pub fn direction_name(self, direction: &str) -> &'static str {
        match direction {
            "Outbound" => match self.lang {
                Language::Zh => "出站",
                Language::En => "Outbound",
            },
            "Inbound" => match self.lang {
                Language::Zh => "入站",
                Language::En => "Inbound",
            },
            "Listening" => match self.lang {
                Language::Zh => "监听",
                Language::En => "Listening",
            },
            _ => match self.lang {
                Language::Zh => "其他",
                Language::En => "Other",
            },
        }
    }

    pub fn col_protocol(self) -> &'static str {
        match self.lang {
            Language::Zh => "协议",
            Language::En => "Protocol",
        }
    }

    pub fn col_local(self) -> &'static str {
        match self.lang {
            Language::Zh => "本地",
            Language::En => "Local",
        }
    }

    pub fn col_remote(self) -> &'static str {
        match self.lang {
            Language::Zh => "远程",
            Language::En => "Remote",
        }
    }

    pub fn col_state(self) -> &'static str {
        match self.lang {
            Language::Zh => "状态",
            Language::En => "State",
        }
    }

    pub fn focus_app(self) -> &'static str {
        match self.lang {
            Language::Zh => "仅看此应用",
            Language::En => "Focus app",
        }
    }

    pub fn focusing_on(self, name: &str) -> String {
        match self.lang {
            Language::Zh => format!("当前仅显示: {name}"),
            Language::En => format!("Showing only: {name}"),
        }
    }

    pub fn show_all(self) -> &'static str {
        match self.lang {
            Language::Zh => "显示全部",
            Language::En => "Show all",
        }
    }

    pub fn conn_count(self, n: usize) -> String {
        match self.lang {
            Language::Zh => format!("{n} 条连接"),
            Language::En => format!("{n} connections"),
        }
    }

    pub fn expand_all(self) -> &'static str {
        match self.lang {
            Language::Zh => "全部展开",
            Language::En => "Expand all",
        }
    }

    pub fn collapse_all(self) -> &'static str {
        match self.lang {
            Language::Zh => "全部折叠",
            Language::En => "Collapse all",
        }
    }

    pub fn more_connections(self, n: usize) -> String {
        match self.lang {
            Language::Zh => format!("…还有 {n} 条"),
            Language::En => format!("…{n} more"),
        }
    }

    pub fn remote_preview_label(self) -> &'static str {
        match self.lang {
            Language::Zh => "目标:",
            Language::En => "Targets:",
        }
    }

    pub fn port_inventory_hint(self) -> &'static str {
        match self.lang {
            Language::Zh => {
                "按应用汇总端口信息，供网络团队配置防火墙规则。建议在实际使用软件时采集，以获取完整出站目标。"
            }
            Language::En => {
                "Port summary per application for firewall planning. Run target software while collecting to capture full outbound targets."
            }
        }
    }

    pub fn export_json(self) -> &'static str {
        match self.lang {
            Language::Zh => "导出 JSON",
            Language::En => "Export JSON",
        }
    }

    pub fn export_csv(self) -> &'static str {
        match self.lang {
            Language::Zh => "导出 CSV",
            Language::En => "Export CSV",
        }
    }

    pub fn export_txt(self) -> &'static str {
        match self.lang {
            Language::Zh => "导出简报 TXT",
            Language::En => "Export brief TXT",
        }
    }

    pub fn app_list(self) -> &'static str {
        match self.lang {
            Language::Zh => "应用列表",
            Language::En => "Applications",
        }
    }

    pub fn badge_inbound(self, n: usize) -> String {
        match self.lang {
            Language::Zh => format!("入站 {n}"),
            Language::En => format!("In {n}"),
        }
    }

    pub fn badge_outbound(self, n: usize) -> String {
        match self.lang {
            Language::Zh => format!("出站 {n}"),
            Language::En => format!("Out {n}"),
        }
    }

    pub fn stat_apps(self, n: usize) -> String {
        match self.lang {
            Language::Zh => format!("{n} 个应用"),
            Language::En => format!("{n} apps"),
        }
    }

    pub fn stat_listen_ports(self, n: usize) -> String {
        match self.lang {
            Language::Zh => format!("{n} 个入站端口"),
            Language::En => format!("{n} listen ports"),
        }
    }

    pub fn stat_outbound_targets(self, n: usize) -> String {
        match self.lang {
            Language::Zh => format!("{n} 个出站目标"),
            Language::En => format!("{n} outbound targets"),
        }
    }

    pub fn col_remote_host(self) -> &'static str {
        match self.lang {
            Language::Zh => "远程主机",
            Language::En => "Remote host",
        }
    }

    pub fn col_port(self) -> &'static str {
        match self.lang {
            Language::Zh => "端口",
            Language::En => "Port",
        }
    }

    pub fn col_bind(self) -> &'static str {
        match self.lang {
            Language::Zh => "绑定地址",
            Language::En => "Bind address",
        }
    }

    pub fn col_connections(self) -> &'static str {
        match self.lang {
            Language::Zh => "连接数",
            Language::En => "Connections",
        }
    }

    pub fn host_label(self, host: &str) -> String {
        match self.lang {
            Language::Zh => format!("主机 {host}"),
            Language::En => format!("Host {host}"),
        }
    }

    pub fn generated_label(self, time: &str) -> String {
        match self.lang {
            Language::Zh => format!("采集于 {time}"),
            Language::En => format!("Captured {time}"),
        }
    }

    pub fn path_label(self, path: &str) -> String {
        match self.lang {
            Language::Zh => format!("路径: {path}"),
            Language::En => format!("Path: {path}"),
        }
    }

    pub fn inbound_ports(self) -> &'static str {
        match self.lang {
            Language::Zh => "入站端口（防火墙需放行）",
            Language::En => "Inbound ports (allow in firewall)",
        }
    }

    pub fn outbound_targets(self) -> &'static str {
        match self.lang {
            Language::Zh => "出站目标（防火墙需放行）",
            Language::En => "Outbound targets (allow in firewall)",
        }
    }

    pub fn no_listen_ports(self) -> &'static str {
        match self.lang {
            Language::Zh => "无监听端口",
            Language::En => "No listening ports",
        }
    }

    pub fn no_outbound(self) -> &'static str {
        match self.lang {
            Language::Zh => "无活跃出站连接",
            Language::En => "No active outbound connections",
        }
    }

    pub fn suggested_rules(self) -> &'static str {
        match self.lang {
            Language::Zh => "建议规则:",
            Language::En => "Suggested rules:",
        }
    }

    pub fn rule_ingress(self, rule: &str) -> String {
        match self.lang {
            Language::Zh => format!("  [入站] 允许 {rule}"),
            Language::En => format!("  [Ingress] Allow {rule}"),
        }
    }

    pub fn rule_egress(self, rule: &str) -> String {
        match self.lang {
            Language::Zh => format!("  [出站] 允许 {rule}"),
            Language::En => format!("  [Egress] Allow {rule}"),
        }
    }

    pub fn select_app_hint(self) -> &'static str {
        match self.lang {
            Language::Zh => "← 从左侧选择一个应用查看端口详情",
            Language::En => "← Select an application on the left",
        }
    }

    pub fn settings_title(self) -> &'static str {
        match self.lang {
            Language::Zh => "过滤设置",
            Language::En => "Filter settings",
        }
    }

    pub fn hide_system_detail(self) -> &'static str {
        match self.lang {
            Language::Zh => "隐藏系统进程（svchost、System 等）",
            Language::En => "Hide system processes (svchost, System, etc.)",
        }
    }

    pub fn established_only_detail(self) -> &'static str {
        match self.lang {
            Language::Zh => "仅显示 ESTABLISHED 连接",
            Language::En => "Show ESTABLISHED connections only",
        }
    }

    pub fn hide_localhost_detail(self) -> &'static str {
        match self.lang {
            Language::Zh => "隐藏 127.0.0.1 / ::1",
            Language::En => "Hide 127.0.0.1 / ::1",
        }
    }

    pub fn hide_listening(self) -> &'static str {
        match self.lang {
            Language::Zh => "隐藏 LISTEN 状态",
            Language::En => "Hide LISTEN state",
        }
    }

    pub fn refresh_interval(self) -> &'static str {
        match self.lang {
            Language::Zh => "刷新间隔(秒):",
            Language::En => "Refresh interval (sec):",
        }
    }

    pub fn whitelist_title(self) -> &'static str {
        match self.lang {
            Language::Zh => "进程白名单",
            Language::En => "Process whitelist",
        }
    }

    pub fn whitelist_hint(self) -> &'static str {
        match self.lang {
            Language::Zh => "仅显示以下进程（逗号分隔，留空表示不过滤）",
            Language::En => "Show only these processes (comma-separated, empty = no filter)",
        }
    }

    pub fn apply_whitelist(self) -> &'static str {
        match self.lang {
            Language::Zh => "应用白名单",
            Language::En => "Apply whitelist",
        }
    }

    pub fn blacklist_title(self) -> &'static str {
        match self.lang {
            Language::Zh => "进程黑名单",
            Language::En => "Process blacklist",
        }
    }

    pub fn blacklist_hint(self) -> &'static str {
        match self.lang {
            Language::Zh => "额外隐藏的进程（逗号分隔）",
            Language::En => "Additional hidden processes (comma-separated)",
        }
    }

    pub fn apply_blacklist(self) -> &'static str {
        match self.lang {
            Language::Zh => "应用黑名单",
            Language::En => "Apply blacklist",
        }
    }

    pub fn reset_filters(self) -> &'static str {
        match self.lang {
            Language::Zh => "重置所有过滤",
            Language::En => "Reset all filters",
        }
    }

    pub fn admin_hint(self) -> &'static str {
        match self.lang {
            Language::Zh => "提示: 以管理员身份运行可查看全部系统连接的进程归属。",
            Language::En => {
                "Tip: Run as administrator to see process ownership for all connections."
            }
        }
    }

    pub fn err_read_sockets(self, detail: &str) -> String {
        match self.lang {
            Language::Zh => format!("无法读取连接表: {detail}"),
            Language::En => format!("Failed to read socket table: {detail}"),
        }
    }

    // --- export headers ---

    pub fn csv_conn_headers(self) -> [&'static str; 10] {
        match self.lang {
            Language::Zh => [
                "进程名",
                "可执行路径",
                "PID",
                "协议",
                "方向",
                "本地地址",
                "本地端口",
                "远程地址",
                "远程端口",
                "状态",
            ],
            Language::En => [
                "Process",
                "Executable path",
                "PID",
                "Protocol",
                "Direction",
                "Local address",
                "Local port",
                "Remote address",
                "Remote port",
                "State",
            ],
        }
    }

    pub fn csv_port_headers(self) -> [&'static str; 9] {
        match self.lang {
            Language::Zh => [
                "应用名称",
                "可执行路径",
                "PID",
                "规则类型",
                "方向",
                "协议",
                "端口",
                "地址/目标",
                "说明",
            ],
            Language::En => [
                "Application",
                "Executable path",
                "PID",
                "Rule type",
                "Direction",
                "Protocol",
                "Port",
                "Address/Target",
                "Notes",
            ],
        }
    }

    pub fn rule_ingress_type(self) -> &'static str {
        match self.lang {
            Language::Zh => "入站放行",
            Language::En => "Ingress allow",
        }
    }

    pub fn rule_egress_type(self) -> &'static str {
        match self.lang {
            Language::Zh => "出站放行",
            Language::En => "Egress allow",
        }
    }

    pub fn listen_note(self) -> &'static str {
        match self.lang {
            Language::Zh => "应用监听端口，防火墙需允许入站",
            Language::En => "Application listen port; allow inbound in firewall",
        }
    }

    pub fn active_conn_note(self, count: u32) -> String {
        match self.lang {
            Language::Zh => format!("活跃连接 {count} 条"),
            Language::En => format!("{count} active connections"),
        }
    }

    pub fn txt_report_title(self) -> &'static str {
        match self.lang {
            Language::Zh => "NetScope 防火墙端口清单",
            Language::En => "NetScope Firewall Port Inventory",
        }
    }

    pub fn txt_generated(self, time: &str) -> String {
        match self.lang {
            Language::Zh => format!("生成时间: {time}"),
            Language::En => format!("Generated: {time}"),
        }
    }

    pub fn txt_hostname(self, host: &str) -> String {
        match self.lang {
            Language::Zh => format!("主机名: {host}"),
            Language::En => format!("Hostname: {host}"),
        }
    }

    pub fn txt_summary(self, apps: usize, listen: usize, outbound: usize) -> String {
        match self.lang {
            Language::Zh => format!("共 {apps} 个应用，{listen} 个监听端口，{outbound} 个出站目标"),
            Language::En => {
                format!("{apps} apps, {listen} listen ports, {outbound} outbound targets")
            }
        }
    }

    pub fn txt_inbound_section(self) -> &'static str {
        match self.lang {
            Language::Zh => "  入站端口 (需放行):",
            Language::En => "  Inbound ports (allow):",
        }
    }

    pub fn txt_outbound_section(self) -> &'static str {
        match self.lang {
            Language::Zh => "  出站目标 (需放行):",
            Language::En => "  Outbound targets (allow):",
        }
    }

    pub fn txt_bind(self, protocol: &str, port: u16, bind: &str) -> String {
        match self.lang {
            Language::Zh => format!("    - {protocol}/{port} 绑定 {bind}"),
            Language::En => format!("    - {protocol}/{port} bound to {bind}"),
        }
    }

    pub fn txt_outbound_line(self, protocol: &str, host: &str, port: u16, count: u32) -> String {
        match self.lang {
            Language::Zh => format!("    - {protocol} {host}:{port} ({count} 条连接)"),
            Language::En => format!("    - {protocol} {host}:{port} ({count} connections)"),
        }
    }

    pub fn err_create_csv(self, detail: &str) -> String {
        match self.lang {
            Language::Zh => format!("无法创建 CSV: {detail}"),
            Language::En => format!("Failed to create CSV: {detail}"),
        }
    }

    pub fn err_json(self, detail: &str) -> String {
        match self.lang {
            Language::Zh => format!("JSON 序列化失败: {detail}"),
            Language::En => format!("JSON serialization failed: {detail}"),
        }
    }

    pub fn err_create_file(self, detail: &str) -> String {
        match self.lang {
            Language::Zh => format!("无法创建文件: {detail}"),
            Language::En => format!("Failed to create file: {detail}"),
        }
    }

    pub fn err_write(self, detail: &str) -> String {
        match self.lang {
            Language::Zh => format!("写入失败: {detail}"),
            Language::En => format!("Write failed: {detail}"),
        }
    }
}
