#!/usr/local/bin/python3 -I
import os
import subprocess
import sys
from pathlib import Path
from typing import Final

BUSYBOX: Final = "/bin/busybox"


def main() -> None:
    try:
        for filesystem, target in (("proc", "/proc"), ("sysfs", "/sys")):
            subprocess.run(
                [BUSYBOX, "mount", "-t", filesystem, filesystem, target], check=True
            )

        mounts = Path("/proc/mounts").read_text().splitlines()
        if not any(line.split()[1:3] == ["/dev", "devtmpfs"] for line in mounts):
            subprocess.run(
                [BUSYBOX, "mount", "-t", "devtmpfs", "devtmpfs", "/dev"], check=True
            )

        for target in ("/tmp", "/run"):
            subprocess.run(
                [BUSYBOX, "mount", "-t", "tmpfs", "tmpfs", target], check=True
            )

        run_job = "sandbox.run=1" in Path("/proc/cmdline").read_text().split()
        program = "runner" if run_job else "check"
        subprocess.run(
            [sys.executable, "-I", f"/opt/sandbox/{program}/main.py"], check=True
        )
    except (OSError, subprocess.CalledProcessError) as error:
        print("PYTHON_SANDBOX_FAILED", flush=True)
        print(error, file=sys.stderr, flush=True)
    finally:
        os.execv(BUSYBOX, [BUSYBOX, "reboot", "-f"])


if __name__ == "__main__":
    main()
