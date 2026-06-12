use crate::connection::ConnectionEntry;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionKey {
    pub process_key: String,
    pub protocol: String,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: String,
    pub remote_port: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryRecord {
    pub process_name: String,
    pub process_path: String,
    pub protocol: String,
    #[serde(default = "default_direction")]
    pub direction: String,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: String,
    pub remote_port: u16,
    pub state: String,
    pub first_seen: String,
    pub last_seen: String,
    pub hit_count: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConnectionHistory {
    pub session_started: String,
    pub records: HashMap<ConnectionKey, HistoryRecord>,
    #[serde(default = "default_recording_on")]
    recording_enabled: bool,
}

fn default_recording_on() -> bool {
    true
}

fn default_direction() -> String {
    "Other".to_string()
}

impl ConnectionHistory {
    pub fn load_or_new() -> Self {
        let path = history_file_path();
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(mut h) = serde_json::from_str::<ConnectionHistory>(&data) {
                h.recording_enabled = true;
                return h;
            }
        }
        ConnectionHistory {
            session_started: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            records: HashMap::new(),
            recording_enabled: true,
        }
    }

    pub fn is_recording(&self) -> bool {
        self.recording_enabled
    }

    pub fn set_recording(&mut self, enabled: bool) {
        self.recording_enabled = enabled;
    }

    pub fn ingest(&mut self, entries: &[ConnectionEntry]) {
        if !self.recording_enabled {
            return;
        }

        let now = Local::now();
        let now_str = now.format("%Y-%m-%d %H:%M:%S").to_string();

        for entry in entries {
            let key = connection_key(entry);
            self.records
                .entry(key)
                .and_modify(|r| {
                    r.last_seen = now_str.clone();
                    r.hit_count = r.hit_count.saturating_add(1);
                    r.state = entry.state.clone();
                    r.direction = entry.direction_key().to_string();
                })
                .or_insert_with(|| HistoryRecord {
                    process_name: entry.process_name.clone(),
                    process_path: entry.process_path.clone(),
                    protocol: entry.protocol.clone(),
                    direction: entry.direction_key().to_string(),
                    local_addr: entry.local_addr.clone(),
                    local_port: entry.local_port,
                    remote_addr: entry.remote_addr.clone(),
                    remote_port: entry.remote_port,
                    state: entry.state.clone(),
                    first_seen: now_str.clone(),
                    last_seen: now_str.clone(),
                    hit_count: 1,
                });
        }

        let _ = self.save();
    }

    pub fn records_sorted(&self) -> Vec<&HistoryRecord> {
        let mut list: Vec<&HistoryRecord> = self.records.values().collect();
        list.sort_by(|a, b| b.last_seen.cmp(&a.last_seen));
        list
    }

    pub fn records_for_filter(&self, query: &str) -> Vec<&HistoryRecord> {
        let q = query.trim().to_lowercase();
        self.records_sorted()
            .into_iter()
            .filter(|r| {
                if q.is_empty() {
                    return true;
                }
                let hay = format!(
                    "{} {} {} {} {} {} {} {} {}",
                    r.process_name,
                    r.process_path,
                    r.protocol,
                    r.direction,
                    r.local_addr,
                    r.local_port,
                    r.remote_addr,
                    r.remote_port,
                    r.state
                )
                .to_lowercase();
                hay.contains(&q)
            })
            .collect()
    }

    pub fn unique_count(&self) -> usize {
        self.records.len()
    }

    pub fn total_hits(&self) -> u64 {
        self.records.values().map(|r| r.hit_count as u64).sum()
    }

    pub fn clear(&mut self) {
        self.records.clear();
        self.session_started = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let _ = self.save();
    }

    pub fn save(&self) -> Result<(), String> {
        let path = history_file_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }
}

fn connection_key(entry: &ConnectionEntry) -> ConnectionKey {
    ConnectionKey {
        process_key: if !entry.process_path.is_empty() {
            entry.process_path.clone()
        } else {
            entry.process_name.clone()
        },
        protocol: entry.protocol.clone(),
        local_addr: entry.local_addr.clone(),
        local_port: entry.local_port,
        remote_addr: entry.remote_addr.clone(),
        remote_port: entry.remote_port,
    }
}

pub fn history_file_path() -> PathBuf {
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(appdata).join("NetScope").join("history.json");
        }
    }
    PathBuf::from("history.json")
}

pub fn group_history_by_app(
    records: Vec<HistoryRecord>,
) -> Vec<(String, String, Vec<HistoryRecord>)> {
    let mut map: HashMap<String, (String, Vec<HistoryRecord>)> = HashMap::new();
    for r in records {
        let key = if !r.process_path.is_empty() {
            r.process_path.clone()
        } else {
            r.process_name.clone()
        };
        map.entry(key.clone())
            .or_insert_with(|| (r.process_name.clone(), Vec::new()))
            .1
            .push(r);
    }
    let mut groups: Vec<_> = map.into_iter().collect();
    groups.sort_by(|(a_path, (a_name, a_recs)), (b_path, (b_name, b_recs))| {
        let a_name = a_name.to_lowercase();
        let b_name = b_name.to_lowercase();
        let a_path = a_path.to_lowercase();
        let b_path = b_path.to_lowercase();

        b_recs
            .len()
            .cmp(&a_recs.len())
            .then_with(|| a_name.cmp(&b_name))
            .then_with(|| a_path.cmp(&b_path))
    });
    groups
        .into_iter()
        .map(|(path, (name, recs))| (name, path, recs))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(process_name: &str, process_path: &str, remote_port: u16) -> HistoryRecord {
        HistoryRecord {
            process_name: process_name.to_string(),
            process_path: process_path.to_string(),
            protocol: "TCP".to_string(),
            direction: "Outbound".to_string(),
            local_addr: "127.0.0.1".to_string(),
            local_port: 1000 + remote_port,
            remote_addr: "10.0.0.1".to_string(),
            remote_port,
            state: "ESTABLISHED".to_string(),
            first_seen: "2026-06-06 10:00:00".to_string(),
            last_seen: "2026-06-06 10:00:00".to_string(),
            hit_count: 1,
        }
    }

    #[test]
    fn history_groups_have_stable_tie_break_order() {
        let records = vec![
            record("Zoom", "C:\\Apps\\zoom.exe", 443),
            record("Alpha", "C:\\Apps\\alpha.exe", 443),
            record("Beta", "C:\\Apps\\beta.exe", 443),
        ];

        let groups = group_history_by_app(records);
        let names: Vec<_> = groups.into_iter().map(|(name, _, _)| name).collect();

        assert_eq!(names, vec!["Alpha", "Beta", "Zoom"]);
    }
}
