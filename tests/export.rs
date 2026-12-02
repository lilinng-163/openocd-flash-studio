use openocd_flash_studio::{Action, Catalog, FILE_NAMES, Options};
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
    let dir = root.path().join("job");
    bundle.export(&dir).unwrap();
    assert_eq!(fs::read_dir(&dir).unwrap().count(), FILE_NAMES.len());
    assert!(FILE_NAMES.iter().all(|name| dir.join(name).is_file()));
    assert!(!image.exists());
    fs::write(&image, b"rebuilt").unwrap();
    assert!(bundle.export(&dir).is_err());
    assert_eq!(fs::read(&image).unwrap(), b"rebuilt");
}
#[test]
fn target_setup_order_and_separate_operation() {
    let root = tempfile::tempdir().unwrap();
    let (c, mut o) = fixture(root.path());
    o.action = Action::Custom;
    o.commands = vec!["init".into(), "targets".into()];
    o.before_target = vec!["set DUAL_BANK 1".into()];
    o.speed = "1000".into();
    let b = o.build(&c).unwrap();
    assert!(
        b.hardware
            .contains("set DUAL_BANK 1\nsource [find \"target/demo.cfg\"]\nadapter speed 1000")
    );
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
