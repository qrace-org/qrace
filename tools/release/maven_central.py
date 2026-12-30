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

"""Signs Java's packages and publishes them to Maven Central.

uv run --project tools tools/release/maven_central.py <qrace-java-<version>.tar.gz>

It needs the account's token in MAVEN_CENTRAL_USERNAME and MAVEN_CENTRAL_PASSWORD, and gpg with the key to sign with,
whose passphrase is in MAVEN_SIGNING_PASSPHRASE. What Central asks for: https://central.sonatype.org/publish/requirements/
"""

import base64
import io
import json
import os
import subprocess
import sys
import tarfile
import time
import urllib.error
import urllib.parse
import urllib.request
import uuid
import zipfile
from collections.abc import Callable
from pathlib import Path

PUBLISHER = "https://central.sonatype.com/api/v1/publisher"
PUBLISHED = "https://repo1.maven.org/maven2"
SIGNED_SUFFIXES = (".jar", ".module", ".pom")
CHECKSUM_SUFFIXES = (".md5", ".sha1", ".sha256", ".sha512")
SECONDS_BETWEEN_LOOKS = 15
# Central takes minutes to check a bundle and to put it on its servers.
MAX_LOOKS = 120


def main(archive: str) -> int:
    """Publishes the packages in an archive that tools/release/pack.sh made. Fails if Central refuses them."""
    path = Path(archive)
    if is_published(path):
        print(f"{path.name} is there already")
        return 0
    token = f"{os.environ['MAVEN_CENTRAL_USERNAME']}:{os.environ['MAVEN_CENTRAL_PASSWORD']}"
    authorization = f"Bearer {base64.b64encode(token.encode()).decode()}"
    bundle = make_bundle(path, sign)
    deployment = send(bundle, path.name.removesuffix(".tar.gz"), authorization)
    print(f"Sent as {deployment}")
    return wait_until_published(deployment, authorization)


def is_published(archive: Path) -> bool:
    """Whether Central has the packages of an archive, which it takes all at once or not at all."""
    with tarfile.open(archive) as repository:
        name = next(name for name in repository.getnames() if name.endswith(".pom"))
    request = urllib.request.Request(f"{PUBLISHED}/{name.partition('/')[2]}", method="HEAD")
    try:
        with urllib.request.urlopen(request, timeout=60):
            return True
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return False
        raise


def make_bundle(archive: Path, sign: Callable[[bytes], bytes]) -> bytes:
    """Makes what Central takes of a Maven repository: its packages, each file with its checksums and a signature.

    Args:
        archive: The repository's folder, packed.
        sign: Gives the signature of a file's bytes.

    Returns:
        The bytes of a zip file.
    """
    bundle = io.BytesIO()
    with tarfile.open(archive) as repository, zipfile.ZipFile(bundle, "w", zipfile.ZIP_DEFLATED) as target:
        for member in repository.getmembers():
            # The archive holds one folder, which is not part of a package's path.
            _, _, name = member.name.partition("/")
            is_checksum = name.endswith(CHECKSUM_SUFFIXES)
            if not name.removesuffix(Path(name).suffix if is_checksum else "").endswith(SIGNED_SUFFIXES):
                continue
            content = repository.extractfile(member).read()
            target.writestr(name, content)
            if not is_checksum:
                target.writestr(f"{name}.asc", sign(content))
    return bundle.getvalue()


def sign(content: bytes) -> bytes:
    """Signs with the key that gpg has."""
    passphrase, writer = os.pipe()
    os.write(writer, os.environ["MAVEN_SIGNING_PASSPHRASE"].encode())
    os.close(writer)
    command = ["gpg", "--batch", "--pinentry-mode", "loopback", "--passphrase-fd", str(passphrase)]
    command += ["--armor", "--detach-sign"]
    try:
        return subprocess.run(command, input=content, stdout=subprocess.PIPE, check=True, pass_fds=[passphrase]).stdout
    finally:
        os.close(passphrase)


def send(bundle: bytes, name: str, authorization: str) -> str:
    """Sends a bundle, which Central publishes once it has found no fault with it. Gives the id to ask about it with."""
    boundary = uuid.uuid4().hex
    head = f'--{boundary}\r\nContent-Disposition: form-data; name="bundle"; filename="{name}.zip"\r\n'
    head += "Content-Type: application/octet-stream\r\n\r\n"
    body = head.encode() + bundle + f"\r\n--{boundary}--\r\n".encode()
    headers = {"Content-Type": f"multipart/form-data; boundary={boundary}"}
    query = urllib.parse.urlencode({"name": name, "publishingType": "AUTOMATIC"})
    return _post(f"/upload?{query}", body, authorization, headers).decode().strip()


def wait_until_published(deployment: str, authorization: str) -> int:
    """Waits until Central publishes a bundle or refuses it, and prints why it did."""
    for _ in range(MAX_LOOKS):
        try:
            status = json.loads(_post(f"/status?id={deployment}", b"", authorization))
        except OSError as error:
            print(f"Central did not answer: {error}", file=sys.stderr)
            time.sleep(SECONDS_BETWEEN_LOOKS)
            continue
        state = status["deploymentState"]
        # What is being published has been found right, and cannot be stopped.
        if state in ("PUBLISHING", "PUBLISHED"):
            print(state)
            return 0
        if state == "FAILED":
            print(json.dumps(status.get("errors"), indent=2), file=sys.stderr)
            return 1
        time.sleep(SECONDS_BETWEEN_LOOKS)
    print("Central has not decided yet. See https://central.sonatype.com/publishing", file=sys.stderr)
    return 1


def _post(path: str, body: bytes, authorization: str, headers: dict[str, str] | None = None) -> bytes:
    request = urllib.request.Request(PUBLISHER + path, body, {"Authorization": authorization, **(headers or {})})
    with urllib.request.urlopen(request, timeout=300) as response:
        return response.read()


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
