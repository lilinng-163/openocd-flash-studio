#!/usr/bin/env python3
from collections.abc import Sequence
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def main(args: Sequence[str]) -> int:
    env = os.environ.copy()
    env["OFS_ARGC"] = str(len(args))
    env.update({f"OFS_ARG_{i}": value for i, value in enumerate(args, 1)})
    config = Path(__file__).resolve().with_name("{{JOB_CFG}}")
    cmd = [env.get("OPENOCD") or "openocd", "-f", str(config)]
    retry_file = Path(tempfile.gettempdir()) / f"ofs-retry-{os.getpid()}.tmp"
    retry_file.unlink(missing_ok=True)
    env["OFS_RETRY_FILE"] = str(retry_file)
    try:
        code = subprocess.call(cmd, env=env)
        if code != 0 and retry_file.is_file():
            retry_file.unlink(missing_ok=True)
            print(
                "[OpenOCD Flash Studio] 普通连接失败，自动切换为复位下连接 (connect_assert_srst) 重试...",
                file=sys.stderr,
                flush=True,
            )
            env["OFS_RESET_OVERRIDE"] = "reset_config srst_only connect_assert_srst"
            code = subprocess.call(cmd, env=env)
        return code
    finally:
        retry_file.unlink(missing_ok=True)


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except OSError as error:
        sys.exit(str(error))
