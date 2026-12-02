# OpenOCD Flash Studio

Rust 原生桌面工具和 CLI。选择调试器、芯片和操作即可运行 OpenOCD，或者导出可独立使用的脚本。固件始终从外部路径读取。重新编译同一路径的 ELF 后，再次运行脚本就会使用新固件。

## 图形界面

![OpenOCD Flash Studio 中文工作台](docs/workbench.png)

拖动左上角芯片 Logo 或顶部工具栏的空白处可以移动窗口，双击可最大化或还原。右侧保留最小化、最大化和关闭按钮，窗口边缘可拖动调整大小。

调试器、芯片、传输协议、操作和预览文件都支持输入筛选。搜索忽略大小写和连字符，可用空格组合关键词。按 ↑ / ↓ 移动，Enter 选中，Esc 关闭。脚本预览按可用宽度换行，行号对应源文件；「复制全文」保留原始内容。

启动 `bin/flash-studio.exe`。在「目标连接」搜索本机的调试器和目标芯片，在「操作设置」选择要执行的任务。「高级连接参数」可以设置传输协议、调试时钟、序列号，以及在加载目标配置前执行的 Tcl，例如 `set DUAL_BANK 1`。默认沿用 OpenOCD 配置库中的传输协议和时钟设置。

- **导出脚本**：填写新目录，生成 CMD、PowerShell、Linux sh、Python 四个启动脚本和三份 Tcl 配置。可以先导出、编译固件后再指定路径。
- **执行**：立即运行当前操作。「运行日志」显示 OpenOCD 输出及退出状态。GDB 服务在后台运行，可用「停止 OpenOCD」结束。
- 选择 ELF、AXF、Intel HEX 或 S-record 时使用镜像内地址。选择 BIN 时需要给出链接地址或分区起始地址。

## CLI

在项目根目录的 PowerShell 中运行：

```powershell
.\bin\flash-cli.exe list adapters --filter stlink
.\bin\flash-cli.exe list targets --filter stm32h7
$hw = @('--adapter', 'interface/stlink.cfg', '--target', 'target/stm32h7x.cfg')

# 导出时只选硬件，固件留到执行时指定
.\bin\flash-cli.exe export @hw --output .\tools\h7

# 也可以直接操作，或在终端预览具体文件
.\bin\flash-cli.exe run @hw --action verify --firmware .\build\app.elf
.\bin\flash-cli.exe preview @hw --format powershell
.\bin\flash-cli.exe export --help
```

`--scripts-dir` 可指定 OpenOCD 的 scripts 目录。`--transport`、`--speed`（kHz）、`--serial` 和可重复的 `--before-target` 用于硬件配置。`--action` 选择默认操作；`--firmware`、`--address`、`--length`、`--read-output`、`--no-verify`、`--no-reset`、`--script`、`--command` 设置其参数。导出时提供的文件路径会保存为本机绝对路径。预览支持 `all/config/hardware/actions/windows/powershell/linux/python`，其中 `config` 对应 `job.cfg`。

## 从外部工程调用脚本

进入自己的固件工程目录，调用刚导出的任意一种入口。运行参数中的相对路径以当前工作目录为基准。未传操作或参数时使用 `job.cfg` 的默认值。

```powershell
.\tools\h7\flash.ps1 flash -Firmware .\build\app.elf
.\tools\h7\flash.ps1 verify -Firmware .\release\app.bin -Address 0x08004000
.\tools\h7\flash.cmd probe
python .\tools\h7\flash.py custom --script .\board\diagnostics.tcl
```

```sh
sh ./tools/h7/flash.sh flash --firmware ./build/app.elf --no-reset
sh ./tools/h7/flash.sh --help
```

四种入口使用相同的操作和选项。参数支持 `--firmware` 和 PowerShell 风格的 `-Firmware`。运行端需要 OpenOCD；环境变量 `OPENOCD` 可指定其可执行文件，`OPENOCD_SCRIPTS` 可指定运行端的配置库。

| 操作 | 运行时参数 | 行为 |
| --- | --- | --- |
| `flash` | `--firmware PATH`，BIN 加 `--address ADDR` | 擦除镜像涉及的区域并写入，默认校验、复位运行 |
| `verify` | 同上 | 复位暂停、校验镜像，目标保持暂停 |
| `erase` | `--address ADDR --length BYTES` | 擦除指定范围，边界按目标芯片扇区对齐 |
| `read` | `--address ADDR --length BYTES --output FILE` | 暂停目标，将内存区间导出到新文件 |
| `reset` / `halt` / `resume` | 无 | 复位运行、暂停、继续运行 |
| `probe` | 无 | 显示目标和 Flash bank |
| `server` | 无 | 启动 OpenOCD 的调试服务，在终端使用 Ctrl+C 停止 |
| `custom` | `--command TCL` 或 `--script FILE`，可重复 | 加载硬件配置后执行指定 Tcl，最后退出 |

地址和长度接受十进制或 `0x` 十六进制，擦除和回读长度须大于零。需要读写目标的自定义 Tcl 可以自行调用 `init`。多行命令或复杂引号建议放入 Tcl 文件。四个入口都返回 OpenOCD 的退出码，可用于构建系统和 CI。

## 扩展

- **硬件配置**在 `flash.cfg`。可独立运行 `openocd -f flash.cfg`，也可在此增加板级配置、GDB 端口或目标参数。
- **任务默认值**在 `job.cfg`。脚本运行时参数优先于这里的设置。
- **操作实现**在 `actions.tcl`。导出后可以直接编辑。临时操作可用 `custom --script FILE`。在本项目新增内置操作时，更新 `src/lib.rs` 的 `Action`、`templates/actions.tcl` 的参数校验和执行分支，以及需要显示的 GUI 字段。四种启动脚本共享同一份 Tcl。

## 构建与验证

```sh
cargo build --release --locked
cargo test --release --locked
cargo build --release --locked --no-default-features --bin flash-cli
```

构建产物在 `target/release/`。可用 `python tests/smoke.py target/release/flash-cli.exe` 做 Windows 端到端测试；Linux 将最后的路径改为 `target/release/flash-cli`。测试使用本机 OpenOCD 解析和执行脚本，并用 Tcl 模拟硬件命令。Linux GUI 需要 OpenGL、桌面环境和 CJK 字体。

命令参考 [OpenOCD Flash Commands](https://openocd.org/doc/html/Flash-Commands.html) 和 [OpenOCD General Commands](https://openocd.org/doc/html/General-Commands.html)。
