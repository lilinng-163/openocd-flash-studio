"""Exercise generated launchers with real OpenOCD and a hardware-free Tcl target."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

def call(args, cwd, *, ok=True, contains=(), env=None):
    result = subprocess.run(args, cwd=cwd, env=env, capture_output=True)
    log = (result.stdout + result.stderr).decode("utf-8", errors="replace")
    if (result.returncode == 0) != ok or not all(s in log for s in contains):
        raise AssertionError(f"{args}\nexit={result.returncode}\n{log}")
    return log

def main(cli):
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        library = work / "cfg"
        for group in ("interface", "target"):
            (library / group).mkdir(parents=True)
        (library / "interface/mock.cfg").write_text("# no physical adapter\n")
        (library / "target/mock.cfg").write_text("""
proc init {} {echo INIT}
proc halt {} {echo HALT}
proc resume {} {echo RESUME}
proc reset {mode} {echo "RESET=$mode"}
proc targets {} {echo TARGETS}
proc flash {op args} {echo "FLASH=$op ARGS=$args"}
proc verify_image {path args} {echo "VERIFY=$path DATA=[read [open $path rb]] OFFSET=$args"}
proc dump_image {path address length} {echo "READ=$address,$length"; set f [open $path wb]; puts -nonewline $f sample; close $f}
""")
        base = ["--scripts-dir", str(library), "--adapter", "interface/mock.cfg",
                "--target", "target/mock.cfg"]
        image = work / "build & sample.elf"
        job_root = work / "scripts v2"
        call([cli, "export", *base, "--output", job_root, "--firmware", image], work)
        job = job_root / "flash"
        assert len(list(job.iterdir())) == 7 and not list(job.glob("*.elf"))
        image.write_bytes(b"one")
        launchers = [[sys.executable, str(job / "flash.py")]]
        if os.name == "nt":
            launchers.append(["powershell.exe", "-NoProfile", "-File", str(job / "flash.ps1")])
            launchers.append([str(job / "flash.cmd")])
        else:
            launchers.append(["sh", str(job / "flash.sh")])
        for launcher in launchers:
            call(launcher + ["--help"], work, contains=["--firmware PATH"])
            call(launcher, work, contains=["FLASH=write_image", "DATA=one", "RESET=run"])
            call(launcher + ["verify", "--firmware", image.name], work, contains=["DATA=one"])
            call(launcher + ["erase", "--address", "0x08000000", "--length", "0"], work,
                 ok=False, contains=["positive"])
            call(launcher + ["probe"], work, contains=["TARGETS", "FLASH=banks"])
        image.write_bytes(b"two")
        py = launchers[0]
        call(py + ["verify"], work, contains=["DATA=two"])
        raw = work / "other.bin"
        raw.write_bytes(b"bin")
        call(py + ["flash", "--firmware", raw.name], work, ok=False, contains=["--address"])
        log = call(py + ["flash", "--firmware", raw.name, "--address", "0x08004000",
                         "--no-verify", "--no-reset"], work, contains=["0x08004000"])
        assert "VERIFY=" not in log and "RESET=run" not in log
        call(py + ["erase", "--address", "0x1000", "--length", "0x20"], work,
             contains=["FLASH=erase_address ARGS=0x1000 0x20"])
        call(py + ["read", "--address", "0x1000", "--length", "6", "--output", "read.bin"],
             work, contains=["READ=0x1000,6"])
        assert (work / "read.bin").read_bytes() == b"sample"
        call(py + ["read", "--address", "0", "--length", "6", "--output", "read.bin"], work, ok=False)
        for action, marker in [("reset","RESET=run"),("halt","HALT"),("resume","RESUME")]:
            call(py + [action], work, contains=[marker])
        custom = work / "custom cmd.tcl"
        custom.write_text('echo CUSTOM_FILE\n')
        call(py + ["custom","--script",custom.name,"--command","echo CUSTOM_COMMAND"], work,
             contains=["CUSTOM_FILE","CUSTOM_COMMAND"])
        call([cli, "run", *base, "--action","custom","--script",custom], work, contains=["CUSTOM_FILE"])
        call(py + ["custom","--command","error CHECK_ERROR"], work, ok=False, contains=["CHECK_ERROR"])
        call(py + ["bogus"], work, ok=False, contains=["Unknown action"])
        # Server dispatch must initialize without the one-shot shutdown. Exit the mock at init.
        with (library / "target/mock.cfg").open("a") as f:
            f.write('\nproc init {} {echo SERVER_START; shutdown}\n')
        call(py + ["server"], work, contains=["SERVER_START"])
        print(f"Passed {len(launchers)} launchers and 10 operations using {shutil.which('openocd')}")

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("cli", type=Path)
    main(parser.parse_args().cli.resolve())
