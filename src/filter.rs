use crate::connection::ConnectionEntry;

/// 默认隐藏的系统/服务进程（Windows 常见后台噪音）
pub const DEFAULT_SYSTEM_PROCESSES: &[&str] = &[
    "System",
    "Registry",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "svchost.exe",
    "dwm.exe",
    "RuntimeBroker.exe",
    "SearchIndexer.exe",
    "SearchHost.exe",
    "ShellExperienceHost.exe",
    "sihost.exe",
    "taskhostw.exe",
    "fontdrvhost.exe",
    "dllhost.exe",
    "conhost.exe",
    "WmiPrvSE.exe",
    "MsMpEng.exe",
    "SecurityHealthService.exe",
    "spoolsv.exe",
    "lsm.exe",
    "audiodg.exe",
    "ctfmon.exe",
    "AggregatorHost.exe",
    "backgroundTaskHost.exe",
    "ApplicationFrameHost.exe",
    "Widgets.exe",
    "WidgetService.exe",
    "PhoneExperienceHost.exe",
    "StartMenuExperienceHost.exe",
    "SystemSettings.exe",
    "LockApp.exe",
    "TextInputHost.exe",
    "explorer.exe", // 资源管理器本身连接较多，默认隐藏
];

#[derive(Clone, Debug)]
pub struct FilterSettings {
    pub hide_system_processes: bool,
    pub established_only: bool,
    pub hide_localhost: bool,
    pub hide_listening: bool,
    pub search_query: String,
    pub process_whitelist: Vec<String>,
    pub process_blacklist: Vec<String>,
}

impl Default for FilterSettings {
    fn default() -> Self {
        Self {
            hide_system_processes: true,
            established_only: true,
            hide_localhost: true,
            hide_listening: false,
            search_query: String::new(),
            process_whitelist: Vec::new(),
            process_blacklist: Vec::new(),
        }
    }
}

impl FilterSettings {
    pub fn apply<'a>(&self, entries: &'a [ConnectionEntry]) -> Vec<&'a ConnectionEntry> {
        entries.iter().filter(|e| self.matches(e)).collect()
    }

    pub fn apply_port_inventory<'a>(
        &self,
        entries: &'a [ConnectionEntry],
    ) -> Vec<&'a ConnectionEntry> {
        entries
            .iter()
            .filter(|e| self.matches_port_inventory(e))
            .collect()
    }

    pub fn matches(&self, entry: &ConnectionEntry) -> bool {
        if self.hide_system_processes && entry.is_system_noise() {
            return false;
        }
        if self.established_only && !entry.is_established() {
            return false;
        }
        if self.hide_localhost && entry.involves_localhost() {
            return false;
        }
        if self.hide_listening && entry.is_listening() {
            return false;
        }
        if !self.process_whitelist.is_empty()
            && !self
                .process_whitelist
                .iter()
                .any(|w| entry.process_name.eq_ignore_ascii_case(w))
        {
            return false;
        }
        if self
            .process_blacklist
            .iter()
            .any(|b| entry.process_name.eq_ignore_ascii_case(b))
        {
            return false;
        }
        if !self.search_query.is_empty() {
            let q = self.search_query.to_lowercase();
            let haystack = format!(
                "{} {} {} {} {} {} {}",
                entry.process_name,
                entry.process_path,
                entry.local_addr,
                entry.remote_addr,
                entry.protocol,
                entry.state,
                entry.pid
            )
            .to_lowercase();
            if !haystack.contains(&q) {
                return false;
            }
        }
        true
    }

    pub fn matches_port_inventory(&self, entry: &ConnectionEntry) -> bool {
        if self.hide_system_processes && entry.is_system_noise() {
            return false;
        }
        if self.hide_localhost && entry.involves_localhost() {
            return false;
        }
        if !self.process_whitelist.is_empty()
            && !self
                .process_whitelist
                .iter()
                .any(|w| entry.process_name.eq_ignore_ascii_case(w))
        {
            return false;
        }
        if self
            .process_blacklist
            .iter()
            .any(|b| entry.process_name.eq_ignore_ascii_case(b))
        {
            return false;
        }
        if !self.search_query.is_empty() {
            let q = self.search_query.to_lowercase();
            let haystack = format!(
                "{} {} {} {} {} {} {}",
                entry.process_name,
                entry.process_path,
                entry.local_addr,
                entry.remote_addr,
                entry.protocol,
                entry.state,
                entry.pid
            )
            .to_lowercase();
            if !haystack.contains(&q) {
                return false;
            }
        }
        true
    }
}
