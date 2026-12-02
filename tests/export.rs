use openocd_flash_studio::{Action, Catalog, Options, ResetMode, file_names};
use std::{fs, path::Path};

fn fixture(root: &Path) -> (Catalog, Options) {
    for name in ["interface/sub/mock.cfg", "target/demo.cfg"] {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
    (
        Catalog::load(root).unwrap(),
        Options {
            adapter: "interface/sub/mock.cfg".into(),
            target: "target/demo.cfg".into(),
            ..Default::default()
        },
    )
}
#[test]
fn export_external_firmware_and_allow_future_builds() {
    let root = tempfile::tempdir().unwrap();
    let (catalog, mut opts) = fixture(root.path());
    let image = root.path().join("new [build] $1.elf");
    opts.firmware = Some(image.clone());
    let bundle = opts.build(&catalog).unwrap();
    assert!(bundle.job.contains(r"new \[build\] \$1.elf"));
    let dir = root.path().join("openocd-scripts");
    let flash_dir = bundle.export(&dir).unwrap();
    assert_eq!(flash_dir, dir.join("flash"));
    let flash_files = file_names(Action::Flash);
    assert_eq!(fs::read_dir(&flash_dir).unwrap().count(), flash_files.len());
    assert!(flash_files.iter().all(|name| flash_dir.join(name).is_file()));
    assert!(!image.exists());
    fs::write(&image, b"rebuilt").unwrap();
    assert!(bundle.export(&dir).is_ok());
    assert_eq!(fs::read(&image).unwrap(), b"rebuilt");
    // Exporting another action into the same root creates its own subfolder (e.g. debug/) without clobbering flash/.
    opts.action = Action::Server;
    let debug_dir = opts.build(&catalog).unwrap().export(&dir).unwrap();
    assert_eq!(debug_dir, dir.join("debug"));
    assert!(dir.join("flash/flash.ps1").is_file());
    assert!(dir.join("flash/job.cfg").is_file());
    assert!(dir.join("debug/debug.ps1").is_file());
    assert!(dir.join("debug/job.cfg").is_file());
}
#[test]
fn target_setup_order_and_separate_operation() {
    let root = tempfile::tempdir().unwrap();
    let (c, mut o) = fixture(root.path());
    o.action = Action::Custom;
    o.commands = vec!["init".into(), "targets".into()];
    o.before_target = vec!["set DUAL_BANK 1".into()];
    o.reset_mode = ResetMode::ConnectUnderReset;
    o.speed = "1000".into();
    let b = o.build(&c).unwrap();
    assert!(b.hardware.contains(
        "set DUAL_BANK 1\nsource [find \"target/demo.cfg\"]\nreset_config srst_only connect_assert_srst\nadapter speed 1000"
    ));
    assert!(!b.hardware.contains("write_image"));
    assert!(b.job.contains("init\\ntargets"));
    o.address = "; shutdown".into();
    assert!(o.build(&c).is_err());
}
#[test]
fn non_image_actions_and_parameterized_export() {
    let root = tempfile::tempdir().unwrap();
    let (c, mut o) = fixture(root.path());
    for action in [
        Action::Flash,
        Action::Verify,
        Action::Erase,
        Action::Read,
        Action::Reset,
        Action::Halt,
        Action::Resume,
        Action::Probe,
        Action::Server,
        Action::Custom,
    ] {
        o.action = action;
        assert!(o.build(&c).is_ok());
    }
    o.target = "target/missing.cfg".into();
    assert!(o.build(&c).is_err());
}
#[test]
fn board_config_replaces_adapter_and_target() {
    let root = tempfile::tempdir().unwrap();
    for name in [
        "interface/mock.cfg",
        "target/demo.cfg",
        "board/st_nucleo_f4.cfg",
    ] {
        let path = root.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
    let catalog = Catalog::load(root.path()).unwrap();
    assert_eq!(catalog.boards, vec!["board/st_nucleo_f4.cfg"]);
    let opts = Options {
        board: "board/st_nucleo_f4.cfg".into(),
        reset_mode: ResetMode::ConnectUnderReset,
        ..Default::default()
    };
    let bundle = opts.build(&catalog).unwrap();
    assert!(bundle.hardware.contains("source [find \"board/st_nucleo_f4.cfg\"]"));
    assert!(!bundle.hardware.contains("interface/"));
    assert!(bundle.hardware.contains("reset_config srst_only connect_assert_srst"));
}
