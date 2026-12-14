import json
import sys
from socketserver import StreamRequestHandler

from firecracker.run_vm import run_vm


class RequestHandler(StreamRequestHandler):
    def handle(self) -> None:
        self.connection.settimeout(5)
        try:
            request = self.rfile.readline(256 * 1024)
            if not request.endswith(b"\n"):
                raise ValueError("Invalid request size")
            job = json.loads(request)
            result = run_vm(job["language"], job["version"], request)
        except TimeoutError:
            result = b'{"error":"microVM timed out before accepting the job"}\n'
        except (OSError, ValueError, KeyError, TypeError, RuntimeError) as error:
            print(f"VM request failed: {error}", file=sys.stderr, flush=True)
            result = b'{"error":"microVM unavailable"}\n'
        self.wfile.write(result)
