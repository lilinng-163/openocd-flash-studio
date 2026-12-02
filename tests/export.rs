use openocd_flash_studio::{Catalog, Options, Transport};
use std::{fs, path::Path};

fn fixture(root: &Path, image: &str) -> (Catalog, Options) {
    for config in ["interface/ftdi/probe.cfg", "target/demo.cfg"] {
        let path = root.join(config);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
    let firmware = root.join(image);
    fs::write(&firmware, [0, 255, 4, 9]).unwrap();
    let catalog = Catalog::load(root).unwrap();
    let options = Options {
        adapter: "interface/ftdi/probe.cfg".into(),
        target: "target/demo.cfg".into(),
        firmware,
        ..Options::default()
    };
    (catalog, options)
}

#[test]
fn raw_binary_needs_explicit_address_and_preserves_program_order() {
    let temp = tempfile::tempdir().unwrap();
    let (catalog, mut opts) = fixture(temp.path(), "a [rev2] & 100%.BIN");
    for bad in ["", "1000", "0x", "0xG", "0x10000000000000000"] {
        opts.address = bad.into();
        assert!(opts.build(&catalog).is_err());
    }
    opts.address = "0x8000000".into();
    opts.speed = "1000".into();
    opts.transport = Transport::Swd;
    opts.serial = "probe $x[0]".into();
    let bundle = opts.build(&catalog).unwrap();
    assert_eq!(
        bundle.config,
        concat!(
            "source [find \"interface/ftdi/probe.cfg\"]\n",
            "adapter serial \"probe \\$x\\[0\\]\"\n",
            "transport select swd\n",
            "source [find \"target/demo.cfg\"]\n",
            "adapter speed 1000\n",
            "program firmware.bin verify reset exit 0x08000000\n"
        )
    );
    let dest = temp.path().join("output folder");
    bundle.export(&dest).unwrap();
    for (name, expected) in bundle.files() {
        assert_eq!(fs::read_to_string(dest.join(name)).unwrap(), expected);
    }
    assert_eq!(fs::read(dest.join("firmware.bin")).unwrap(), [0, 255, 4, 9]);
    assert!(bundle.export(&dest).is_err());
}

#[test]
fn embedded_address_image_and_no_reset_or_verify() {
    let temp = tempfile::tempdir().unwrap();
    let (catalog, mut opts) = fixture(temp.path(), "app.elf");
    opts.verify = false;
    opts.reset = false;
    assert_eq!(
        opts.build(&catalog).unwrap().config.lines().last(),
        Some("program firmware.elf exit")
    );
    opts.address = "0x08000000".into();
    assert!(opts.build(&catalog).is_err());
    opts.address.clear();
    opts.speed = "-10".into();
    assert!(opts.build(&catalog).is_err());
    opts.speed.clear();
    opts.target = "target/nonexistent.cfg".into();
    assert!(opts.build(&catalog).is_err());
}

#[test]
fn missing_firmware_during_export_leaves_no_partial_directory() {
    let temp = tempfile::tempdir().unwrap();
    let (catalog, opts) = fixture(temp.path(), "app.hex");
    let bundle = opts.build(&catalog).unwrap();
    fs::remove_file(&opts.firmware).unwrap();
    let dest = temp.path().join("jobs/flash");
    assert!(bundle.export(&dest).is_err());
    assert_eq!(fs::read_dir(dest.parent().unwrap()).unwrap().count(), 0);
}
