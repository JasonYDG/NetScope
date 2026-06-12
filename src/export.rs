use crate::connection::ConnectionEntry;
use crate::history::ConnectionHistory;
use crate::i18n::I18n;
use crate::port_report::PortInventoryReport;
use std::fs::File;
use std::io::Write;
use std::path::Path;

pub fn export_connections_csv(
    path: &Path,
    entries: &[&ConnectionEntry],
    i18n: I18n,
) -> Result<(), String> {
    let mut wtr = csv::Writer::from_path(path).map_err(|e| i18n.err_create_csv(&e.to_string()))?;
    wtr.write_record(i18n.csv_conn_headers())
        .map_err(|e| e.to_string())?;

    for e in entries {
        wtr.write_record([
            &e.process_name,
            &e.process_path,
            &e.pid.to_string(),
            &e.protocol,
            i18n.direction_name(e.direction_key()),
            &e.local_addr,
            &e.local_port.to_string(),
            &e.remote_addr,
            &e.remote_port.to_string(),
            &e.state,
        ])
        .map_err(|e| e.to_string())?;
    }

    wtr.flush().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn export_port_inventory_json(
    path: &Path,
    report: &PortInventoryReport,
    i18n: I18n,
) -> Result<(), String> {
    let json = serde_json::to_string_pretty(report).map_err(|e| i18n.err_json(&e.to_string()))?;
    let mut file = File::create(path).map_err(|e| i18n.err_create_file(&e.to_string()))?;
    file.write_all(json.as_bytes())
        .map_err(|e| i18n.err_write(&e.to_string()))?;
    Ok(())
}

pub fn export_port_inventory_csv(
    path: &Path,
    report: &PortInventoryReport,
    i18n: I18n,
) -> Result<(), String> {
    let mut wtr = csv::Writer::from_path(path).map_err(|e| i18n.err_create_csv(&e.to_string()))?;

    wtr.write_record(i18n.csv_port_headers())
        .map_err(|e| e.to_string())?;

    for app in &report.applications {
        let pids = app
            .pids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(";");
        for lp in &app.listen_ports {
            wtr.write_record([
                &app.process_name,
                &app.process_path,
                &pids,
                i18n.rule_ingress_type(),
                i18n.direction_name("Listening"),
                &lp.protocol,
                &lp.port.to_string(),
                &lp.bind_address,
                i18n.listen_note(),
            ])
            .map_err(|e| e.to_string())?;
        }
        for ot in &app.outbound_targets {
            wtr.write_record([
                &app.process_name,
                &app.process_path,
                &pids,
                i18n.rule_egress_type(),
                i18n.direction_name("Outbound"),
                &ot.protocol,
                &ot.remote_port.to_string(),
                &ot.remote_host,
                &i18n.active_conn_note(ot.connection_count),
            ])
            .map_err(|e| e.to_string())?;
        }
    }

    wtr.flush().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn export_firewall_brief_txt(
    path: &Path,
    report: &PortInventoryReport,
    i18n: I18n,
) -> Result<(), String> {
    let mut lines = vec![
        i18n.txt_report_title().to_string(),
        i18n.txt_generated(&report.generated_at),
        i18n.txt_hostname(&report.hostname),
        String::new(),
        i18n.txt_summary(
            report.summary.application_count,
            report.summary.total_listen_ports,
            report.summary.total_outbound_targets,
        ),
        String::new(),
    ];

    for app in &report.applications {
        lines.push(format!("[{}]", app.process_name));
        if !app.process_path.is_empty() {
            lines.push(i18n.path_label(&app.process_path));
        }
        if !app.listen_ports.is_empty() {
            lines.push(i18n.txt_inbound_section().to_string());
            for p in &app.listen_ports {
                lines.push(i18n.txt_bind(&p.protocol, p.port, &p.bind_address));
            }
        }
        if !app.outbound_targets.is_empty() {
            lines.push(i18n.txt_outbound_section().to_string());
            for t in &app.outbound_targets {
                lines.push(i18n.txt_outbound_line(
                    &t.protocol,
                    &t.remote_host,
                    t.remote_port,
                    t.connection_count,
                ));
            }
        }
        lines.push(String::new());
    }

    let content = lines.join("\n");
    let mut file = File::create(path).map_err(|e| i18n.err_create_file(&e.to_string()))?;
    file.write_all(content.as_bytes())
        .map_err(|e| i18n.err_write(&e.to_string()))?;
    Ok(())
}

pub fn export_history_csv(
    path: &Path,
    history: &ConnectionHistory,
    i18n: I18n,
) -> Result<(), String> {
    let mut wtr = csv::Writer::from_path(path).map_err(|e| i18n.err_create_csv(&e.to_string()))?;
    wtr.write_record(i18n.csv_history_headers())
        .map_err(|e| e.to_string())?;

    for r in history.records_sorted() {
        wtr.write_record([
            &r.process_name,
            &r.process_path,
            &r.protocol,
            i18n.direction_name(&r.direction),
            &r.local_addr,
            &r.local_port.to_string(),
            &r.remote_addr,
            &r.remote_port.to_string(),
            &r.state,
            &r.first_seen,
            &r.last_seen,
            &r.hit_count.to_string(),
        ])
        .map_err(|e| e.to_string())?;
    }

    wtr.flush().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn export_history_json(
    path: &Path,
    history: &ConnectionHistory,
    i18n: I18n,
) -> Result<(), String> {
    let json = serde_json::to_string_pretty(history).map_err(|e| i18n.err_json(&e.to_string()))?;
    let mut file = File::create(path).map_err(|e| i18n.err_create_file(&e.to_string()))?;
    file.write_all(json.as_bytes())
        .map_err(|e| i18n.err_write(&e.to_string()))?;
    Ok(())
}
