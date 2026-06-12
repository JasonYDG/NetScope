# NetScope v1.3.3

Application-focused network connection monitoring for Windows operations and firewall planning.

NetScope helps you:

- See which applications are currently using the network.
- Group inbound listening ports and real outbound targets by application.
- Export firewall port inventories as JSON, CSV, or TXT for review and rule creation.
- Keep a local connection history to capture intermittent network activity.

## Features

| Module | Description |
| --- | --- |
| Connections | Live TCP/UDP socket view grouped by process, with search and display filters. |
| Port Inventory | Per-application listening ports and real outbound targets for firewall planning. |
| History | Background recording of raw connection snapshots, independent of display filters. |
| Filters | Hide system processes, localhost traffic, listening rows, or focus on selected processes. |
| Export | CSV/JSON/TXT exports with PID, direction, endpoint, state, and observation metadata where applicable. |

## Accuracy Notes

- The port inventory is built from collected sockets without being hidden by the `ESTABLISHED only` display filter.
- Established inbound connections are not counted as outbound firewall targets.
- History recording stores raw connection snapshots and is not affected by the current UI filters.
- For best process ownership accuracy, run NetScope as administrator.
- NetScope uses periodic snapshots, so very short-lived connections may still disappear between refreshes.

## Build

Install the [Rust](https://rustup.rs/) toolchain, then run:

```powershell
cargo build --release
```

The release executable is generated at:

```text
target\release\netscope.exe
```

## Run

For complete process ownership data, start NetScope from an elevated PowerShell:

```powershell
.\target\release\netscope.exe
```

The release build runs as a Windows GUI application and does not open a console window.

## Language

The app can switch between **English** and **中文** from the top toolbar or the Filters page.

UI text and CSV/TXT export labels follow the selected language. Chinese rendering uses system fonts on Windows, so no extra font installation is required.

## Firewall Workflow

1. Run the target software on the machine you want to profile.
2. Open the **Port Inventory** page in NetScope.
3. Confirm inbound listening ports and outbound targets.
4. Export `firewall-ports.json`, `firewall-ports.csv`, or `firewall-ports.txt`.
5. Review the file with your network/security team before applying firewall rules.

## Export Formats

- **JSON**: Structured data for automation, including host, application, PID, listening ports, outbound targets, and rule hints.
- **CSV**: Excel-friendly tables. Connection and history exports include direction. Port inventory exports include PID and direction.
- **TXT**: Human-readable firewall brief for tickets, emails, and operational handoff.

## Default Filters

To reduce noise, the UI enables these display filters by default:

- Hide common system processes such as `svchost.exe` and `System`.
- Show `ESTABLISHED` connections only in the Connections view.
- Hide localhost traffic such as `127.0.0.1` and `::1`.

These are display filters. They do not hide listening ports from the Port Inventory and do not affect background history recording.

## Tech Stack

- Rust + egui for a native Windows GUI.
- `netstat2` for socket table collection.
- `sysinfo` for process names and executable paths.
- `csv` and `serde_json` for export files.

## License And Assets

The application icon is based on [Phosphor Icons](https://phosphoricons.com) under the MIT license. See `assets/ICON_LICENSE.txt`.

---

# NetScope v1.3.3 中文说明

NetScope 是面向 Windows 运维和防火墙规划的应用级网络连接监控工具。

NetScope 可以帮助你：

- 查看当前哪些应用正在使用网络。
- 按应用汇总入站监听端口和真实出站目标。
- 导出 JSON、CSV、TXT 格式的防火墙端口清单。
- 在本地持续记录连接历史，用于捕获间歇性网络活动。

## 功能

| 模块 | 说明 |
| --- | --- |
| 连接监控 | 实时显示 TCP/UDP socket，按进程归属分组，支持搜索和显示过滤。 |
| 端口清单 | 按应用汇总监听端口与真实出站目标，用于防火墙规则规划。 |
| 连接记录 | 后台记录原始连接快照，不受当前显示过滤影响。 |
| 过滤设置 | 可隐藏系统进程、本地回环、监听行，也可聚焦指定进程。 |
| 导出 | CSV/JSON/TXT 导出；按场景包含 PID、方向、端点、状态和观测信息。 |

## 精确性说明

- 端口清单不会被 `仅 ESTABLISHED` 显示过滤误伤，因此默认也能统计监听端口。
- 已建立的入站连接不会被统计为出站防火墙目标。
- 后台历史记录保存原始连接快照，不受当前 UI 过滤器影响。
- 建议以管理员身份运行，以获得更完整的进程归属信息。
- NetScope 使用周期性快照采集，极短连接仍可能在两次刷新之间消失。

## 构建

安装 [Rust](https://rustup.rs/) 工具链后执行：

```powershell
cargo build --release
```

Release 可执行文件生成位置：

```text
target\release\netscope.exe
```

## 运行

为获得完整进程归属，建议使用管理员权限 PowerShell 启动：

```powershell
.\target\release\netscope.exe
```

Release 版是 Windows GUI 程序，启动时不会弹出控制台窗口。

## 界面语言

顶部工具栏或“过滤设置”页面可在 **English** 和 **中文** 之间切换。

界面文字和 CSV/TXT 导出标签会跟随所选语言。中文显示依赖 Windows 系统字体，无需额外安装字体。

## 防火墙工作流

1. 在目标机器上运行待分析的软件。
2. 打开 NetScope 的“端口清单”页面。
3. 确认入站监听端口和出站目标。
4. 导出 `firewall-ports.json`、`firewall-ports.csv` 或 `firewall-ports.txt`。
5. 与网络/安全团队复核后再应用防火墙规则。

## 导出格式

- **JSON**：结构化数据，适合自动化处理，包含主机、应用、PID、监听端口、出站目标和规则提示。
- **CSV**：适合 Excel 审阅。连接和历史导出包含方向字段，端口清单导出包含 PID 和方向字段。
- **TXT**：人类可读简报，适合工单、邮件和运维交接。

## 默认过滤

为减少界面噪音，默认启用这些显示过滤：

- 隐藏 `svchost.exe`、`System` 等常见系统进程。
- 在连接监控页面仅显示 `ESTABLISHED` 连接。
- 隐藏 `127.0.0.1` 和 `::1` 等本地回环流量。

这些只是显示过滤，不会隐藏端口清单中的监听端口，也不会影响后台历史记录。

## 技术栈

- Rust + egui：原生 Windows GUI。
- `netstat2`：读取系统 socket 表。
- `sysinfo`：解析进程名和可执行路径。
- `csv` 和 `serde_json`：生成导出文件。

## 许可与素材

应用图标基于 [Phosphor Icons](https://phosphoricons.com)，使用 MIT 许可。详见 `assets/ICON_LICENSE.txt`。
