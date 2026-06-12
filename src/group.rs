use crate::connection::ConnectionEntry;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct AppGroup {
    pub key: String,
    pub process_name: String,
    pub process_path: String,
    pub pid: u32,
    pub connections: Vec<ConnectionEntry>,
}

pub fn group_connections(entries: Vec<ConnectionEntry>) -> Vec<AppGroup> {
    let mut map: BTreeMap<String, AppGroup> = BTreeMap::new();

    for entry in entries {
        let key = if !entry.process_path.is_empty() {
            entry.process_path.clone()
        } else {
            format!("{}:{}", entry.process_name, entry.pid)
        };

        map.entry(key.clone())
            .or_insert_with(|| AppGroup {
                key,
                process_name: entry.process_name.clone(),
                process_path: entry.process_path.clone(),
                pid: entry.pid,
                connections: Vec::new(),
            })
            .connections
            .push(entry);
    }

    let mut groups: Vec<AppGroup> = map.into_values().collect();
    groups.sort_by(|a, b| {
        a.process_name
            .cmp(&b.process_name)
            .then_with(|| a.process_path.cmp(&b.process_path))
            .then_with(|| a.pid.cmp(&b.pid))
    });
    groups
}

pub const AUTO_COLLAPSE_THRESHOLD: usize = 4;

impl AppGroup {
    pub fn remote_preview(&self, max: usize) -> Vec<String> {
        let mut seen = Vec::new();
        for c in &self.connections {
            if c.remote_port == 0 {
                continue;
            }
            let label = format!("{}:{}", c.remote_addr, c.remote_port);
            if !seen.contains(&label) {
                seen.push(label);
            }
            if seen.len() >= max {
                break;
            }
        }
        seen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, path: &str, pid: u32, local_port: u16) -> ConnectionEntry {
        ConnectionEntry {
            protocol: "TCP".to_string(),
            local_addr: "127.0.0.1".to_string(),
            local_port,
            remote_addr: "93.184.216.34".to_string(),
            remote_port: 443,
            state: "ESTABLISHED".to_string(),
            pid,
            process_name: name.to_string(),
            process_path: path.to_string(),
        }
    }

    #[test]
    fn group_order_does_not_change_when_connection_counts_change() {
        let first = group_connections(vec![
            entry("alpha.exe", "C:\\Apps\\alpha.exe", 10, 50001),
            entry("zulu.exe", "C:\\Apps\\zulu.exe", 20, 50002),
            entry("zulu.exe", "C:\\Apps\\zulu.exe", 20, 50003),
            entry("zulu.exe", "C:\\Apps\\zulu.exe", 20, 50004),
        ]);
        let second = group_connections(vec![
            entry("alpha.exe", "C:\\Apps\\alpha.exe", 10, 50001),
            entry("alpha.exe", "C:\\Apps\\alpha.exe", 10, 50005),
            entry("alpha.exe", "C:\\Apps\\alpha.exe", 10, 50006),
            entry("zulu.exe", "C:\\Apps\\zulu.exe", 20, 50002),
        ]);

        let first_names: Vec<_> = first
            .iter()
            .map(|group| group.process_name.as_str())
            .collect();
        let second_names: Vec<_> = second
            .iter()
            .map(|group| group.process_name.as_str())
            .collect();

        assert_eq!(first_names, second_names);
        assert_eq!(first_names, vec!["alpha.exe", "zulu.exe"]);
    }
}
