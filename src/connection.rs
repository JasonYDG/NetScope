use crate::filter::DEFAULT_SYSTEM_PROCESSES;
use netstat2::{get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo};
use std::collections::HashMap;
use sysinfo::{ProcessesToUpdate, System};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnDirection {
    Outbound,
    Inbound,
    Listening,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ConnectionEntry {
    pub protocol: String,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: String,
    pub remote_port: u16,
    pub state: String,
    pub pid: u32,
    pub process_name: String,
    pub process_path: String,
}

impl ConnectionEntry {
    pub fn is_established(&self) -> bool {
        self.state.eq_ignore_ascii_case("ESTABLISHED")
    }

    pub fn is_listening(&self) -> bool {
        self.state.eq_ignore_ascii_case("LISTEN")
    }

    pub fn involves_localhost(&self) -> bool {
        let local = self.local_addr.to_lowercase();
        let remote = self.remote_addr.to_lowercase();
        local.starts_with("127.")
            || local == "::1"
            || local == "0:0:0:0:0:0:0:1"
            || remote.starts_with("127.")
            || remote == "::1"
            || remote == "0:0:0:0:0:0:0:1"
    }

    pub fn is_system_noise(&self) -> bool {
        if self.pid <= 4 {
            return true;
        }
        DEFAULT_SYSTEM_PROCESSES
            .iter()
            .any(|p| self.process_name.eq_ignore_ascii_case(p))
    }

    pub fn is_outbound(&self) -> bool {
        self.direction() == ConnDirection::Outbound
    }

    pub fn direction_key(&self) -> &'static str {
        match self.direction() {
            ConnDirection::Outbound => "Outbound",
            ConnDirection::Inbound => "Inbound",
            ConnDirection::Listening => "Listening",
            ConnDirection::Other => "Other",
        }
    }

    /// 判断连接方向：本地连出 / 远程连入 / 监听等待。
    pub fn direction(&self) -> ConnDirection {
        if self.is_listening() {
            return ConnDirection::Listening;
        }
        if !self.is_established()
            || self.remote_port == 0
            || self.remote_addr.is_empty()
            || self.remote_addr == "*"
            || self.remote_addr == "0.0.0.0"
            || self.remote_addr == "::"
        {
            return ConnDirection::Other;
        }

        const EPHEMERAL: u16 = 49152;
        let local_ephemeral = self.local_port >= EPHEMERAL;
        let remote_ephemeral = self.remote_port >= EPHEMERAL;

        match (local_ephemeral, remote_ephemeral) {
            (true, false) => ConnDirection::Outbound,
            (false, true) => ConnDirection::Inbound,
            (true, true) => ConnDirection::Outbound,
            (false, false) => {
                if self.remote_port <= 1024
                    || matches!(self.remote_port, 80 | 443 | 53 | 8080 | 8443 | 993 | 995)
                {
                    ConnDirection::Outbound
                } else if self.local_port <= 1024 {
                    ConnDirection::Inbound
                } else {
                    ConnDirection::Outbound
                }
            }
        }
    }
}

pub fn collect_connections() -> Result<Vec<ConnectionEntry>, String> {
    let af_flags = AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6;
    let proto_flags = ProtocolFlags::TCP | ProtocolFlags::UDP;

    let sockets = get_sockets_info(af_flags, proto_flags).map_err(|e| e.to_string())?;

    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);
    let process_map = build_process_map(&system);

    let mut entries = Vec::new();
    for socket in sockets {
        let pid = select_stable_pid(&socket.associated_pids, &process_map);
        let (protocol, local_addr, local_port, remote_addr, remote_port, state) =
            match socket.protocol_socket_info {
                ProtocolSocketInfo::Tcp(tcp) => (
                    "TCP".to_string(),
                    tcp.local_addr.to_string(),
                    tcp.local_port,
                    tcp.remote_addr.to_string(),
                    tcp.remote_port,
                    format!("{:?}", tcp.state).to_uppercase(),
                ),
                ProtocolSocketInfo::Udp(udp) => (
                    "UDP".to_string(),
                    udp.local_addr.to_string(),
                    udp.local_port,
                    String::new(),
                    0,
                    if udp.local_port > 0 {
                        "LISTEN".to_string()
                    } else {
                        "UNKNOWN".to_string()
                    },
                ),
            };

        let (process_name, process_path) = process_map
            .get(&pid)
            .cloned()
            .unwrap_or_else(|| ("<unknown>".to_string(), String::new()));

        entries.push(ConnectionEntry {
            protocol,
            local_addr,
            local_port,
            remote_addr,
            remote_port,
            state,
            pid,
            process_name,
            process_path,
        });
    }

    entries.sort_by(|a, b| {
        a.process_name
            .cmp(&b.process_name)
            .then(a.process_path.cmp(&b.process_path))
            .then(a.pid.cmp(&b.pid))
            .then(a.protocol.cmp(&b.protocol))
            .then(a.local_port.cmp(&b.local_port))
            .then(a.local_addr.cmp(&b.local_addr))
            .then(a.remote_port.cmp(&b.remote_port))
            .then(a.remote_addr.cmp(&b.remote_addr))
            .then(a.state.cmp(&b.state))
    });

    Ok(entries)
}

fn select_stable_pid(associated_pids: &[u32], process_map: &HashMap<u32, (String, String)>) -> u32 {
    associated_pids
        .iter()
        .copied()
        .filter(|pid| *pid != 0)
        .filter(|pid| process_map.contains_key(pid))
        .min()
        .or_else(|| {
            associated_pids
                .iter()
                .copied()
                .filter(|pid| *pid != 0)
                .min()
        })
        .unwrap_or(0)
}

fn build_process_map(system: &System) -> HashMap<u32, (String, String)> {
    system
        .processes()
        .iter()
        .map(|(pid, process)| {
            let name = process.name().to_string_lossy().to_string();
            let path = process
                .exe()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            (pid.as_u32(), (name, path))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process_map(pids: &[u32]) -> HashMap<u32, (String, String)> {
        pids.iter()
            .map(|pid| {
                (
                    *pid,
                    (
                        format!("process-{pid}.exe"),
                        format!("C:\\Apps\\process-{pid}.exe"),
                    ),
                )
            })
            .collect()
    }

    #[test]
    fn stable_pid_selection_does_not_depend_on_netstat_order() {
        let processes = process_map(&[42, 8000]);

        assert_eq!(select_stable_pid(&[8000, 42], &processes), 42);
        assert_eq!(select_stable_pid(&[42, 8000], &processes), 42);
    }

    #[test]
    fn stable_pid_selection_prefers_known_processes() {
        let processes = process_map(&[8000]);

        assert_eq!(select_stable_pid(&[42, 8000], &processes), 8000);
    }
}
