import json
import platform
import re
import socket
import subprocess
from contextlib import suppress
from pathlib import Path
from tempfile import TemporaryDirectory


def run_vm(language: str, version: str, request: bytes) -> bytes:
    if language != "python" or not re.fullmatch(r"3\.\d{2}", version):
        raise ValueError("Unsupported runtime")
    profile = Path("/vm/profiles") / platform.machine() / f"python-{version}.json"
    config = json.loads(profile.read_text())
    with TemporaryDirectory() as directory, socket.socket(socket.AF_UNIX) as listener:
        vsock = f"{directory}/guest.sock"
        listener.bind(f"{vsock}_5000")
        listener.listen(1)
        listener.settimeout(15)
        config["vsock"] = {"guest_cid": 3, "uds_path": vsock}
        config["boot-source"]["boot_args"] += " sandbox.run=1"
        path = Path(directory) / "boot.json"
        path.write_text(json.dumps(config))
        with subprocess.Popen(
            ["firecracker", "--no-api", "--config-file", str(path)],
            stdin=subprocess.DEVNULL,
        ) as vm:
            try:
                channel, _ = listener.accept()
                with channel:
                    channel.settimeout(2)
                    channel.sendall(request)
                    channel.settimeout(8)
                    try:
                        with channel.makefile("rb") as reader:
                            result = reader.readline(1024 * 1024)
                    except TimeoutError:
                        return b'{"stdout":"","stderr":"Guest timed out","exit_code":124}\n'
                    except ConnectionError:
                        result = b""
                    if not result.endswith(b"\n"):
                        return b'{"stdout":"","stderr":"Guest terminated unexpectedly","exit_code":126}\n'
                    with suppress(ConnectionError):
                        channel.sendall(b"\n")
                    return result
            finally:
                vm.kill()
