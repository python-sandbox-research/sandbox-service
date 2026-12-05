from collections.abc import Iterator
from contextlib import contextmanager

from guest.vm.architecture import Architecture
from guest.vm.config import Config
from guest.vm.ensure_image import ensure_image
from guest.vm.run import run


@contextmanager
def artifact_store(config: Config, host: Architecture) -> Iterator[str]:
    image_id = ensure_image(config.debian_image, host, pull=True)
    container = run(
        "docker",
        "run",
        "--pull",
        "never",
        "--detach",
        "--rm",
        "--network",
        "none",
        "--platform",
        f"linux/{host.platform}",
        "--cap-drop",
        "ALL",
        "--security-opt",
        "no-new-privileges:true",
        "--mount",
        f"type=volume,source={config.vm_data_volume},target=/vm",
        image_id,
        "sleep",
        "infinity",
        capture=True,
    ).strip()
    try:
        yield container
    finally:
        run("docker", "rm", "--force", container, capture=True)
