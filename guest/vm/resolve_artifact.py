from guest.vm.architecture import Architecture
from guest.vm.artifact import Artifact
from guest.vm.ensure_image import ensure_image


def resolve_artifact(
    reference: str, arch: Architecture, *, pull: bool = False
) -> Artifact:
    return Artifact(ensure_image(reference, arch, pull=pull), arch)
