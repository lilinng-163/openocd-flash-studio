# OpenOCD Flash Studio

用 Rust 编写的中文图形工具和命令行工具。从已安装的 OpenOCD 配置库选择调试器和目标芯片，预览烧录配置，一次导出 Windows、Linux 和 Python 三种启动脚本。运行导出的脚本时才会连接调试器并烧录。

## 图形界面

启动 `flash-studio.exe`。在调试器和芯片下拉框中输入关键词即可筛选，列表中的名称对应实际的 `interface/` 和 `target/` 配置文件。工具优先读取 `OPENOCD_SCRIPTS`，也会从 PATH 中的 OpenOCD 安装位置及 Linux 常用路径查找。使用厂商版 OpenOCD 时，可通过「选择目录」指定其 `scripts` 目录。

选择固件后，ELF、AXF、Intel HEX 和 S-record 使用镜像内地址。原始 BIN 必须填写起始地址，请使用该固件的链接地址或分区地址。时钟单位为 kHz，留空会使用配置文件的设置。传输协议默认为自动，手动选择时应与当前驱动支持的名称一致。默认启用写后校验和复位运行。

选择一个新的输出目录，或点击「浏览」选择父目录并编辑末级目录名。点击「导出烧录包」后可以将整个目录复制到另一台机器。

## CLI

下列 PowerShell 示例从项目根目录运行。Linux 中使用编译得到的 `flash-cli`，参数相同。

```powershell
.\bin\flash-cli.exe list adapters --filter stlink
.\bin\flash-cli.exe list targets --filter stm32h7

$job = @('--adapter', 'interface/stlink.cfg', '--target', 'target/stm32h7x.cfg', '--firmware', '.\build\app.elf', '--speed', '1000')
.\bin\flash-cli.exe preview @job --format config
.\bin\flash-cli.exe export @job --output .\dist\h7-flash
```

换成 BIN 时，将固件路径改为 BIN 文件并传入 `--address 0x08000000`（示例地址）。可选参数包括 `--transport`、`--serial`、`--no-verify`、`--no-reset` 和全局 `--scripts-dir`。预览支持 `config`、`windows`、`linux`、`python` 和 `all`。完整参数见 `flash-cli export --help`。

## 使用烧录包

三个入口共享可读的 `flash.cfg`，固件副本统一命名为 `firmware.<扩展名>`。保留它们在同一目录，选择任一入口运行即可。

| 环境 | 命令 |
| --- | --- |
| Windows PowerShell | `.\flash.cmd` |
| Linux | `sh ./flash.sh` |
| Python 3 | `python flash.py` 或 `python3 flash.py` |

运行端需要安装 OpenOCD 和对应配置库。脚本默认调用 PATH 中的 `openocd`，也可以将环境变量 `OPENOCD` 设为可执行文件的绝对路径。使用自定义配置库时，在运行端将 `OPENOCD_SCRIPTS` 指向对应的 `scripts` 目录。脚本会切换到烧录包目录并返回 OpenOCD 的退出码。

## 从源码构建

```sh
cargo build --release --locked
cargo test --release --locked
```

两个程序位于 `target/release/`。只构建 CLI 可运行 `cargo build --release --locked --no-default-features --bin flash-cli`。Linux 图形界面需要可用的 OpenGL 和桌面环境，中文显示使用系统 CJK 字体（例如 Noto Sans CJK）。

烧录参数参考 [OpenOCD Flash Programming](https://openocd.org/doc/html/Flash-Programming.html) 和 [OpenOCD 配置搜索路径](https://openocd.org/doc/html/Running.html)。
