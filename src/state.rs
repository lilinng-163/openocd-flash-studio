use clap::ValueEnum;
use openocd_flash_studio::{Action, ResetMode, Transport, key};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedState {
    pub dark: bool,
    pub scripts_dir: String,
    pub use_board: bool,
    pub board: String,
    pub adapter: String,
    pub target: String,
    pub transport: Transport,
    pub reset_mode: ResetMode,
    pub speed: String,
    pub serial: String,
    pub before_target: String,
    pub action: Action,
    pub firmware: String,
    pub address: String,
    pub length: String,
    pub read_file: String,
    pub verify: bool,
    pub reset: bool,
    pub custom_file: String,
    pub commands: String,
    pub output: String,
    pub preview: usize,
}

impl Default for SavedState {
    fn default() -> Self {
        Self {
            dark: false,
            scripts_dir: String::new(),
            use_board: false,
            board: String::new(),
            adapter: String::new(),
            target: String::new(),
            transport: Transport::Auto,
            reset_mode: ResetMode::Auto,
            speed: String::new(),
            serial: String::new(),
            before_target: String::new(),
            action: Action::Flash,
            firmware: String::new(),
            address: String::new(),
            length: String::new(),
            read_file: String::new(),
            verify: true,
            reset: true,
            custom_file: String::new(),
            commands: String::new(),
            output: String::new(),
            preview: 0,
        }
    }
}

fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out
}

fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn config_path() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("LOCALAPPDATA"))
        .map(PathBuf::from)?;
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("openocd-flash-studio").join("state.cfg"))
}

impl SavedState {
    pub fn serialize(&self) -> String {
        let pairs = [
            ("dark", if self.dark { "1" } else { "0" }.to_string()),
            ("scripts_dir", self.scripts_dir.clone()),
            ("use_board", if self.use_board { "1" } else { "0" }.to_string()),
            ("board", self.board.clone()),
            ("adapter", self.adapter.clone()),
            ("target", self.target.clone()),
            ("transport", key(&self.transport)),
            ("reset_mode", key(&self.reset_mode)),
            ("speed", self.speed.clone()),
            ("serial", self.serial.clone()),
            ("before_target", self.before_target.clone()),
            ("action", key(&self.action)),
            ("firmware", self.firmware.clone()),
            ("address", self.address.clone()),
            ("length", self.length.clone()),
            ("read_file", self.read_file.clone()),
            ("verify", if self.verify { "1" } else { "0" }.to_string()),
            ("reset", if self.reset { "1" } else { "0" }.to_string()),
            ("custom_file", self.custom_file.clone()),
            ("commands", self.commands.clone()),
            ("output", self.output.clone()),
            ("preview", self.preview.to_string()),
        ];
        let mut out = String::new();
        for (k, v) in pairs {
            out.push_str(k);
            out.push('=');
            out.push_str(&escape(&v));
            out.push('\n');
        }
        out
    }

    pub fn deserialize(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let Some((k, raw)) = line.split_once('=') else {
                continue;
            };
            let v = unescape(raw);
            match k {
                "dark" => s.dark = v == "1" || v.eq_ignore_ascii_case("true"),
                "scripts_dir" => s.scripts_dir = v,
                "use_board" => s.use_board = v == "1" || v.eq_ignore_ascii_case("true"),
                "board" => s.board = v,
                "adapter" => s.adapter = v,
                "target" => s.target = v,
                "transport" => {
                    if let Ok(t) = Transport::from_str(&v, true) {
                        s.transport = t;
                    }
                }
                "reset_mode" => {
                    if let Ok(m) = ResetMode::from_str(&v, true) {
                        s.reset_mode = m;
                    }
                }
                "speed" => s.speed = v,
                "serial" => s.serial = v,
                "before_target" => s.before_target = v,
                "action" => {
                    if let Ok(a) = Action::from_str(&v, true) {
                        s.action = a;
                    }
                }
                "firmware" => s.firmware = v,
                "address" => s.address = v,
                "length" => s.length = v,
                "read_file" => s.read_file = v,
                "verify" => s.verify = v != "0" && !v.eq_ignore_ascii_case("false"),
                "reset" => s.reset = v != "0" && !v.eq_ignore_ascii_case("false"),
                "custom_file" => s.custom_file = v,
                "commands" => s.commands = v,
                "output" => s.output = v,
                "preview" => {
                    if let Ok(idx) = v.parse::<usize>() {
                        s.preview = idx.min(6);
                    }
                }
                _ => {}
            }
        }
        s
    }

    pub fn load_from(path: &Path) -> Option<Self> {
        fs::read_to_string(path).ok().map(|t| Self::deserialize(&t))
    }

    pub fn save_to(&self, path: &Path) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, self.serialize());
    }

    pub fn load() -> Self {
        config_path()
            .and_then(|p| Self::load_from(&p))
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(path) = config_path() {
            self.save_to(&path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_round_trips_windows_paths_and_multiline_tcl() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("state.cfg");
        let original = SavedState {
            dark: true,
            scripts_dir: r"D:\openocd\scripts".into(),
            use_board: true,
            board: "board/st_nucleo_f4.cfg".into(),
            adapter: "interface/stlink.cfg".into(),
            target: "target/stm32f4x.cfg".into(),
            transport: Transport::Swd,
            reset_mode: ResetMode::ConnectUnderReset,
            speed: "1000".into(),
            serial: "ABC123".into(),
            before_target: "set DUAL_BANK 1\nset WORKAREASIZE 0x10000".into(),
            action: Action::Server,
            firmware: r"C:\Users\lilinng\Desktop\f4_test\build\zephyr\zephyr.elf".into(),
            address: "0x08000000".into(),
            length: "0x4000".into(),
            read_file: r"C:\tmp\readback.bin".into(),
            verify: false,
            reset: true,
            custom_file: r"C:\tmp\diag.tcl".into(),
            commands: "init\ntargets\nflash banks".into(),
            output: r"C:\Users\lilinng\Desktop\f4_test\openocd-scripts".into(),
            preview: 3,
        };
        original.save_to(&file);
        let loaded = SavedState::load_from(&file).unwrap();
        assert_eq!(original, loaded);
    }
}
