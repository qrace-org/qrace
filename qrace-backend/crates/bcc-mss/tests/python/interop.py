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
"""The Python backend's side of the interoperability tests of bcc-mss"""

import base64
import sys
from pathlib import Path
from types import SimpleNamespace

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import padding

from services.booking.service import create_mss_jwt_token, get_mss_token_claims
from services.external.mss.auth import get_private_key, sign_message

_PSS = padding.PSS(
    mgf=padding.MGF1(hashes.SHA256()), salt_length=padding.PSS.MAX_LENGTH
)
_OAEP = padding.OAEP(
    mgf=padding.MGF1(hashes.SHA256()), algorithm=hashes.SHA256(), label=None
)


def _public_key(file: str):
    return serialization.load_pem_public_key(Path(file).read_bytes())


def sign(key: str, message: str):
    """Signs as the backend does"""
    print(sign_message(get_private_key(Path(key), None), message=message))


def sign_with_salt(key: str, message: str, length: str):
    """Signs with a salt of the given length"""
    scheme = padding.PSS(mgf=padding.MGF1(hashes.SHA256()), salt_length=int(length))
    signature = get_private_key(Path(key), None).sign(
        message.encode(), scheme, hashes.SHA256()
    )
    print(base64.b64encode(signature).decode())


def verify(key: str, message: str, signature: str):
    """Verifies as the backend does"""
    try:
        _public_key(key).verify(
            base64.b64decode(signature), message.encode(), _PSS, hashes.SHA256()
        )
        print(True)
    except InvalidSignature:
        print(False)


def encrypt(key: str, message: str):
    """Encrypts as the backend encrypts a token"""
    encrypted = _public_key(key).encrypt(message.encode(), _OAEP)
    print(base64.b64encode(encrypted).decode())


def decrypt(key: str, encrypted: str):
    """Decrypts as MSS does"""
    private_key = get_private_key(Path(key), None)
    print(private_key.decrypt(base64.b64decode(encrypted), _OAEP).decode())


def write_keys(key: str, folder: str):
    """Writes the key in every form it may be given in"""
    private_key = get_private_key(Path(key), None)
    encrypted = serialization.BestAvailableEncryption(b"pass word")
    plain = serialization.NoEncryption()
    formats = {
        "pkcs8": serialization.PrivateFormat.PKCS8,
        "traditional": serialization.PrivateFormat.TraditionalOpenSSL,
    }
    for name, form in formats.items():
        for suffix, encryption in (("", plain), ("-encrypted", encrypted)):
            pem = private_key.private_bytes(
                serialization.Encoding.PEM, form, encryption
            )
            (Path(folder) / f"{name}{suffix}.pem").write_bytes(pem)


def token(secret: str, job_id: str, user_id: str):
    """Issues a job's token as the backend does"""
    user = SimpleNamespace(id=user_id)
    print(create_mss_jwt_token(user, job_id=job_id, secret_key=secret, ttl=100))


def claims(secret: str, value: str):
    """Reads a job's token as the backend does"""
    read = get_mss_token_claims(value, secret_key=secret)
    print(f"{read.job_id}|{read.user_id}|{read.is_pulse_allowed}")


if __name__ == "__main__":
    globals()[sys.argv[1]](*sys.argv[2:])
