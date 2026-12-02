use std::{
    env, fs,
    path::{Path, PathBuf},
};

/// Names are relative to scripts/, including subdirectories such as interface/ftdi/.
pub struct Catalog {
    pub root: PathBuf,
    pub adapters: Vec<String>,
    pub targets: Vec<String>,
    pub boards: Vec<String>,
}

fn entries(root: &Path, group: &str) -> Result<Vec<String>, String> {
    let mut pending = vec![root.join(group)];
    let mut names = Vec::new();
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
                pending.push(path);
            } else if path
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("cfg"))
                && path.is_file()
            {
                let name = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_str()
                    .ok_or_else(|| format!("配置文件名不是 UTF-8: {}", path.display()))?;
                names.push(name.replace(std::path::MAIN_SEPARATOR, "/"));
            }
        }
    }
    names.sort();
    Ok(names)
}

impl Catalog {
    pub fn load(root: &Path) -> Result<Self, String> {
        let adapters = entries(root, "interface")?;
        let targets = entries(root, "target")?;
        let boards = if root.join("board").is_dir() {
            entries(root, "board")?
        } else {
            Vec::new()
        };
        if adapters.is_empty() || targets.is_empty() {
            return Err("scripts 目录的 interface 和 target 下都需要有 .cfg 文件".into());
        }
        Ok(Self {
            root: root.to_owned(),
            adapters,
            targets,
            boards,
        })
    }

    pub fn discover(root: Option<&Path>) -> Result<Self, String> {
        if let Some(root) = root {
            return Self::load(root);
        }
        if let Some(scripts) = env::var_os("OPENOCD_SCRIPTS").filter(|p| !p.is_empty()) {
            return Self::load(Path::new(&scripts));
        }
        let mut candidates = Vec::new();
        let exe = format!("openocd{}", env::consts::EXE_SUFFIX);
        for dir in env::split_paths(&env::var_os("PATH").unwrap_or_default()) {
            let executable = dir.join(&exe);
            if !executable.is_file() {
                continue;
            }
            #[cfg(unix)]
            let resolved = executable.canonicalize().unwrap_or(executable);
            #[cfg(not(unix))]
            let resolved = executable;
            if let Some(prefix) = resolved.parent().and_then(Path::parent) {
                for suffix in ["share/openocd/scripts", "openocd/scripts", "scripts"] {
                    candidates.push(prefix.join(suffix));
                }
            }
        }
        #[cfg(unix)]
        candidates.extend([
            "/usr/local/share/openocd/scripts".into(),
            "/usr/share/openocd/scripts".into(),
        ]);
        for root in candidates {
            if root.join("interface").is_dir() && root.join("target").is_dir() {
                return Self::load(&root);
            }
        }
        Err("未找到 OpenOCD 配置库，请指定含有 interface 和 target 子目录的 scripts 目录".into())
    }
}
