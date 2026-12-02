<p align="center">
  <img src="assets/flash-studio.png" alt="OpenOCD Flash Studio Logo" width="112" height="112" />
</p>

<h1 align="center">OpenOCD Flash Studio</h1>

<p align="center">
  <strong>用 Rust 打造的嵌入式 OpenOCD 烧录与调试工作台（GUI + CLI）</strong><br/>
  自动识别本机 OpenOCD 调试器、芯片与开发板配置，一键直连执行或导出跨平台可独立运行的烧录 / GDB 调试脚本包。
</p>

<p align="center">
  <img alt="Version" src="https://img.shields.io/badge/version-0.3.0-006954?style=flat-square" />
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024_Edition-0E8068?style=flat-square" />
  <img alt="Platform" src="https://img.shields.io/badge/Platform-Windows_%7C_Linux-1B272D?style=flat-square" />
  <img alt="Scripts" src="https://img.shields.io/badge/Export-PS1_%7C_CMD_%7C_SH_%7C_Python-2B4D44?style=flat-square" />
</p>

---

## 界面预览

| 浅色工作台 | 深色工作台 |
| :---: | :---: |
| ![浅色工作台](docs/workbench.png) | ![深色工作台](docs/workbench-dark.png) |

---

## 核心特性

- **双入口同等能力**：原生桌面端 `flash-studio`（基于 `eframe/egui`）+ 无界面命令行 `flash-cli`，共用同一套配置扫描、参数校验与脚本生成核心。
- **自动扫描 OpenOCD 配置库**：自动发现本机 OpenOCD 的 `interface/`（调试器）、`target/`（目标芯片）与 `board/`（预设开发板）配置，所有列表支持忽略大小写与连字符的模糊搜索及键盘导航（`↑`/`↓`/`Enter`/`Esc`）。
- **全芯片通用自动复位回退**：默认「自动」复位模式下先按芯片默认配置连接；若遇到低功耗（如 Zephyr/FreeRTOS WFI/Sleep）或 SWD 被占用导致 `init` / `examination` 失败，GUI、CLI 与导出的 4 种脚本都会自动切换为 `connect_assert_srst`（复位下连接）重试一次，无需每次手动排查。
- **按操作分目录导出，互不覆盖**：导出到同一根目录（如 `openocd-scripts/`）时，自动按操作隔离到 `flash/`、`debug/`、`verify/`、`erase/`、`read/` 等子目录；支持重复导出原地覆盖更新，且每个子目录自包含 `PowerShell (.ps1)`、`Windows (.cmd)`、`Linux (.sh)`、`Python (.py)` 四种跨平台启动脚本与可编辑 Tcl 配置。
- **外部固件引用，重新编译即用**：导出包只引用外部固件路径（支持 `ELF` / `AXF` / `HEX` / `S19` / `BIN`），工程重新编译后直接运行同一条命令即可烧录最新固件。
- **开箱即用的 GDB 调试服务**：`debug/` 脚本启动 OpenOCD 时自动完成连接、目标识别检查与 `reset halt`，就绪后监听 `3333`（GDB）、`4444`（Telnet）、`6666`（Tcl），可直接对接 `arm-none-eabi-gdb`、Zed、VS Code Cortex-Debug、CLion 等调试器。
- **原生体验与配置记忆**：Windows 11 原生 DWM 圆角窗口与嵌入式 `.exe` 图标、一键明暗主题切换、大窗口自适应铺满布局与悬浮细滚动条，以及跨平台配置自动持久化（下次打开自动恢复上次硬件、固件、路径与主题）。

---

## 快速开始

### 1. 下载预编译安装包（推荐）

前往 [GitHub Releases](https://github.com/lilinng-163/openocd-flash-studio/releases) 下载 `openocd-flash-studio-v0.3.0-windows-x64.zip`，解压后直接运行：

- 图形界面：`flash-studio.exe`
- 命令行工具：`flash-cli.exe`

> 运行端需已安装 OpenOCD 并加入 `PATH`（或通过环境变量 `OPENOCD` 指定可执行文件路径、`OPENOCD_SCRIPTS` 指定配置库路径）。

### 2. 图形界面使用流程

1. 启动 `flash-studio.exe`，顶部会自动加载本机 OpenOCD 配置库（也可点击「选择目录」手动指定）。
2. 在「目标连接」选择 **调试器 + 芯片**（例如 `interface/stlink.cfg` + `target/stm32f4x.cfg`），或切换到 **预设开发板**（例如 `board/stm32f4discovery.cfg`）。
3. 在「操作设置」选择操作（烧录固件、校验固件、GDB 调试服务、擦除区域、回读内存、复位/暂停/继续、探测目标、自定义 Tcl）并填写对应参数。
4. 点击右下角 **导出脚本** 生成跨平台独立脚本包，或点击 **执行** 立即运行并在右侧「运行日志」查看实时输出。

---

## 导出的目录结构与外部工程调用

在同一根目录（如 `openocd-scripts`）依次导出「烧录固件」和「GDB 调试服务」后，目录结构如下：

```text
openocd-scripts/
├── flash/                  # 烧录固件（自包含，可单独拷贝）
│   ├── flash.ps1           # PowerShell 入口
│   ├── flash.cmd           # Windows 批处理入口
│   ├── flash.sh            # Linux / macOS Shell 入口
│   ├── flash.py            # 跨平台 Python 入口（带类型注解）
│   ├── flash.cfg           # 硬件配置（调试器 / 芯片 / 开发板 / 复位 / 时钟）
│   ├── job.cfg             # 任务默认参数
│   └── actions.tcl         # 共享 OpenOCD Tcl 执行引擎
└── debug/                  # GDB 调试服务（与 flash/ 互不覆盖）
    ├── debug.ps1 / .cmd / .sh / .py
    ├── flash.cfg / job.cfg / actions.tcl
```

在你的固件工程根目录直接调用任意入口（运行时参数优先级高于 `job.cfg` 默认值）：

```powershell
# 使用导出时的默认配置一键烧录
.\openocd-scripts\flash\flash.ps1

# 启动 GDB 调试服务（监听 localhost:3333）
.\openocd-scripts\debug\debug.ps1

# 运行时临时覆盖固件、操作或参数
.\openocd-scripts\flash\flash.ps1 verify -Firmware .\release\app.bin -Address 0x08004000
.\openocd-scripts\flash\flash.cmd probe
python .\openocd-scripts\flash\flash.py custom --script .\board\diagnostics.tcl
```

```sh
# Linux / macOS
sh ./openocd-scripts/flash/flash.sh flash --firmware ./build/app.elf --no-reset
sh ./openocd-scripts/flash/flash.sh --help
```

### 支持的操作一览

| 操作 | 导出子目录 | 运行时参数 | 行为说明 |
| :--- | :--- | :--- | :--- |
| `flash` | `flash/` | `--firmware PATH`（BIN 加 `--address ADDR`） | 擦除涉及扇区并写入固件，默认写后校验并复位运行，输出字节数与速率 |
| `verify` | `verify/` | 同上 | 复位暂停并逐字节校验固件 |
| `erase` | `erase/` | `--address ADDR --length BYTES` | 擦除指定地址范围（按扇区对齐） |
| `read` | `read/` | `--address ADDR --length BYTES --output FILE` | 暂停目标并将指定内存区间导出为新 `.bin` 文件 |
| `server` | `debug/` | 无 | 启动 GDB（`3333`）/ Telnet（`4444`）/ Tcl（`6666`）调试服务并 `reset halt` 就绪 |
| `probe` | `probe/` | 无 | 打印目标核状态与 Flash Bank 信息 |
| `reset` / `halt` / `resume` | 同名目录 | 无 | 复位运行、暂停目标、继续运行 |
| `custom` | `custom/` | `--command TCL` / `--script FILE`（可重复） | 加载硬件配置后执行自定义 Tcl |

---

## CLI 用法

```powershell
# 搜索本机 OpenOCD 配置
.\flash-cli.exe list adapters --filter stlink
.\flash-cli.exe list targets  --filter stm32f4
.\flash-cli.exe list boards   --filter discovery

# 方式一：调试器 + 芯片导出烧录包与调试包
.\flash-cli.exe export --adapter interface/stlink.cfg --target target/stm32f4x.cfg `
  --action flash --firmware .\build\app.elf --output .\openocd-scripts

.\flash-cli.exe export --adapter interface/stlink.cfg --target target/stm32f4x.cfg `
  --action server --output .\openocd-scripts

# 方式二：直接使用 OpenOCD 预设开发板
.\flash-cli.exe export --board board/stm32f4discovery.cfg --firmware .\build\app.elf --output .\openocd-scripts

# 直接执行或预览单个脚本
.\flash-cli.exe run --adapter interface/stlink.cfg --target target/stm32f4x.cfg --action probe
.\flash-cli.exe preview --adapter interface/stlink.cfg --target target/stm32f4x.cfg --format powershell
```

常用参数：`--scripts-dir`、`--transport`、`--reset-mode`（`auto` / `connect_under_reset` / `srst_only` / `srst_nogate` / `software`）、`--speed`（kHz）、`--serial`、`--before-target`、`--no-verify`、`--no-reset`。

---

## 从源码构建与测试

需要 Rust 工具链（Edition 2024）；Windows 嵌入 `.exe` 图标会自动调用 `llvm-rc` 或 Windows SDK `rc.exe`。

```sh
# 运行单元测试与集成测试
cargo test --locked

# 构建 Release 版本（GUI + CLI）
cargo build --release --locked

# 仅构建无界面 CLI（适合 Linux 服务器 / CI）
cargo build --release --locked --no-default-features --bin flash-cli

# 运行端到端脚本测试（使用本机 OpenOCD + 无硬件 Tcl 模拟目标）
python tests/smoke.py target/release/flash-cli.exe
```

构建产物位于 `target/release/flash-studio` 与 `target/release/flash-cli`。

### 使用 Docker 构建与运行

无需在宿主机安装 Rust 工具链，提供多阶段 [Dockerfile](Dockerfile)：

```sh
# 1. 构建默认 CLI 运行镜像（内置 OpenOCD 配置库）
docker build -t openocd-flash-studio .

# 列出镜像内 OpenOCD 支持的开发板 / 芯片
docker run --rm openocd-flash-studio list boards --filter stm32f4

# 挂载当前工程目录，直接导出跨平台烧录与调试脚本包
docker run --rm -v "$PWD:/work" openocd-flash-studio export \
  --adapter interface/stlink.cfg --target target/stm32f4x.cfg \
  --action flash --firmware ./build/app.elf --output ./openocd-scripts

# 2. 编译并提取 Linux 版 GUI + CLI 二进制到宿主机 ./dist-linux 目录
docker build --target export --output ./dist-linux .
```

---

## 扩展与定制

- **调整硬件配置**：直接编辑导出目录中的 `flash.cfg`（可独立执行 `openocd -f flash.cfg`）。
- **调整默认参数**：直接编辑 `job.cfg`。
- **扩展内置动作**：编辑 `actions.tcl` 即可实时生效；如需新增官方动作，更新 `src/lib.rs` 的 `Action`、`templates/actions.tcl` 与 `src/gui.rs` 表单字段。
- **命令参考**：[OpenOCD Flash Commands](https://openocd.org/doc/html/Flash-Commands.html) · [OpenOCD General Commands](https://openocd.org/doc/html/General-Commands.html)
