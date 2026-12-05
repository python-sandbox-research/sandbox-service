from dataclasses import dataclass

from guest.vm.architecture import Architecture
from guest.vm.kernel_config import KernelConfig
from guest.vm.python_image import PythonImage
from guest.vm.python_minor import PythonMinor


@dataclass(frozen=True)
class Guest:
    minor: PythonMinor
    python: PythonImage
    arch: Architecture
    kernel: KernelConfig
    debian_image: str
