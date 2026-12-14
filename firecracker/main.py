from pathlib import Path
from socketserver import UnixStreamServer

from firecracker.request_handler import RequestHandler


def main() -> None:
    socket = Path("/run/firecracker/executor.sock")
    socket.unlink(missing_ok=True)
    with UnixStreamServer(str(socket), RequestHandler) as server:
        server.serve_forever()
