from collections.abc import Mapping
from dataclasses import dataclass

from guest.vm.kernel_config import KernelConfig
from guest.vm.python_image import PythonImage
from guest.vm.python_minor import PythonMinor


@dataclass(frozen=True)
class Config:
    debian_image: str
    firecracker_image: str
    firecracker_version: str
    vm_data_volume: str
    kernel: KernelConfig
    python_images: Mapping[PythonMinor, PythonImage]
