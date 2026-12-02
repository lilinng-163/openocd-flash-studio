use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/flash-studio.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let ico = manifest.join("assets").join("flash-studio.ico");
    if !ico.is_file() {
        return;
    }
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_path = out_dir.join("app.rc");
    let res_path = out_dir.join("app.res");
    let escaped = ico.display().to_string().replace('\\', "\\\\");
    fs::write(&rc_path, format!("1 ICON \"{escaped}\"\n")).expect("write app.rc");

    let compiled = [("llvm-rc", vec!["/FO"]), ("rc.exe", vec!["/nologo", "/fo"])]
        .into_iter()
        .any(|(tool, flags)| {
            let mut cmd = Command::new(tool);
            for flag in flags {
                cmd.arg(flag);
            }
            cmd.arg(&res_path)
                .arg(&rc_path)
                .status()
                .is_ok_and(|s| s.success())
        });

    if compiled && res_path.is_file() {
        println!(
            "cargo:rustc-link-arg-bin=flash-studio={}",
            res_path.display()
        );
    } else {
        println!("cargo:warning=Could not compile Windows icon resource (llvm-rc/rc.exe not found)");
    }
}
