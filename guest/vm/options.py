import argparse
from typing import Literal

from guest.vm.architecture import Architecture
from guest.vm.python_minor import PythonMinor


class Options(argparse.Namespace):
    action: Literal["prepare", "check"]
    version: PythonMinor | Literal["all"]
    architecture: Architecture | None
