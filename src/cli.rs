use clap::{Parser, Subcommand, ValueEnum};
use openocd_flash_studio::{Catalog, Options};
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(version, about = "查找 OpenOCD 配置，预览并导出跨平台烧录脚本")]
struct Cli {
    /// OpenOCD scripts 目录，默认自动发现
    #[arg(long, global = true)]
    scripts_dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 列出已安装的调试器或芯片配置
    List {
        #[arg(value_enum)]
        group: Group,
        #[arg(short, long, default_value = "")]
        filter: String,
    },
    /// 输出配置和脚本内容
    Preview {
        #[command(flatten)]
        options: Options,
        #[arg(long, value_enum, default_value = "all")]
        format: Format,
    },
    /// 导出四种启动脚本和可编辑的 Tcl 配置
    Export {
        #[command(flatten)]
        options: Options,
        #[arg(short, long)]
        output: PathBuf,
    },
    /// 直接执行指定操作，实时显示 OpenOCD 输出
    Run {
        #[command(flatten)]
        options: Options,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Group {
    Adapters,
    Targets,
    Boards,
}
#[derive(Clone, Copy, ValueEnum)]
enum Format {
    All,
    Config,
    Hardware,
    Actions,
    Powershell,
    Windows,
    Linux,
    Python,
}

fn run(cli: Cli) -> Result<i32, String> {
    let catalog = Catalog::discover(cli.scripts_dir.as_deref())?;
    match cli.command {
        Command::List { group, filter } => {
            let names = match group {
                Group::Adapters => &catalog.adapters,
                Group::Targets => &catalog.targets,
                Group::Boards => &catalog.boards,
            };
            let needle = filter.to_lowercase();
            for name in names.iter().filter(|n| n.to_lowercase().contains(&needle)) {
                println!("{name}");
            }
        }
        Command::Preview { options, format } => {
            let bundle = options.build(&catalog)?;
            let files = bundle.files();
            match format {
                Format::All => {
                    for (name, content) in files {
                        println!("=== {name} ===\n{content}");
                    }
                }
                Format::Config => print!("{}", files[0].1),
                Format::Hardware => print!("{}", files[1].1),
                Format::Actions => print!("{}", files[2].1),
                Format::Powershell => print!("{}", files[3].1),
                Format::Windows => print!("{}", files[4].1),
                Format::Linux => print!("{}", files[5].1),
                Format::Python => print!("{}", files[6].1),
            }
        }
        Command::Export { options, output } => {
            let dest = options.build(&catalog)?.export(&output)?;
            println!("烧录包已导出到 {}", dest.display());
        }
        Command::Run { options } => {
            let bundle = options.build(&catalog)?;
            let (dir, mut cmd) = bundle.invocation(&catalog).map_err(|e| e.to_string())?;
            let retry_file = dir.path().join("retry.flag");
            cmd.env("OFS_RETRY_FILE", &retry_file);
            let status = cmd.status().map_err(|e| format!("OpenOCD: {e}"))?;
            let mut code = status.code().unwrap_or(1);
            if code != 0 && retry_file.is_file() {
                eprintln!(
                    "[OpenOCD Flash Studio] 普通连接失败，自动切换为复位下连接 (connect_assert_srst) 重试..."
                );
                let (_dir2, mut retry_cmd) = bundle
                    .invocation_with_reset(&catalog, Some("reset_config srst_only connect_assert_srst"))
                    .map_err(|e| e.to_string())?;
                let retry_status = retry_cmd.status().map_err(|e| format!("OpenOCD: {e}"))?;
                code = retry_status.code().unwrap_or(1);
            }
            return Ok(code);
        }
    }
    Ok(0)
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("flash-cli: {e}");
            ExitCode::FAILURE
        }
    }
}
