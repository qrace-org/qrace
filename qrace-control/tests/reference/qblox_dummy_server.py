# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Puts the dummy cluster of qblox-instruments behind a TCP socket.

The cluster tests of qrace-control can then run against the vendor's own model of a cluster:

    uv run --python 3.12 --with qblox-instruments==1.4.2 \
        tests/reference/qblox_dummy_server.py --port 5026
    QRACE_CONTROL_TEST_QBLOX_ADDRESS=127.0.0.1:5026 \
        cargo test -p qrace-control --test qblox -- --test-threads=1 cluster:: --skip emulated_cluster:: --skip played_cluster::

The dummy is one cluster shared by every connection, hence the single test thread.
"""

import argparse
import asyncio
import socketserver
import threading

from qblox_instruments import ClusterType
from qblox_instruments.ieee488_2 import ClusterDummyTransport

DEFAULT_PORT = 5026
MODULES = {2: ClusterType.CLUSTER_QCM, 4: ClusterType.CLUSTER_QRM}
COMMAND_END = b"\n"
RESPONSE_END = b"\r\n"
BLOCK_START = b"#"
QUOTE = b'"'


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--port", type=int, default=DEFAULT_PORT)
    port = parser.parse_args().port

    server = socketserver.ThreadingTCPServer(("127.0.0.1", port), ClientHandler)
    server.daemon_threads = True
    server.transport = ClusterDummyTransport(MODULES)
    server.lock = threading.Lock()
    print(f"qblox-instruments dummy cluster listening on 127.0.0.1:{port}", flush=True)
    server.serve_forever()


class ClientHandler(socketserver.StreamRequestHandler):
    def handle(self) -> None:
        while True:
            command = read_command(self.rfile)
            if command is None:
                return
            text, block = command
            if not text.strip():
                continue
            with self.server.lock:
                answer = execute(self.server.transport, text, block)
            if answer is not None:
                self.wfile.write(answer)
                self.wfile.flush()


def read_command(stream) -> tuple[str, bytes | None] | None:
    """Reads one command: its text, and the binary block that ends it, if any."""
    text = b""
    is_quoted = False
    while True:
        byte = stream.read(1)
        if not byte:
            return None
        if byte == COMMAND_END and not is_quoted:
            return text.decode(), None
        if byte == BLOCK_START and not is_quoted:
            digit_count = int(stream.read(1))
            length = int(stream.read(digit_count))
            data = stream.read(length)
            stream.readline()
            header = BLOCK_START + str(digit_count).encode() + str(length).encode()
            return text.decode(), header + data
        if byte == QUOTE:
            is_quoted = not is_quoted
        text += byte


def execute(transport, text: str, block: bytes | None) -> bytes | None:
    """Runs a command on the dummy and returns the bytes a cluster would answer with."""
    clear_output(transport)
    if block is None:
        asyncio.run(transport.write(text))
    else:
        asyncio.run(transport.write_binary(text.encode(), block))

    if not text.split()[0].endswith("?"):
        return None
    has_line = transport._data_out is not None
    has_blocks = transport._bin_out is not None
    if has_blocks and not has_line:
        return bytes(transport._bin_out)
    return str(transport._data_out if has_line else 0).encode() + RESPONSE_END


def clear_output(transport) -> None:
    """The dummy keeps its last answer; an answer must belong to the command just run."""
    targets = [transport, *(module for module in transport._modules.values() if module)]
    for target in targets:
        target._data_out = None
        target._bin_out = None


if __name__ == "__main__":
    main()
