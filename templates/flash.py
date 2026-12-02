#!/usr/bin/env python3
import os
from pathlib import Path
import subprocess
import sys

def main(args):
    env = os.environ.copy()
    env["OFS_ARGC"] = str(len(args))
    env.update({f"OFS_ARG_{i}": value for i, value in enumerate(args, 1)})
    config = Path(__file__).resolve().with_name("job.cfg")
    return subprocess.call([env.get("OPENOCD") or "openocd", "-f", str(config)], env=env)

if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except OSError as error:
        sys.exit(str(error))
