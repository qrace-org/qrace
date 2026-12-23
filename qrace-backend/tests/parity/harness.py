# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Starts a backend's API and a mock MSS for it, for the parity and performance runs"""

import asyncio
import base64
import json
import os
import shutil
import socket
import sqlite3
import subprocess
import threading
import time
from pathlib import Path
from typing import Any, Dict, List, Optional

import httpx
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import padding
from websockets.asyncio.server import serve

ROOT = Path(__file__).parents[2]
FIXTURES = ROOT / "tests" / "fixtures"
JWT_SECRET = "78e79946910251b0db6237d5eb38ece76225cf613da22b79ff4fe76d534c14fc"
DEVICES = {
    "system_test": ("backend_config.toml", "dummy_system.seed.toml"),
    "sim_1q": ("backend_config.simq1.toml", "sim_1q.seed.toml"),
}
_PSS = padding.PSS(
    mgf=padding.MGF1(hashes.SHA256()), salt_length=padding.PSS.MAX_LENGTH
)


def load_private_key(name: str):
    """Loads one of the fixtures' private keys

    Args:
        name: the file's name

    Returns:
        the private key
    """
    return serialization.load_pem_private_key((FIXTURES / name).read_bytes(), None)


MSS_KEY = load_private_key("mss_private_key.pem")
BCC_PUBLIC_KEY = serialization.load_pem_public_key(
    (FIXTURES / "public-bcc-key.pem").read_bytes()
)


def mss_sign(message: str) -> str:
    """Signs a message as MSS does

    Args:
        message: the message

    Returns:
        the signature in base64
    """
    return base64.b64encode(
        MSS_KEY.sign(message.encode(), _PSS, hashes.SHA256())
    ).decode()


def decrypt_token(access_token: str) -> str:
    """Decrypts a /token response's token as MSS does

    Args:
        access_token: the encrypted token

    Returns:
        the job's JWT
    """
    oaep = padding.OAEP(
        mgf=padding.MGF1(hashes.SHA256()), algorithm=hashes.SHA256(), label=None
    )
    return MSS_KEY.decrypt(base64.b64decode(access_token), oaep).decode()


def free_port() -> int:
    """Gets a free TCP port on the loopback"""
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return sock.getsockname()[1]


class MockMss:
    """A MSS websocket server that records events, and can refuse or ignore them"""

    def __init__(self):
        self.port = free_port()
        self.events: List[Dict[str, str]] = []
        self.paths: List[str] = []
        # "accept", "reject" or "silent"
        self.mode = "accept"
        self.bad_handshakes = 0
        ready = threading.Event()
        threading.Thread(target=self._run, args=(ready,), daemon=True).start()
        ready.wait()

    def _run(self, ready: threading.Event) -> None:
        async def main():
            async with serve(self._handle, "127.0.0.1", self.port, max_size=None):
                ready.set()
                await asyncio.Future()

        asyncio.run(main())

    async def _handle(self, websocket) -> None:
        headers = websocket.request.headers
        message = (
            f"{headers['x-id']}-{headers['x-request-id']}-{headers['x-timestamp']}"
        )
        try:
            BCC_PUBLIC_KEY.verify(
                base64.b64decode(headers["x-signature"]),
                message.encode(),
                _PSS,
                hashes.SHA256(),
            )
        except Exception:
            self.bad_handshakes += 1
            await websocket.close(1008)
            return
        self.paths.append(websocket.request.path)
        async for frame in websocket:
            event = json.loads(frame)
            self.events.append({"device": headers["x-id"], "frame": frame})
            if self.mode == "silent":
                continue
            reply = {"id": event["id"], "status": "success"}
            if self.mode == "reject":
                reply = {"id": event["id"], "status": "error", "detail": "no thanks"}
            await websocket.send(json.dumps(reply))


class Backend:
    """One backend's API process, with its own storage, database and mock MSS"""

    def __init__(
        self,
        command: List[str],
        folder: Path,
        overrides: Optional[Dict[str, str]] = None,
        devices: Optional[List[str]] = None,
    ):
        """
        Args:
            command: the program and its first arguments, before the env files
            folder: an empty folder for its files
            overrides: settings that differ from the defaults
            devices: the devices to serve; default: all of DEVICES
        """
        self.folder = folder
        self.mss = MockMss()
        self.port = free_port()
        self.url = f"http://127.0.0.1:{self.port}"
        self.database = folder / "booking.db"
        self.devices = devices or list(DEVICES)
        env_files = []
        for prefix in self.devices:
            env_file = folder / f"{prefix}.env"
            env_file.write_text(
                "".join(
                    f"BCC_{name}={value}\n"
                    for name, value in self._settings(prefix, overrides or {}).items()
                )
            )
            env_files += ["--env-file", str(env_file)]
        environment = {
            key: value
            for key, value in os.environ.items()
            if not key.startswith("BCC_")
        }
        environment["BCC_ENV_FILE"] = env_files[1]
        self.log = (folder / "api.log").open("w")
        self.started_at = time.monotonic()
        self.process = subprocess.Popen(
            [*command, *env_files, "--port", str(self.port)],
            cwd=ROOT,
            env=environment,
            stdout=self.log,
            stderr=subprocess.STDOUT,
        )
        self._wait_until_ready()
        self.ready_after = time.monotonic() - self.started_at

    def _settings(self, prefix: str, overrides: Dict[str, str]) -> Dict[str, Any]:
        backend_config, seed = DEVICES[prefix]
        # a copy, which a recalibration writes to
        seed_file = self.folder / seed
        shutil.copy(FIXTURES / seed, seed_file)
        settings = {
            "DEFAULT_PREFIX": prefix,
            "APP_SETTINGS": "test",
            "STORAGE_ROOT": self.folder / "storage",
            "BACKEND_SETTINGS": FIXTURES / backend_config,
            "CALIBRATION_SEED": seed_file,
            "HARDWARE_CONFIG_FILE": FIXTURES / "dummy-hardware-config.json",
            "INSTRUMENTS_FILE": FIXTURES / "dummy-instruments.yml",
            "MSS_MACHINE_ROOT_URL": f"http://127.0.0.1:{self.mss.port}",
            "MACHINE_ROOT_URL": "http://localhost:8000",
            "BOOKING_DB_URL": f"sqlite:///{self.database}",
            "JWT_SECRET": JWT_SECRET,
            "MSS_PUBLIC_KEY_PATH": FIXTURES / "mss_public_key.pem",
            "PRIVATE_KEY_FILE": FIXTURES / "private-bcc-key.pem",
            "MSS_NONCE_TTL": 200,
            "JWT_TTL": 600,
            "MSS_RESPONSE_TIMEOUT": 2,
            "MSS_CONNECTION_TIMEOUT": 2,
            "MSS_CONNECTION_MAX_ATTEMPTS": 1,
            "MSS_MAX_RECONNECTION_DELAY": 0,
            "MAX_TIME_SLOT_LENGTH": 3600,
            "MIN_TIME_SLOT_LENGTH": 2,
            "MAX_SLOTS_PER_DAY": 2,
            "MAX_IDLE_TIME": 1,
            "DEFAULT_RECALIBRATION_INTERVAL": 100000,
            "CORS_ORIGINS": "http://allowed.example,testclient",
            "LOG_LEVEL": "ERROR",
        }
        return settings | overrides

    def _wait_until_ready(self) -> None:
        deadline = time.monotonic() + 120
        while time.monotonic() < deadline:
            if self.process.poll() is not None:
                break
            try:
                httpx.get(f"{self.url}/health", timeout=1)
                return
            except httpx.HTTPError:
                time.sleep(0.02)
        raise RuntimeError(
            f"the API did not start: {(self.folder / 'api.log').read_text()}"
        )

    def query(self, statement: str, parameters: tuple = ()) -> List[tuple]:
        """Runs a statement on the backend's database

        Args:
            statement: the SQL
            parameters: its parameters

        Returns:
            the rows
        """
        with sqlite3.connect(self.database, timeout=10) as connection:
            rows = connection.execute(statement, parameters).fetchall()
        return rows

    def stop(self) -> None:
        """Stops the API"""
        self.process.terminate()
        try:
            self.process.wait(timeout=20)
        except subprocess.TimeoutExpired:
            self.process.kill()
        self.log.close()
