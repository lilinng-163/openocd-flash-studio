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
            options.build(&catalog)?.export(&output)?;
            println!("烧录包已导出到 {}", output.display());
        }
        Command::Run { options } => {
            let bundle = options.build(&catalog)?;
            let (_dir, mut cmd) = bundle.invocation(&catalog).map_err(|e| e.to_string())?;
            let status = cmd.status().map_err(|e| format!("OpenOCD: {e}"))?;
            return Ok(status.code().unwrap_or(1));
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
