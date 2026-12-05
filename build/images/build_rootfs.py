from build.images.fingerprint import fingerprint
from guest.vm.guest import Guest
from guest.vm.run import run


def build_rootfs(guest: Guest, push: bool) -> None:
    arguments = {
        "DEBIAN_IMAGE": guest.debian_image,
        "PYTHON_IMAGE": guest.python.image,
        "INPUTS_SHA256": fingerprint(guest),
    }
    command = [
        "docker",
        "buildx",
        "build",
        "--platform",
        f"linux/{guest.arch.platform}",
        "-f",
        "build/Dockerfile.rootfs",
        "--tag",
        guest.python.rootfs_image.replace("{arch}", guest.arch.platform),
    ]
    for name, value in arguments.items():
        command.extend(("--build-arg", f"{name}={value}"))
    run(*command, "--push" if push else "--load", ".")
