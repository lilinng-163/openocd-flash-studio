mod catalog;
pub use catalog::Catalog;
use clap::ValueEnum;
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "snake_case")]
pub enum Transport {
    #[default]
    Auto,
    Swd,
    Jtag,
    HlaSwd,
    HlaJtag,
    DapdirectSwd,
    DapdirectJtag,
    Swim,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
#[value(rename_all = "snake_case")]
pub enum ResetMode {
    #[default]
    Auto,
    ConnectUnderReset,
    SrstOnly,
    SrstNogate,
    Software,
}

impl ResetMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "自动（沿用芯片配置）",
            Self::ConnectUnderReset => "复位下连接 (connect_assert_srst)",
            Self::SrstOnly => "硬件复位 (srst_only)",
            Self::SrstNogate => "复位下连接 · 无门控 (srst_nogate)",
            Self::Software => "软件复位 (none separate)",
        }
    }
    pub fn directive(self) -> Option<&'static str> {
        match self {
            Self::Auto => None,
            Self::ConnectUnderReset => Some("reset_config srst_only connect_assert_srst"),
            Self::SrstOnly => Some("reset_config srst_only"),
            Self::SrstNogate => Some("reset_config srst_only srst_nogate connect_assert_srst"),
            Self::Software => Some("reset_config none separate"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum Action {
    #[default]
    Flash,
    Verify,
    Erase,
    Read,
    Reset,
    Halt,
    Resume,
    Probe,
    Server,
    Custom,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Self::Flash => "烧录固件",
            Self::Verify => "校验固件",
            Self::Erase => "擦除区域",
            Self::Read => "回读内存",
            Self::Reset => "复位运行",
            Self::Halt => "暂停目标",
            Self::Resume => "继续运行",
            Self::Probe => "探测目标",
            Self::Server => "GDB 调试服务",
            Self::Custom => "自定义 Tcl",
        }
    }
    pub fn dir_name(self) -> &'static str {
        match self {
            Self::Flash => "flash",
            Self::Verify => "verify",
            Self::Erase => "erase",
            Self::Read => "read",
            Self::Reset => "reset",
            Self::Halt => "halt",
            Self::Resume => "resume",
            Self::Probe => "probe",
            Self::Server => "debug",
            Self::Custom => "custom",
        }
    }
    pub fn image(self) -> bool {
        matches!(self, Self::Flash | Self::Verify)
    }
    pub fn range(self) -> bool {
        matches!(self, Self::Erase | Self::Read)
    }
}
pub fn key<T: ValueEnum>(value: &T) -> String {
    value.to_possible_value().unwrap().get_name().into()
}

#[derive(Clone, Debug, clap::Args)]
pub struct Options {
    /// 调试器配置，如 interface/stlink.cfg（与 --board 二选一）
    #[arg(long, default_value = "")]
    pub adapter: String,
    /// 芯片配置，如 target/stm32h7x.cfg（与 --board 二选一）
    #[arg(long, default_value = "")]
    pub target: String,
    /// 开发板配置，如 board/st_nucleo_f4.cfg（提供后无需再选调试器和芯片）
    #[arg(long, default_value = "")]
    pub board: String,
    #[arg(long, value_enum, default_value = "flash")]
    pub action: Action,
    /// 默认外部固件，支持运行脚本时再指定
    #[arg(long)]
    pub firmware: Option<PathBuf>,
    /// BIN 起始地址或回读、擦除起始地址
    #[arg(long, default_value = "")]
    pub address: String,
    /// 回读或擦除长度（字节，十进制或 0x 十六进制）
    #[arg(long, default_value = "")]
    pub length: String,
    /// 回读输出文件
    #[arg(long)]
    pub read_output: Option<PathBuf>,
    /// 自定义 OpenOCD Tcl，按传入顺序运行
    #[arg(long = "command")]
    pub commands: Vec<String>,
    /// 自定义操作先执行的 Tcl 文件
    #[arg(long)]
    pub script: Option<PathBuf>,
    /// 加载目标配置前的 Tcl，例如 set DUAL_BANK 1；可重复
    #[arg(long)]
    pub before_target: Vec<String>,
    #[arg(long, value_enum, default_value = "auto")]
    pub transport: Transport,
    /// 复位模式，例如 connect_under_reset 解决 SWD_DP_WAIT 或低功耗锁死
    #[arg(long, value_enum, default_value = "auto")]
    pub reset_mode: ResetMode,
    /// 调试时钟，单位 kHz
    #[arg(long, default_value = "")]
    pub speed: String,
    #[arg(long, default_value = "")]
    pub serial: String,
    #[arg(long="no-verify", action=clap::ArgAction::SetFalse)]
    pub verify: bool,
    #[arg(long="no-reset", action=clap::ArgAction::SetFalse)]
    pub reset: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            adapter: String::new(),
            target: String::new(),
            board: String::new(),
            action: Action::Flash,
            firmware: None,
            address: String::new(),
            length: String::new(),
            read_output: None,
            commands: vec![],
            script: None,
            before_target: vec![],
            transport: Transport::Auto,
            reset_mode: ResetMode::Auto,
            speed: String::new(),
            serial: String::new(),
            verify: true,
            reset: true,
        }
    }
}

fn tcl_word(value: &str) -> String {
    let mut word = String::from("\"");
    for c in value.chars() {
        match c {
            '\n' => word.push_str("\\n"),
            '\r' => word.push_str("\\r"),
            '\\' | '"' | '$' | '[' | ']' => {
                word.push('\\');
                word.push(c);
            }
            _ => word.push(c),
        }
    }
    word.push('"');
    word
}

fn external_path(path: Option<&Path>) -> Result<String, String> {
    let Some(path) = path else {
        return Ok(String::new());
    };
    let abs = std::path::absolute(path).map_err(|e| e.to_string())?;
    Ok(abs
        .to_str()
        .ok_or("路径需使用 UTF-8")?
        .replace(std::path::MAIN_SEPARATOR, "/"))
}

pub struct Bundle {
    pub action: Action,
    pub hardware: String,
    pub job: String,
    pub powershell: String,
    pub windows: String,
    pub linux: String,
    pub python: String,
}

pub fn file_names(action: Action) -> [String; 7] {
    let name = action.dir_name();
    [
        "job.cfg".into(),
        "flash.cfg".into(),
        "actions.tcl".into(),
        format!("{name}.ps1"),
        format!("{name}.cmd"),
        format!("{name}.sh"),
        format!("{name}.py"),
    ]
}

pub fn render_template(template: &str, _action: Action) -> String {
    template.replace("{{JOB_CFG}}", "job.cfg")
}

pub const POWERSHELL: &str = include_str!("../templates/flash.ps1");
pub const WINDOWS: &str = include_str!("../templates/flash.cmd");
pub const LINUX: &str = include_str!("../templates/flash.sh");
pub const PYTHON: &str = include_str!("../templates/flash.py");
pub const ACTIONS: &str = include_str!("../templates/actions.tcl");

impl Options {
    pub fn build(&self, catalog: &Catalog) -> Result<Bundle, String> {
        let mut hardware = format!(
            "set local_scripts {}\nif {{[env OPENOCD_SCRIPTS \"\"] eq \"\" && [file isdirectory $local_scripts]}} {{\n    add_script_search_dir $local_scripts\n}}\n",
            tcl_word(&external_path(Some(&catalog.root))?),
        );
        if !self.board.is_empty() {
            if !catalog.boards.contains(&self.board) {
                return Err("请选择有效的开发板配置".into());
            }
            for command in &self.before_target {
                hardware.push_str(command);
                hardware.push('\n');
            }
            hardware += &format!("source [find {}]\n", tcl_word(&self.board));
            if !self.serial.is_empty() {
                hardware += &format!("adapter serial {}\n", tcl_word(&self.serial));
            }
            if self.transport != Transport::Auto {
                hardware += &format!("transport select {}\n", key(&self.transport));
            }
        } else {
            if !catalog.adapters.contains(&self.adapter) {
                return Err("请选择调试器配置".into());
            }
            if !catalog.targets.contains(&self.target) {
                return Err("请选择目标芯片配置".into());
            }
            hardware += &format!("source [find {}]\n", tcl_word(&self.adapter));
            if !self.serial.is_empty() {
                hardware += &format!("adapter serial {}\n", tcl_word(&self.serial));
            }
            if self.transport != Transport::Auto {
                hardware += &format!("transport select {}\n", key(&self.transport));
            }
            for command in &self.before_target {
                hardware.push_str(command);
                hardware.push('\n');
            }
            hardware += &format!("source [find {}]\n", tcl_word(&self.target));
        }
        if let Some(directive) = self.reset_mode.directive() {
            hardware += directive;
            hardware.push('\n');
        }
        if !self.speed.trim().is_empty() {
            let speed: u32 = self
                .speed
                .trim()
                .parse()
                .map_err(|_| "调试时钟须为非负整数（kHz）")?;
            hardware += &format!("adapter speed {speed}\n");
        }
        Ok(Bundle {
            action: self.action,
            hardware,
            job: self.job_config()?,
            powershell: render_template(POWERSHELL, self.action),
            windows: render_template(WINDOWS, self.action),
            linux: render_template(LINUX, self.action),
            python: render_template(PYTHON, self.action),
        })
    }
    pub fn job_config(&self) -> Result<String, String> {
        let address = self.address.trim();
        if !address.is_empty() && !valid_number(address) {
            return Err("地址应为十进制或 0x 十六进制数".into());
        }
        let length = self.length.trim();
        if !length.is_empty() && !valid_number(length) {
            return Err("长度应为十进制或 0x 十六进制数".into());
        }
        let mut job = String::from("# Default operation and runtime parameters\n");
        let mut custom = Vec::new();
        if let Some(script) = self.script.as_deref() {
            custom.push(format!(
                "source {}",
                tcl_word(&external_path(Some(script))?)
            ));
        }
        custom.extend(self.commands.iter().cloned());
        for (name, value) in [
            ("action", key(&self.action)),
            ("firmware", external_path(self.firmware.as_deref())?),
            ("address", address.into()),
            ("length", length.into()),
            ("output", external_path(self.read_output.as_deref())?),
            ("verify", u8::from(self.verify).to_string()),
            ("reset", u8::from(self.reset).to_string()),
            (
                "auto_reset",
                u8::from(self.reset_mode == ResetMode::Auto).to_string(),
            ),
            ("command", custom.join("\n")),
        ] {
            job += &format!("set job({name}) {}\n", tcl_word(&value));
        }
        job += "\nset studio_dir [file dirname [string map [list \\\\ /] [info script]]]\nsource [file join $studio_dir actions.tcl]\n";
        Ok(job)
    }
}

fn valid_number(n: &str) -> bool {
    if let Some(hex) = n.strip_prefix("0x").or_else(|| n.strip_prefix("0X")) {
        !hex.is_empty()
            && hex.bytes().all(|c| c.is_ascii_hexdigit())
            && u64::from_str_radix(hex, 16).is_ok()
    } else {
        !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()) && n.parse::<u64>().is_ok()
    }
}

impl Bundle {
    pub fn job_file_name(&self) -> &'static str {
        "job.cfg"
    }
    pub fn export_dir(&self, output: &Path) -> PathBuf {
        let sub = self.action.dir_name();
        if output
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case(sub))
        {
            output.to_path_buf()
        } else {
            output.join(sub)
        }
    }
    pub fn files(&self) -> [(String, &str); 7] {
        let names = file_names(self.action);
        let contents = [
            self.job.as_str(),
            self.hardware.as_str(),
            ACTIONS,
            self.powershell.as_str(),
            self.windows.as_str(),
            self.linux.as_str(),
            self.python.as_str(),
        ];
        std::array::from_fn(|i| (names[i].clone(), contents[i]))
    }
    fn write(&self, dir: &Path) -> io::Result<()> {
        for (name, content) in self.files() {
            if name.ends_with(".cmd") {
                fs::write(
                    dir.join(&name),
                    content.replace("\r\n", "\n").replace('\n', "\r\n"),
                )?;
            } else {
                fs::write(dir.join(&name), content)?;
            }
            #[cfg(unix)]
            if name.ends_with(".sh") {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(dir.join(&name), fs::Permissions::from_mode(0o755))?;
            }
        }
        Ok(())
    }
    pub fn export(&self, output: &Path) -> Result<PathBuf, String> {
        let target = self.export_dir(output);
        let run = || -> io::Result<()> {
            if output.file_name().is_none() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "请选择有效的输出目录",
                ));
            }
            if target.try_exists()? {
                if !target.is_dir() {
                    return Err(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        "目标路径已存在且不是目录",
                    ));
                }
                self.write(&target)
            } else {
                let parent = target
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new("."));
                fs::create_dir_all(parent)?;
                let stage = tempfile::Builder::new()
                    .prefix(".flash-stage-")
                    .tempdir_in(parent)?;
                self.write(stage.path())?;
                fs::rename(stage.path(), &target)
            }
        };
        run()
            .map(|()| target.clone())
            .map_err(|e| format!("{}: {e}", target.display()))
    }
    pub fn invocation(&self, catalog: &Catalog) -> io::Result<(tempfile::TempDir, Command)> {
        self.invocation_with_reset(catalog, None)
    }
    pub fn invocation_with_reset(
        &self,
        catalog: &Catalog,
        reset_override: Option<&str>,
    ) -> io::Result<(tempfile::TempDir, Command)> {
        let job = tempfile::tempdir()?;
        self.write(job.path())?;
        let executable = std::env::var_os("OPENOCD")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "openocd".into());
        let mut command = Command::new(executable);
        command
            .arg("-s")
            .arg(std::path::absolute(&catalog.root)?)
            .arg("-f")
            .arg(job.path().join(self.job_file_name()))
            .env("OFS_ARGC", "0");
        if let Some(directive) = reset_override {
            command.env("OFS_RESET_OVERRIDE", directive);
        }
        Ok((job, command))
    }
}
