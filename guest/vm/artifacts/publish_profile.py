from pathlib import PurePosixPath

from build.rootfs.fingerprint import fingerprint
from guest.vm.docker.run import run
from guest.vm.models.artifact import Artifact
from guest.vm.models.boot_config import BootConfig
from guest.vm.models.guest import Guest


def publish_profile(
    guest: Guest, kernel: Artifact, rootfs: Artifact, container: str
) -> None:
    execute = ("docker", "exec", container)
    saved = run(*execute, "cat", str(rootfs.directory / "inputs.sha256"), capture=True)
    if saved.strip() != fingerprint(guest):
        raise ValueError(
            f"Stale Python {guest.minor} rootfs. Run make build before make up."
        )
    profile = BootConfig(kernel.directory / "vmlinux", rootfs.directory / "rootfs.ext4")
    directory = PurePosixPath("/vm/profiles") / guest.arch.value
    run(*execute, "mkdir", "-p", str(directory))
    stage = run(
        *execute, "mktemp", str(directory / ".profile.XXXXXX"), capture=True
    ).strip()
    try:
        run(
            "docker",
            "exec",
            "-i",
            container,
            "tee",
            stage,
            input_text=profile.as_json(),
            capture=True,
        )
        run(*execute, "mv", stage, str(directory / f"python-{guest.minor}.json"))
    finally:
        run(*execute, "rm", "-f", stage)
