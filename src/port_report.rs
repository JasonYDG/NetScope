use crate::connection::ConnectionEntry;
use crate::filter::FilterSettings;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize)]
pub struct PortInventoryReport {
    pub generated_at: String,
    pub hostname: String,
    pub applications: Vec<ApplicationPortProfile>,
    pub summary: FirewallSummary,
}

struct AppAccumulator {
    process_name: String,
    process_path: String,
    pids: BTreeSet<u32>,
    listen_ports: BTreeSet<ListenPort>,
    outbound: BTreeMap<(String, String, u16), u32>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ApplicationPortProfile {
    pub process_name: String,
    pub process_path: String,
    pub pids: Vec<u32>,
    pub listen_ports: Vec<ListenPort>,
    pub outbound_targets: Vec<OutboundTarget>,
    pub firewall_rules: FirewallRuleHints,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct ListenPort {
    pub protocol: String,
    pub port: u16,
    pub bind_address: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct OutboundTarget {
    pub protocol: String,
    pub remote_host: String,
    pub remote_port: u16,
    pub connection_count: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct FirewallRuleHints {
    pub ingress_allow: Vec<String>,
    pub egress_allow: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FirewallSummary {
    pub application_count: usize,
    pub total_listen_ports: usize,
    pub total_outbound_targets: usize,
}

pub fn build_port_inventory(
    entries: &[ConnectionEntry],
    filter: &FilterSettings,
) -> PortInventoryReport {
    let filtered: Vec<&ConnectionEntry> = filter.apply_port_inventory(entries);

    let mut apps: BTreeMap<String, AppAccumulator> = BTreeMap::new();

    for entry in filtered {
        let key = if !entry.process_path.is_empty() {
            entry.process_path.clone()
        } else {
            format!("{}:{}", entry.process_name, entry.pid)
        };

        let acc = apps.entry(key).or_insert_with(|| AppAccumulator {
            process_name: entry.process_name.clone(),
            process_path: entry.process_path.clone(),
            pids: BTreeSet::new(),
            listen_ports: BTreeSet::new(),
            outbound: BTreeMap::new(),
        });

        if entry.pid != 0 {
            acc.pids.insert(entry.pid);
        }

        if entry.is_listening() && entry.local_port > 0 {
            acc.listen_ports.insert(ListenPort {
                protocol: entry.protocol.clone(),
                port: entry.local_port,
                bind_address: entry.local_addr.clone(),
            });
        }

        if entry.is_outbound() {
            let key = (
                entry.protocol.clone(),
                entry.remote_addr.clone(),
                entry.remote_port,
            );
            *acc.outbound.entry(key).or_insert(0) += 1;
        }
    }

    let applications: Vec<ApplicationPortProfile> = apps
        .into_values()
        .map(|acc| {
            let pids: Vec<u32> = acc.pids.into_iter().collect();
            let listen_ports: Vec<ListenPort> = acc.listen_ports.into_iter().collect();
            let outbound_targets: Vec<OutboundTarget> = acc
                .outbound
                .into_iter()
                .map(
                    |((protocol, remote_host, remote_port), count)| OutboundTarget {
                        protocol,
                        remote_host,
                        remote_port,
                        connection_count: count,
                    },
                )
                .collect();

            let ingress_allow: Vec<String> = listen_ports
                .iter()
                .map(|p| format!("{}/{}", p.protocol, p.port))
                .collect();

            let egress_allow: Vec<String> = outbound_targets
                .iter()
                .map(|t| format!("{}/{} → {}", t.protocol, t.remote_port, t.remote_host))
                .collect();

            ApplicationPortProfile {
                process_name: acc.process_name,
                process_path: acc.process_path,
                pids,
                listen_ports,
                outbound_targets,
                firewall_rules: FirewallRuleHints {
                    ingress_allow,
                    egress_allow,
                },
            }
        })
        .filter(|app| !app.listen_ports.is_empty() || !app.outbound_targets.is_empty())
        .collect();

    let total_listen_ports: usize = applications.iter().map(|a| a.listen_ports.len()).sum();
    let total_outbound_targets: usize = applications.iter().map(|a| a.outbound_targets.len()).sum();

    let app_count = applications.len();

    PortInventoryReport {
        generated_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        hostname: hostname::get()
            .map(|h| h.to_string_lossy().to_string())
            .unwrap_or_else(|_| "unknown".to_string()),
        applications,
        summary: FirewallSummary {
            application_count: app_count,
            total_listen_ports,
            total_outbound_targets,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(
        protocol: &str,
        local_addr: &str,
        local_port: u16,
        remote_addr: &str,
        remote_port: u16,
        state: &str,
    ) -> ConnectionEntry {
        ConnectionEntry {
            protocol: protocol.to_string(),
            local_addr: local_addr.to_string(),
            local_port,
            remote_addr: remote_addr.to_string(),
            remote_port,
            state: state.to_string(),
            pid: 4242,
            process_name: "app.exe".to_string(),
            process_path: "C:\\Apps\\app.exe".to_string(),
        }
    }

    #[test]
    fn default_filter_keeps_listen_ports_in_port_inventory() {
        let entries = vec![entry("TCP", "0.0.0.0", 8080, "0.0.0.0", 0, "LISTEN")];
        let report = build_port_inventory(&entries, &FilterSettings::default());

        assert_eq!(report.summary.total_listen_ports, 1);
        assert_eq!(report.applications[0].listen_ports[0].port, 8080);
    }

    #[test]
    fn inbound_established_connections_are_not_outbound_targets() {
        let entries = vec![
            entry("TCP", "0.0.0.0", 8080, "0.0.0.0", 0, "LISTEN"),
            entry("TCP", "10.0.0.5", 8080, "10.0.0.10", 55000, "ESTABLISHED"),
        ];
        let report = build_port_inventory(&entries, &FilterSettings::default());

        assert_eq!(report.summary.total_listen_ports, 1);
        assert_eq!(report.summary.total_outbound_targets, 0);
        assert!(report.applications[0].outbound_targets.is_empty());
    }
}
