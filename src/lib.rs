mod catalog;
pub use catalog::Catalog;
use clap::ValueEnum;
use std::{
    fs,
    path::{Path, PathBuf},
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

impl Transport {
    pub fn name(self) -> String {
        self.to_possible_value().unwrap().get_name().to_owned()
    }
}

#[derive(Clone, Debug, clap::Args)]
pub struct Options {
    /// 调试器配置，如 interface/stlink.cfg
    #[arg(long)]
    pub adapter: String,
    /// 芯片配置，如 target/stm32h7x.cfg
    #[arg(long)]
    pub target: String,
    /// ELF、HEX、S-record 或 BIN 固件
    #[arg(long)]
    pub firmware: PathBuf,
    /// BIN 的十六进制起始地址，如 0x08000000
    #[arg(long, default_value = "")]
    pub address: String,
    /// 调试传输协议，auto 沿用配置文件
    #[arg(long, value_enum, default_value = "auto")]
    pub transport: Transport,
    /// 调试时钟 kHz，省略时沿用配置文件
    #[arg(long, default_value = "")]
    pub speed: String,
    /// 指定调试器序列号
    #[arg(long, default_value = "")]
    pub serial: String,
    /// 跳过写入后的校验
    #[arg(long = "no-verify", action = clap::ArgAction::SetFalse)]
    pub verify: bool,
    /// 跳过写入后的复位运行
    #[arg(long = "no-reset", action = clap::ArgAction::SetFalse)]
    pub reset: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            adapter: String::new(),
            target: String::new(),
            firmware: PathBuf::new(),
            address: String::new(),
            transport: Transport::Auto,
            speed: String::new(),
            serial: String::new(),
            verify: true,
            reset: true,
        }
    }
}

// One Tcl word. Substitution must stay disabled for literal paths and probe serials.
fn tcl_word(value: &str) -> Result<String, String> {
    if value.chars().any(char::is_control) {
        return Err("参数含有控制字符".into());
    }
    let mut word = String::from("\"");
    for ch in value.chars() {
        if matches!(ch, '\\' | '"' | '$' | '[' | ']') {
            word.push('\\');
        }
        word.push(ch);
    }
    word.push('"');
    Ok(word)
}

pub struct Bundle {
    pub config: String,
    source: PathBuf,
    image_name: String,
}

pub const WINDOWS: &str = "@echo off\r\nsetlocal DisableDelayedExpansion\r\npushd \"%~dp0\" || exit /b 1\r\nif not defined OPENOCD set \"OPENOCD=openocd\"\r\n\"%OPENOCD%\" -f flash.cfg\r\nset \"rc=%errorlevel%\"\r\npopd\r\nexit /b %rc%\r\n";
pub const LINUX: &str = "#!/bin/sh\nset -eu\ncd -- \"$(dirname -- \"$0\")\"\nexec \"${OPENOCD:-openocd}\" -f flash.cfg\n";
pub const PYTHON: &str = r#"#!/usr/bin/env python3
import os
from pathlib import Path
import subprocess
import sys

if __name__ == "__main__":
    executable = os.environ.get("OPENOCD") or "openocd"
    try:
        result = subprocess.run([executable, "-f", "flash.cfg"],
                                cwd=Path(__file__).resolve().parent)
    except OSError as error:
        sys.exit(f"Cannot start OpenOCD: {error}")
    sys.exit(result.returncode)
"#;

impl Options {
    pub fn build(&self, catalog: &Catalog) -> Result<Bundle, String> {
        if !catalog.adapters.contains(&self.adapter) {
            return Err("请选择列表中的调试器配置 (interface/...cfg)".into());
        }
        if !catalog.targets.contains(&self.target) {
            return Err("请选择列表中的芯片配置 (target/...cfg)".into());
        }
        let meta =
            fs::metadata(&self.firmware).map_err(|_| "请选择可读取的固件文件".to_string())?;
        if !meta.is_file() || meta.len() == 0 {
            return Err("固件必须是非空文件".into());
        }
        let ext = self
            .firmware
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !matches!(
            ext.as_str(),
            "elf" | "axf" | "hex" | "ihex" | "s19" | "srec" | "mot" | "bin"
        ) {
            return Err("请选择 ELF、Intel HEX、S-record 或 BIN 固件".into());
        }
        let address = self.address.trim();
        let offset = if ext == "bin" {
            let digits = address
                .strip_prefix("0x")
                .or_else(|| address.strip_prefix("0X"));
            let parsed = digits.and_then(|s| u64::from_str_radix(s, 16).ok());
            format!(
                " 0x{:08X}",
                parsed.ok_or("BIN 必须填写十六进制烧录地址，例如 0x08000000")?
            )
        } else {
            if !address.is_empty() {
                return Err("此格式自带地址，请清空 BIN 烧录地址".into());
            }
            String::new()
        };
        let mut config = format!("source [find {}]\n", tcl_word(&self.adapter)?);
        if !self.serial.is_empty() {
            config += &format!("adapter serial {}\n", tcl_word(&self.serial)?);
        }
        if self.transport != Transport::Auto {
            config += &format!("transport select {}\n", self.transport.name());
        }
        config += &format!("source [find {}]\n", tcl_word(&self.target)?);
        if !self.speed.trim().is_empty() {
            let speed: u32 = self
                .speed
                .trim()
                .parse()
                .map_err(|_| "时钟频率必须为非负整数，单位 kHz")?;
            config += &format!("adapter speed {speed}\n");
        }
        let image_name = format!("firmware.{ext}");
        config += &format!(
            "program {image_name}{}{} exit{offset}\n",
            if self.verify { " verify" } else { "" },
            if self.reset { " reset" } else { "" }
        );
        Ok(Bundle {
            config,
            source: self.firmware.clone(),
            image_name,
        })
    }
}

impl Bundle {
    pub fn files(&self) -> [(&'static str, &str); 4] {
        [
            ("flash.cfg", &self.config),
            ("flash.cmd", WINDOWS),
            ("flash.sh", LINUX),
            ("flash.py", PYTHON),
        ]
    }

    /// Prepare beside the destination so a failed copy never publishes a partial bundle.
    pub fn export(&self, output: &Path) -> Result<(), String> {
        let run = || -> std::io::Result<()> {
            if output.file_name().is_none() || output.try_exists()? {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::AlreadyExists,
                    "请选择新的输出目录，已有目录会保留",
                ));
            }
            let parent = output
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            fs::create_dir_all(parent)?;
            let stage = tempfile::Builder::new()
                .prefix(".flash-stage-")
                .tempdir_in(parent)?;
            for (name, content) in self.files() {
                fs::write(stage.path().join(name), content)?;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(
                    stage.path().join("flash.sh"),
                    fs::Permissions::from_mode(0o755),
                )?;
            }
            if fs::copy(&self.source, stage.path().join(&self.image_name))? == 0 {
                return Err(std::io::Error::other("固件为空"));
            }
            fs::rename(stage.path(), output)
        };
        run().map_err(|e| format!("{}: {e}", output.display()))
    }
}
