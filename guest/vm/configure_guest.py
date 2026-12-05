from guest.vm.architecture import Architecture
from guest.vm.config import Config
from guest.vm.guest import Guest
from guest.vm.python_minor import PythonMinor


def configure_guest(config: Config, minor: PythonMinor, arch: Architecture) -> Guest:
    return Guest(
        minor=minor,
        python=config.python_images[minor],
        arch=arch,
        kernel=config.kernel,
        debian_image=config.debian_image,
    )
