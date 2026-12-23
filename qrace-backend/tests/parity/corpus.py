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
"""The requests replayed against both APIs, and what is recorded of each answer"""

import json
import re
import time
from datetime import datetime, timedelta, timezone
from typing import Any, Dict, List, Optional, Union
from urllib.parse import unquote

import httpx
import jwt

from .harness import FIXTURES, JWT_SECRET, Backend, decrypt_token, mss_sign

ADMIN = "11111111-1111-4111-8111-111111111111"
ALICE = "22222222-2222-4222-8222-222222222222"
BOB = "33333333-3333-4333-8333-333333333333"
GHOST = "44444444-4444-4444-8444-444444444444"
JOBS = [f"aaaaaaaa-aaaa-4aaa-8aaa-{index:012d}" for index in range(12)]
_FIXED_IDS = {ADMIN, ALICE, BOB, GHOST, *JOBS}
_HEADERS = (
    "content-type",
    "content-length",
    "allow",
    "location",
    "vary",
    "access-control-allow-origin",
    "access-control-allow-credentials",
    "access-control-allow-methods",
    "access-control-allow-headers",
    "access-control-max-age",
    "access-control-expose-headers",
    "accept-ranges",
    "content-range",
    "content-disposition",
    "transfer-encoding",
)
_UUID = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")
_TIME = re.compile(r"\d{4}-\d\d-\d\d[T ]\d\d:\d\d:\d\d(\.\d+)?(Z|\+00:00)?")
_EMAIL_DOMAIN = re.compile(r"@[a-z]{10}\.com")
_BOUNDARY = "parity-boundary"


def normalise(text: str) -> str:
    """Replaces what differs from run to run, keeping the shape of each value

    Args:
        text: a body, header or stored value

    Returns:
        the text with generated ids, times and random names masked
    """
    text = _UUID.sub(lambda m: m[0] if m[0] in _FIXED_IDS else "<uuid>", text)
    text = _TIME.sub(lambda m: re.sub(r"\d", "0", m[0]), text)
    text = re.sub(r'"(exp|timestamp)": ?[\d.]+', r'"\1":0', text)
    return _EMAIL_DOMAIN.sub("@<random>.com", text)


class Client:
    """Sends requests to one backend and records its answers"""

    def __init__(self, backend: Backend):
        self.backend = backend
        self.http = httpx.Client(base_url=backend.url, timeout=30)
        self.records: List[Dict[str, Any]] = []
        self.counter = 0

    def call(
        self,
        label: str,
        method: str,
        path: str,
        *,
        user: Optional[str] = None,
        admin: Optional[str] = None,
        signed_path: Optional[str] = None,
        token: Optional[str] = None,
        headers: Optional[Dict[str, Any]] = None,
        body: Union[None, str, bytes, dict, list] = None,
        content_type: Optional[str] = "application/json",
        nonce: Optional[str] = None,
        age: float = 0,
        should_record: bool = True,
    ) -> httpx.Response:
        """Sends a request, signed as MSS would if a user is given

        Args:
            label: what the request tries, which names it in the comparison
            method: the HTTP method
            path: the path and query
            user: the MSS user id to sign the request as
            admin: the x-mss-is-admin header
            signed_path: the path to sign, if not the request's
            token: a bearer token
            headers: more headers, which override the others
            body: the body; a dict or list is sent as JSON
            content_type: the content-type of a body
            nonce: the nonce to sign with; default: a new one
            age: how many seconds ago the request was signed
            should_record: whether to compare the answer

        Returns:
            the response
        """
        self.counter += 1
        sent: Dict[str, str] = {}
        if user is not None:
            request_id = nonce or f"nonce-{self.counter}-{time.time()}"
            timestamp = f"{time.time() - age}"
            route = signed_path or unquote(path.split("?")[0])
            message = f"{user}|{request_id}|{timestamp}|{admin or ''}|{method}|{route}"
            sent = {
                "x-mss-user-id": user,
                "x-mss-request-id": request_id,
                "x-mss-timestamp": timestamp,
                "x-mss-signature": mss_sign(message),
            }
        if admin is not None:
            sent["x-mss-is-admin"] = admin
        if token is not None:
            sent["authorization"] = f"Bearer {token}"
        content = None
        if body is not None:
            if isinstance(body, (dict, list)):
                content = json.dumps(body).encode()
            else:
                content = body.encode() if isinstance(body, str) else body
            if content_type is not None:
                sent["content-type"] = content_type
        sent |= headers or {}
        url = self.backend.url + path
        response = self.http.request(method, url, content=content, headers=sent)
        if should_record:
            self._record(label, response, sent)
        return response

    def upload(
        self,
        label: str,
        job: Union[str, bytes, None],
        *,
        token: Optional[str],
        path: str = "/jobs",
        field: str = "upload_file",
        filename: Optional[str] = "job.json",
    ) -> httpx.Response:
        """Uploads a job file as multipart form data

        Args:
            label: what the request tries
            job: the file's content; None for a form without the field
            token: the bearer token
            path: the path and query
            field: the form field's name
            filename: the part's file name; None makes it a plain field

        Returns:
            the response
        """
        body = b""
        if job is not None:
            content = job.encode() if isinstance(job, str) else job
            disposition = f'form-data; name="{field}"'
            if filename is not None:
                disposition += f'; filename="{filename}"'
            body += (
                f"--{_BOUNDARY}\r\nContent-Disposition: {disposition}\r\n\r\n".encode()
                + content
                + b"\r\n"
            )
        body += f"--{_BOUNDARY}--\r\n".encode()
        return self.call(
            label,
            "POST",
            path,
            token=token,
            body=body,
            content_type=f"multipart/form-data; boundary={_BOUNDARY}",
        )

    def token(
        self,
        label: str,
        user: str,
        job: str,
        pulse: Optional[bool] = None,
        should_record: bool = False,
    ) -> str:
        """Gets a job token as MSS does, recording its claims"""
        body = {"user_id": user, "job_id": job}
        if pulse is not None:
            body["is_pulse_allowed"] = pulse
        response = self.call(
            label, "POST", "/token", user=user, body=body, should_record=False
        )
        token = decrypt_token(response.json()["access_token"])
        if should_record:
            claims = jwt.decode(token, JWT_SECRET, algorithms=["HS256"])
            claims["exp"] = 0
            self.records.append(
                {
                    "label": label,
                    "status": response.status_code,
                    "headers": jwt.get_unverified_header(token),
                    "body": json.dumps(claims),
                }
            )
        return token

    def _record(
        self, label: str, response: httpx.Response, sent: Dict[str, str]
    ) -> None:
        headers = {
            name: response.headers[name]
            for name in _HEADERS
            if name in response.headers
        }
        # Starlette joins a set of methods, so its order changes from run to run
        if "allow" in headers:
            headers["allow"] = ", ".join(sorted(headers["allow"].split(", ")))
        if "location" in headers:
            headers["location"] = headers["location"].replace(
                str(self.backend.port), "PORT"
            )
        request_id = response.headers.get("x-request-id")
        if request_id is not None and request_id == sent.get("x-mss-request-id"):
            headers["x-request-id"] = "echoed"
        elif request_id is not None:
            headers["x-request-id"] = normalise(request_id)
        for name in ("etag", "last-modified"):
            if name in response.headers:
                headers[name] = "present"
        body = response.text
        if headers.get("content-type", "").startswith("multipart/byteranges"):
            boundary = headers["content-type"].split("boundary=")[1]
            body = body.replace(boundary, "BOUNDARY")
            headers["content-type"] = headers["content-type"].replace(
                boundary, "BOUNDARY"
            )
        if "openapi" in label and response.status_code == 200 and response.content:
            body = json.dumps(response.json(), sort_keys=True)
            headers.pop("content-length", None)
        self.records.append(
            {
                "label": label,
                "status": response.status_code,
                "headers": headers,
                "body": normalise(body),
            }
        )


def run_framework(client: Client) -> None:
    """Paths, methods, redirects, CORS, request ids and the docs"""
    call = client.call
    for path in (
        "/health",
        "/sim_1q/health",
        "/system_test/health",
        "/nope",
        "/sim_1q/nope",
        "/zzz/health",
        "/health/",
        "/sim_1q/health/",
        "/sim_1q",
        "/sim_1q/",
        "/health//",
        "//health",
        "/jobs/",
        "/jobs/x/",
        "/jobs/x/cancel/",
        "/bookings/",
        "/health?x=1",
        "/health/?q=a%20b",
        "/health%2F",
        "/%68ealth",
        "/nope/",
    ):
        call(f"GET {path}", "GET", path)
    for method in ("HEAD", "PUT", "DELETE", "POST", "OPTIONS", "PATCH"):
        for path in ("/health", "/jobs", "/jobs/x", "/jobs/x/cancel", "/", "/me"):
            call(f"{method} {path}", method, path)
        for path in ("/users/x", "/bookings", "/bookings/config", "/docs", "/token"):
            call(f"{method} {path}", method, path)
    call("redirect keeps method", "POST", "/switch/off/")
    call("request id echoed", "GET", "/nope", headers={"x-mss-request-id": "abc"})
    allowed = {"origin": "http://allowed.example"}
    refused = {"origin": "http://refused.example"}
    for label, origin in (("allowed", allowed), ("refused", refused)):
        call(f"CORS {label}", "GET", "/health", headers=origin)
        call(f"CORS {label} 404", "GET", "/nope", headers=origin)
        call(f"CORS {label} 401", "GET", "/me", headers=origin)
        call(f"CORS {label} 307", "GET", "/health/", headers=origin)
        for request_method in ("POST", "TRACE"):
            call(
                f"CORS {label} preflight {request_method}",
                "OPTIONS",
                "/jobs",
                headers=origin | {"access-control-request-method": request_method},
            )
        call(
            f"CORS {label} preflight headers",
            "OPTIONS",
            "/jobs",
            headers=origin
            | {
                "access-control-request-method": "GET",
                "access-control-request-headers": "x-custom, Authorization",
                "access-control-request-private-network": "true",
            },
        )
    call("OPTIONS with origin only", "OPTIONS", "/jobs", headers=allowed)
    for path in (
        "/docs",
        "/redoc",
        "/docs/oauth2-redirect",
        "/sim_1q/docs",
        "/sim_1q/redoc",
        "/openapi.json",
        "/sim_1q/openapi.json",
        "/docs/",
    ):
        call(f"openapi {path}" if "openapi" in path else f"GET {path}", "GET", path)
    call("HEAD openapi", "HEAD", "/openapi.json")


def run_auth(client: Client) -> None:
    """MSS signatures, nonces and admin"""
    call = client.call
    call("root", "GET", "/", user="")
    call("root of sim_1q", "GET", "/sim_1q/", user="")
    call("root unsigned", "GET", "/")
    call("signed for another path", "GET", "/sim_1q/", user="", signed_path="/")
    call("bad signature", "GET", "/", headers={"x-mss-signature": "AAAA"}, user="")
    call("bad base64", "GET", "/", headers={"x-mss-signature": "A"}, user="")
    call("bad timestamp", "GET", "/", headers={"x-mss-timestamp": "soon"}, user="")
    call("old", "GET", "/", user="", age=260)
    call("future", "GET", "/", user="", age=-60)
    call("first use", "GET", "/", user="", nonce="replayed")
    call("replay", "GET", "/", user="", nonce="replayed")
    call("same nonce, other device", "GET", "/sim_1q/", user="", nonce="replayed")
    for admin in (None, "false", "False", "True", "tRuE", "yes"):
        call(f"users as admin={admin}", "GET", "/users?limit=0", user="", admin=admin)
    call("query not signed", "GET", "/users?skip=1&limit=0", user="", admin="true")
    call("non-ascii user", "GET", "/me", headers={"x-mss-user-id": b"\xe9"}, user="x")


def run_users(client: Client) -> None:
    """Profiles, creation, listing and tokens"""
    call = client.call
    admin = {"user": ADMIN, "admin": "true"}
    call("no profile", "GET", "/me", user=ALICE)
    alice = {"id": ALICE, "name": "Alice", "email": "alice@example.com"}
    call("create", "POST", "/users", body=alice | {"extra": 1}, **admin)
    call("create again", "POST", "/users", body=alice, **admin)
    call("same email", "POST", "/users", body=alice | {"id": BOB}, **admin)
    bob = {"id": BOB, "name": "Bøb", "email": "bob", "is_admin": "no"}
    call("create lax", "POST", "/users", body=bob, **admin)
    call("create unauthenticated", "POST", "/users", body={})
    call("create not admin", "POST", "/users", body={}, user=ALICE)
    for label, body in (
        ("empty object", {}),
        ("wrong types", {"id": 1, "name": None, "email": [], "is_admin": "maybe"}),
        ("admin 2", alice | {"is_admin": 2}),
        ("list", [1]),
        ("string", '"abc"'),
        ("number", "3.5"),
        ("null", "null"),
        ("empty", b""),
        ("spaces", "  "),
        ("open brace", "{"),
        ("bad key", "{x"),
        ("single quotes", "{'a': 1}"),
        ("trailing comma", '{"a": 1,}'),
        ("trailing comma list", "[1,]"),
        ("extra data", "{} x"),
        ("missing colon", '{"a" 1}'),
        ("missing comma", '{"a": 1 "b": 2}'),
        ("unterminated", '{"a": "b'),
        ("control char", '{"a": "\x01"}'),
        ("bad escape", '{"a": "\\x"}'),
        ("bad unicode escape", '{"a": "\\u12"}'),
        ("non-ascii position", '{"é": }'),
        ("NaN id", '{"id": NaN, "name": "a", "email": "b"}'),
        ("invalid utf-8", b'{"a": "\xff"}'),
        ("duplicate key", '{"id": "d1", "id": 2, "name": "a", "email": "d"}'),
    ):
        call(f"create {label}", "POST", "/users", body=body, **admin)
    valid = json.dumps({"id": GHOST, "name": "G", "email": "g@x"})
    for content_type in (None, "text/plain", "application/xml"):
        call(
            f"create as {content_type}",
            "POST",
            "/users",
            body=valid,
            content_type=content_type,
            **admin,
        )
    call(
        "create as vendor json",
        "POST",
        "/users",
        body=valid,
        content_type="application/vnd.x+json; charset=utf-8",
        **admin,
    )
    call("delete ghost", "DELETE", f"/users/{GHOST}", **admin)
    call("me", "GET", "/me", user=ALICE)
    for query in (
        "",
        "?skip=1",
        "?limit=1&skip=1",
        "?limit=0",
        "?limit=-1",
        "?skip=-1",
        "?limit=",
        "?skip=",
        "?limit=abc",
        "?skip=1.5",
        "?skip=1.0",
        "?skip=+1",
        "?skip=%201%20",
        "?limit=1&limit=2",
        "?skip=x&limit=y",
    ):
        call(f"users{query}", "GET", f"/users{query}", **admin)
    call("delete unsigned", "DELETE", "/users/x")
    call("delete unknown", "DELETE", "/users/nobody", **admin)
    call("delete encoded", "DELETE", "/users/a%20b%25", **admin)
    call("delete slash", "DELETE", "/users/a%2Fb", **admin)

    claims = {"job_id": JOBS[0], "user_id": ALICE}
    call("token of another", "POST", "/token", user=BOB, body=claims)
    call("token unsigned", "POST", "/token", body={})
    call("token empty", "POST", "/token", user=ALICE, body={})
    call(
        "token bad types",
        "POST",
        "/token",
        user=ALICE,
        body={"job_id": 1, "user_id": True, "is_pulse_allowed": "x"},
    )
    client.token("token claims", ALICE, "not-a-uuid", should_record=True)
    client.token("token pulse", ALICE, JOBS[0], pulse=True, should_record=True)
    client.token("token creates user", GHOST, JOBS[0])
    call("created by token", "GET", "/me", user=GHOST)
    call("delete own", "DELETE", "/me", user=GHOST)
    call("after delete own", "GET", "/me", user=GHOST)


def run_bookings(client: Client, base: datetime) -> None:
    """Bookings and their refusals, at times after base"""
    call = client.call
    call("config", "GET", "/bookings/config", user=ALICE)
    call("config unsigned", "GET", "/bookings/config")

    def book(label, start, end, user=ALICE, path="/bookings"):
        body = {"start_utc": start, "end_utc": end}
        return call(label, "POST", path, user=user, body=body)

    def at(**offset):
        return (base + timedelta(**offset)).isoformat()

    first = book("book", at(), at(minutes=10))
    book("conflict", at(minutes=5), at(minutes=15), user=BOB)
    book("adjacent", at(minutes=10), at(minutes=20, microseconds=123), user=ALICE)
    book("conflict with fraction", at(minutes=15), at(minutes=25), user=BOB)
    book("too many", at(hours=2), at(hours=3))
    book("other user", at(hours=4), at(hours=4, minutes=10), user=BOB)
    book("other device", at(), at(minutes=10), path="/sim_1q/bookings")
    book("past", "2020-01-01T00:00:00Z", "2020-01-01T01:00:00Z")
    book("too short", at(days=1), at(days=1, seconds=1))
    book("too long", at(days=1), at(days=1, seconds=7000))
    book("ends first", at(days=1), at(hours=1))
    book("ends first naive", "2030-01-02T03:04:05.5", "2030-01-01T03:04:05+05:30")
    for index, start in enumerate(
        (
            "",
            "2030",
            "abc",
            "2030-01",
            "20300101",
            "2030-13-01T00:00:00",
            "2030-01-32T00:00:00",
            "2030-02-29T00:00:00",
            "2030-01-01T25:00:00",
            "2030-01-01T00:60:00",
            "2030-01-01T00:00:60",
            "2030-01-01T00",
            "2030-01-01T00:00:00.",
            "2030-01-01T00:00:00X",
            "2030-01-01X00:00",
            "2030/01/01",
            "2030-01-01T00:00:00+24:00",
            "2030-01-01T00:00:00+0530",
            "2030-01-01T00:00:00+05",
            " 2030-01-01",
            "2030-01-01 ",
            "1.5e3",
            "abcdefghijklm",
            "2030-aa-01",
            "2030-01-aa",
            "2030-01-01Taa",
            None,
            True,
            [],
            {},
            -1,
            5,
        )
    ):
        book(f"start {index} {start!r}", start, "2030-06-01T00:00:00")
    for index, (start, end) in enumerate(
        (
            ("2000-01-01", "2000-01-02"),
            ("2000-01-01 00:00", "2000-01-01t00:30"),
            ("2000-01-01T00:00:00.1234567Z", "2000-01-01_00:30:00.5-01:00"),
            (946684800, "946686600"),
            (946684800000, 946686600.25),
            ("946684800.5", "2000-01-01T00:30:00z"),
        )
    ):
        book(f"accepted then past {index}", start, end)
    book("in 2100 as numbers", 4102444800, "4102445400.5")
    call("book missing", "POST", "/bookings", user=ALICE, body={})
    call("book unsigned", "POST", "/bookings", body={})
    call("book bad json", "POST", "/bookings", body="{")

    day = base.date().isoformat()
    for query in (
        "",
        "?skip=1&limit=2",
        "?sort=-start_utc",
        "?sort=user_id&sort=-end_utc",
        "?sort=total_duration&sort=start_utc",
        "?sort=--start_utc",
        "?sort=device_name",
        f"?min_start_utc={day}T00:10:00Z",
        f"?max_start_utc={day}T00:00:00",
        f"?min_start_utc={day}T00:00:00%2B00:00&user_id={BOB}",
        f"?user_id={ALICE}",
        "?user_id=",
        "?min_start_utc=abc",
        "?max_start_utc=",
        "?limit=x&skip=y&min_start_utc=2030",
        "?limit=-1&skip=-1",
        "?sort=",
        "?sort=-",
        "?sort=nope",
        "?sort=-metadata",
        "?sort=model_config",
        "?sort=user",
        "?sort=-user",
        "?sort=__class__",
        "?sort=registry",
    ):
        call(f"bookings{query}", "GET", f"/bookings{query}", user=ALICE)
    call("bookings unsigned", "GET", "/bookings?limit=x")
    call("bookings of sim_1q", "GET", "/sim_1q/bookings", user=ALICE)

    booking_id = first.json()["id"]
    cancel = f"/bookings/{booking_id}/cancel"
    call("cancel by stranger", "POST", cancel, user="nobody")
    call("cancel not owner", "POST", cancel, user=BOB)
    call("cancel unknown", "POST", "/bookings/nothing/cancel", user=ALICE)
    call("cancel by new admin", "POST", cancel, user="nobody", admin="true")
    other = call(
        "book again",
        "POST",
        "/bookings",
        user=ALICE,
        body={"start_utc": at(hours=6), "end_utc": at(hours=6, minutes=10)},
    ).json()["id"]
    call("cancel own", "POST", f"/bookings/{other}/cancel", user=ALICE)
    for booking_id, start, end in (
        ("running", "2020-01-01 00:00:00.000000", "2099-01-01 00:00:00.000000"),
        ("ended", "2020-01-01 00:00:00.000000", "2020-01-02 00:00:00.000000"),
    ):
        client.backend.query(
            "INSERT INTO booking VALUES (?, ?, ?, ?, ?, ?)",
            (booking_id, ALICE, start, end, 1.0, "system_test"),
        )
        call(
            f"cancel {booking_id}", "POST", f"/bookings/{booking_id}/cancel", user=ALICE
        )
    client.backend.query("DELETE FROM booking WHERE id IN ('running', 'ended')")


def run_devices(client: Client) -> None:
    """Device properties before and after they are published"""
    call = client.call
    for path in (
        "/static-properties",
        "/dynamic-properties",
        "/sim_1q/static-properties",
    ):
        call(f"unpublished {path}", "GET", path, user=ALICE)
        call(f"unsigned {path}", "GET", path)
    token = client.token("t", ALICE, JOBS[0])
    client.upload("upload before publishing", _job(JOBS[0]), token=token)
    for prefix, suffix in (("system_test", ""), ("sim_1q", ".simq1")):
        info = json.loads((FIXTURES / f"static_properties{suffix}.json").read_text())
        calibration = json.loads(
            (FIXTURES / f"dynamic_properties{suffix}.json").read_text()
        )
        calibration["last_calibrated"] = "2030-01-01T00:00:00.000000Z"
        client.backend.query(
            "INSERT OR REPLACE INTO device_parameters VALUES (?, ?, ?)",
            (
                prefix,
                json.dumps(info, separators=(",", ":")),
                json.dumps(calibration, separators=(",", ":")),
            ),
        )
    for path in (
        "/static-properties",
        "/dynamic-properties",
        "/sim_1q/static-properties",
        "/sim_1q/dynamic-properties",
    ):
        call(f"published {path}", "GET", path, user=ALICE)


def _job(job_id: str, **params: Any) -> str:
    circuit = {
        "name": "x",
        "qasm": 'OPENQASM 3.0;\ninclude "stdgates.inc";\nbit[1] c;\nx $0;\nc[0] = measure $0;\n',
        "num_clbits": 1,
        "metadata": {},
    }
    merged = {"circuits": [circuit], "shots": 1024} | params
    return json.dumps({"job_id": job_id, "params": merged})


def job_file_variants() -> List[Union[str, bytes]]:
    """Job files that are refused, or read in some lax way, as vectors for both backends"""
    circuit = {"name": "x", "qasm": "OPENQASM 3.0;", "num_clbits": 1, "metadata": {}}
    params = {"circuits": [circuit], "shots": 1024}
    job = JOBS[11]
    variants: List[Any] = [
        {},
        {"params": {}},
        {"job_id": job},
        {"job_id": 1, "params": params},
        {"job_id": None, "params": None},
        {"job_id": job, "params": 9},
        {"job_id": job, "params": []},
        {
            "job_id": job,
            "params": "a string that is quite long, longer than fifty chars",
        },
        {"job_id": job, "params": {}},
        {"job_id": job, "params": {"qobj": {"experiments": []}}},
        {"job_id": job, "params": params, "extra": True},
        {"job_id": job, "params": params | {"extra": 1.5, "other": None}},
        {"job_id": job, "params": {"circuits": "hey", "shots": 1}},
        {"job_id": job, "params": {"circuits": [], "shots": 1}},
        {"job_id": job, "params": {"circuits": {}, "shots": 0}},
        {"job_id": job, "params": {"circuits": [1, "a"], "shots": -3}},
        {"job_id": job, "params": {"circuits": [{}], "shots": "x"}},
        {"job_id": job, "params": {"circuits": [circuit], "shots": 1.5}},
        {"job_id": job, "params": {"circuits": [circuit], "shots": "1.5"}},
        {"job_id": job, "params": {"circuits": [circuit], "shots": []}},
        {"job_id": job, "params": {"circuits": [circuit], "shots": None}},
        {"job_id": job, "params": params | {"meas_level": 3}},
        {"job_id": job, "params": params | {"meas_level": "1"}},
        {"job_id": job, "params": params | {"meas_level": None}},
        {"job_id": job, "params": params | {"meas_return": "both"}},
        {"job_id": job, "params": params | {"meas_return": 1}},
        {"job_id": job, "params": {"shots": 1, "circuits": [circuit | {"x": 1}]}},
        {
            "job_id": job,
            "params": {
                "shots": 1,
                "circuits": [
                    {"name": 1, "qasm": None, "num_clbits": -1, "metadata": []},
                    {"name": "a", "qasm": "b", "num_clbits": "two", "metadata": None},
                    {"qasm": "b", "num_clbits": 1.5},
                ],
            },
        },
        {"job_id": "é" * 40, "params": params | {"shots": "é" * 40}},
        {"job_id": job, "params": params | {"shots": 10**30}},
        {"job_id": job, "params": params | {"shots": 1.5e300}},
    ]
    texts = [json.dumps(variant, ensure_ascii=False) for variant in variants]
    texts += [json.dumps(variants[0], indent=1), "[]", "1", '"x"', "null", "true"]
    texts += [
        "",
        "{x",
        "{",
        "[1,]",
        '{"a":1,}',
        "{} {}",
        '{"job_id": }',
        '{"job_id": "a',
        "tru",
        "  nul",
        "1.",
        "-",
        '{"a" 1}',
        "[1 2]",
        '"\\x"',
        '"\\u12"',
        '"\x01"',
        "NaN",
        '{"job_id": NaN, "params": 1}',
        "x" * 80,
        "{\n\n  x",
    ]
    return texts + [b'{"a": "\xff"}', b"\xef\xbb\xbf{}"]


# statements of circuits the device refuses, each for its own reason
_REFUSED_BODIES = (
    "x $3;\nc[0] = measure $0;",
    "cz $1, $2;\nc[0] = measure $1;",
    "qubit[100000000] q;\nc[0] = measure q[0];",
    "bit[100000000] d;\nc[0] = measure $0;",
    "h $0\nx $0;\nc[0] = measure $0;",
    "rx $0;\nc[0] = measure $0;",
    "cx $0;\nc[0] = measure $0;",
    "c[0] = measure $0;\nif (c[0]) { x $0; }",
    "rx(1/0) $0;\nc[0] = measure $0;",
    "rz(10**400) $0;\nc[0] = measure $0;",
    "ry(log(0)) $0;\nc[0] = measure $0;",
    "qubit[-2] q;\nc[0] = measure $0;",
    "bit[2.5] d;\nc[0] = measure $0;",
    "foo $0;\nc[0] = measure $0;",
    "if (true) { x $0; ",
    '"é $0;',
)
_PULSE_BODIES = (
    "cal { play(q12_drive, constant(0.1, 40ns)); }\nc[0] = measure $0;",
    "cal { play(q12_drive, constant(0.9, 40ns)); }\nc[0] = measure $0;",
    "cal { delay[4dt] q99_drive; }\nc[0] = measure $0;",
    "cal { play(q12_drive, constant(0.1, 1s)); }\nc[0] = measure $0;",
)


def run_circuits(client: Client) -> None:
    """Uploads whose circuits are refused"""
    token = client.token("t", ALICE, JOBS[8])
    pulse_token = client.token("t", ALICE, JOBS[8], pulse=True)

    def upload(label: str, body: str, token: str, path: str = "/jobs") -> None:
        qasm = f'OPENQASM 3.0;\ninclude "stdgates.inc";\nbit[1] c;\n{body}\n'
        circuit = {"name": "bad", "qasm": qasm, "num_clbits": 1, "metadata": {}}
        job = _job(JOBS[8], circuits=[circuit])
        client.upload(label, job, token=token, path=path)

    for index, body in enumerate(_REFUSED_BODIES):
        upload(f"circuit {index}", body, token)
    for index, body in enumerate(_PULSE_BODIES):
        body = f'defcalgrammar "openpulse";\n{body}'
        upload(f"pulse circuit {index} not allowed", body, token)
        if index:
            upload(f"pulse circuit {index}", body, pulse_token)
    body = f'defcalgrammar "openpulse";\n{_PULSE_BODIES[0]}'
    upload("pulse circuit on a simulator", body, pulse_token, path="/sim_1q/jobs")


def run_jobs(client: Client) -> None:
    """Uploading, viewing, cancelling and deleting jobs, and their log files"""
    call = client.call
    admin = {"user": ADMIN, "admin": "true"}
    token = client.token("t", ALICE, JOBS[1])
    client.upload("upload without token", _job(JOBS[1]), token=None)
    client.upload("upload bad token", _job(JOBS[1]), token="foo")
    client.upload("upload another job's token", _job(JOBS[2]), token=token)
    client.upload("upload without file", None, token=token)
    client.upload("upload other field", _job(JOBS[1]), token=token, field="file")
    client.upload("upload as string field", _job(JOBS[1]), token=token, filename=None)
    client.upload("upload not uuid4", _job("abc"), token=token)
    client.upload(
        "upload uuid1", _job("aaaaaaaa-aaaa-1aaa-8aaa-000000000001"), token=token
    )
    client.upload("upload no token no file", None, token=None)
    client.upload(
        "upload bad query without auth",
        _job(JOBS[1]),
        token=None,
        path="/jobs?force_normal_queue=maybe",
    )
    client.upload(
        "upload bad query",
        _job(JOBS[1]),
        token=token,
        path="/jobs?force_normal_queue=maybe",
    )
    call("upload as json", "POST", "/jobs", body=_job(JOBS[1]), token=token)
    call(
        "upload urlencoded",
        "POST",
        "/jobs",
        body="upload_file=abc",
        content_type="application/x-www-form-urlencoded",
        token=token,
    )
    call(
        "upload no boundary",
        "POST",
        "/jobs",
        body="x",
        content_type="multipart/form-data",
        token=token,
    )
    call("upload empty", "POST", "/jobs", token=token)
    call(
        "upload broken multipart",
        "POST",
        "/jobs",
        body="garbage",
        content_type="multipart/form-data; boundary=b",
        token=token,
    )
    for index, variant in enumerate(job_file_variants()):
        client.upload(f"job file {index}", variant, token=token)
    client.upload("upload", _job(JOBS[1]), token=token)
    client.upload("upload again", _job(JOBS[1]), token=token)
    client.upload(
        "upload forced",
        _job(JOBS[2], meas_level=1, meas_return="avg"),
        token=client.token("t", ALICE, JOBS[2]),
        path="/jobs?force_normal_queue=true",
    )
    client.upload("upload of bob", _job(JOBS[3]), token=client.token("t", BOB, JOBS[3]))
    client.upload(
        "upload of unknown user",
        _job(JOBS[4]),
        token=jwt.encode(
            {"job": JOBS[4], "sub": "nobody", "exp": int(time.time()) + 60},
            JWT_SECRET,
            algorithm="HS256",
        ),
    )
    expired = jwt.encode(
        {"job": JOBS[4], "sub": ALICE, "exp": int(time.time()) - 1}, JWT_SECRET
    )
    client.upload("upload expired token", _job(JOBS[4]), token=expired)
    for label, claims in (
        ("no sub", {"job": JOBS[4]}),
        ("no job", {"sub": ALICE}),
        ("int sub", {"job": JOBS[4], "sub": 3}),
        ("no exp", {"job": JOBS[4], "sub": ALICE}),
        ("aud", {"job": JOBS[5], "sub": ALICE, "aud": "x"}),
    ):
        forged = jwt.encode(claims, JWT_SECRET, algorithm="HS256")
        client.upload(
            f"upload token {label}", _job(claims.get("job", JOBS[4])), token=forged
        )
    client.upload(
        "upload to sim_1q",
        _job(JOBS[6]),
        token=client.token("t", ALICE, JOBS[6]),
        path="/sim_1q/jobs",
    )

    for label, user, admin_header in (
        ("owner", ALICE, None),
        ("other", BOB, None),
        ("admin", "nobody", "true"),
        ("stranger", "nobody", None),
        ("admin user", ADMIN, None),
    ):
        call(
            f"view by {label}", "GET", f"/jobs/{JOBS[1]}", user=user, admin=admin_header
        )
    call("view unknown", "GET", f"/jobs/{JOBS[9]}", user=ALICE)
    call("view unsigned", "GET", f"/jobs/{JOBS[1]}")
    call("view on other device", "GET", f"/sim_1q/jobs/{JOBS[1]}", user=ALICE)
    for query in (
        "",
        "?status=pending",
        "?status=successful",
        "?status=nope",
        "?skip=1&limit=1",
        "?skip=-1",
        "?limit=0",
        "?limit=1001",
        "?limit=abc&skip=x&status=",
    ):
        call(f"jobs{query}", "GET", f"/jobs{query}", user=ALICE)
    call("jobs of admin", "GET", "/jobs", **admin)
    call("jobs unsigned", "GET", "/jobs?limit=0")

    # a finished job with results and a log file
    stored = client.backend.query("SELECT data FROM job WHERE job_id = ?", (JOBS[1],))
    finished = json.loads(stored[0][0])
    stamp = "2030-01-01T00:00:00.000001Z"
    pair = {"started": stamp, "finished": "2030-01-01T00:00:02.500000Z"}
    finished |= {
        "job_id": JOBS[7],
        "status": "successful",
        "stage": 9,
        "estimated_duration": 1e-05,
        "timestamps": {"execution": pair, "final": {"started": stamp}},
        "download_url": f"http://localhost:8000/logfiles/{JOBS[7]}",
        "result": {
            "memory": [["0x0", "0x1"]],
            "shots": 2,
            "meas_level": 2,
            "meas_return": "single",
            "circuits": [{"name": "x", "num_clbits": 1}],
        },
    }
    client.backend.query(
        "INSERT INTO job (device_name, job_id, user_id, status, updated_at, data, stage,"
        " is_booking_excluded) VALUES ('system_test', ?, ?, 'successful',"
        " '2030-01-01 00:00:00.000000', ?, 'FINAL_W', 0)",
        (JOBS[7], ALICE, json.dumps(finished)),
    )
    call("view finished", "GET", f"/jobs/{JOBS[7]}", user=ALICE)
    finished["job_id"] = JOBS[8]
    finished["result"] = {
        "memory": [[[[0.25, -1e-07]], [[1, 1e16]]]],
        "shots": 2,
        "meas_level": 1,
        "meas_return": "single",
        "circuits": [{"name": "x", "num_clbits": 1}],
    }
    client.backend.query(
        "INSERT INTO job (device_name, job_id, user_id, status, updated_at, data, stage,"
        " is_booking_excluded) VALUES ('system_test', ?, ?, 'successful',"
        " '2030-01-02 00:00:00.000000', ?, 'FINAL_W', 0)",
        (JOBS[8], ALICE, json.dumps(finished)),
    )
    call("view iq memory", "GET", f"/jobs/{JOBS[8]}", user=ALICE)
    call("jobs successful", "GET", "/jobs?status=successful", user=ALICE)

    logs = client.backend.folder / "storage" / "system_test" / "logfile_download_pool"
    logs.mkdir(parents=True, exist_ok=True)
    (logs / f"{JOBS[7]}.hdf5").write_bytes(b"0123456789" * 3)
    log_token = client.token("t", ALICE, JOBS[7])
    url = f"/logfiles/{JOBS[7]}"
    call("logfile", "GET", url, token=log_token)
    call("logfile unsigned", "GET", url)
    call("logfile bad token", "GET", url, token="foo")
    call("logfile other id", "GET", f"/logfiles/{JOBS[8]}", token=log_token)
    call("logfile not uuid", "GET", "/logfiles/abc", token=log_token)
    call(
        "logfile not uuid own token",
        "GET",
        "/logfiles/abc",
        token=client.token("t", ALICE, "abc"),
    )
    call(
        "logfile missing file",
        "GET",
        f"/logfiles/{JOBS[8]}",
        token=client.token("t", ALICE, JOBS[8]),
    )
    call(
        "logfile of no job",
        "GET",
        f"/logfiles/{JOBS[10]}",
        token=client.token("t", ALICE, JOBS[10]),
    )
    call("logfile of another user", "GET", url, token=client.token("t", BOB, JOBS[7]))
    for value in (
        "bytes=0-3",
        "bytes=5-",
        "bytes=-4",
        "bytes=25-100",
        "bytes=30-",
        "bytes=5-2",
        "bytes=a-b",
        "items=0-1",
        "bytes",
        "bytes=",
        "bytes=0-1,4-5",
        "bytes=4-6,0-4",
        "bytes=0-0,100-",
    ):
        call(
            f"logfile range {value}",
            "GET",
            url,
            token=log_token,
            headers={"range": value},
        )
    etag = client.call("e", "GET", url, token=log_token, should_record=False)
    for label, if_range in (
        ("etag", etag.headers["etag"]),
        ("date", etag.headers["last-modified"]),
        ("stale", '"nope"'),
    ):
        call(
            f"logfile if-range {label}",
            "GET",
            url,
            token=log_token,
            headers={"range": "bytes=0-1", "if-range": if_range},
        )
    call("logfile HEAD", "HEAD", url, token=log_token)

    cancel = f"/jobs/{JOBS[1]}/cancel"
    call("cancel no body", "POST", cancel, user=ALICE)
    call("cancel bad body", "POST", cancel, user=ALICE, body='{"reason": 1}')
    call("cancel unsigned", "POST", cancel, body={})
    call("cancel bad token", "POST", cancel, body={}, token="foo")
    call("cancel other job token", "POST", cancel, body={}, token=log_token)
    call("cancel by other", "POST", cancel, user=BOB, body={})
    call("cancel by stranger", "POST", cancel, user="nobody", body={})
    call("cancel unknown", "POST", f"/jobs/{JOBS[9]}/cancel", user=ALICE, body={})
    call("cancel finished", "POST", f"/jobs/{JOBS[7]}/cancel", user=ALICE, body={})
    call("cancel by token", "POST", cancel, body={"reason": "né"}, token=token)
    call("cancel again", "POST", cancel, user=ALICE, body={})
    call(
        "cancel by admin",
        "POST",
        f"/jobs/{JOBS[2]}/cancel",
        user="nobody",
        admin="true",
        body={"reason": None, "x": 1},
    )
    call("view cancelled", "GET", f"/jobs/{JOBS[1]}", user=ALICE)
    call("delete by other", "DELETE", f"/jobs/{JOBS[1]}", user=BOB)
    call("delete unsigned", "DELETE", f"/jobs/{JOBS[1]}")
    call("delete unknown", "DELETE", f"/jobs/{JOBS[9]}", user=ALICE)
    call("delete", "DELETE", f"/jobs/{JOBS[1]}", user=ALICE)
    call("delete again", "DELETE", f"/jobs/{JOBS[1]}", user=ALICE)
    call("delete running", "DELETE", f"/jobs/{JOBS[3]}", user="nobody", admin="true")
    call("jobs after", "GET", "/jobs", user=ALICE)


def run_recalibration(client: Client) -> None:
    """Scheduling and reading the recalibration"""
    call = client.call
    admin = {"user": ADMIN, "admin": "true"}
    info = "/recalibration/info"
    call("info", "GET", info, **admin)
    call("info unsigned", "GET", info)
    call("info not admin", "GET", info, user=ALICE)
    call("init not admin", "POST", "/recalibration/init?interval=x", user=ALICE)
    call("init", "POST", "/recalibration/init", **admin)
    call("info after init", "GET", info, **admin)
    for query in (
        "?interval=4",
        "?interval=0&start_timestamp=2030-01-01T00:00:00",
        "?start_timestamp=2030-01-01T00:00:00.5%2B01:00&interval=2.5",
        "?start_timestamp=soon&interval=often",
        "?interval=",
        "?start_timestamp=",
        "?interval=1e3",
    ):
        call(f"init{query}", "POST", f"/recalibration/init{query}", **admin)
        call(f"info after {query}", "GET", info, **admin)
    for recalibration_id, status, ended, error in (
        ("r1", "failed", "2029-01-01 00:00:00.000000", "RuntimeError('boom')"),
        ("r2", "started", None, None),
    ):
        client.backend.query(
            "INSERT INTO recalibration VALUES (?, 'system_test', ?,"
            " '2029-01-01 00:00:00.000000', 7.0, '2029-01-01 00:00:00.000000', ?, ?)",
            (recalibration_id, status, ended, error),
        )
    call("info with history", "GET", info, **admin)
    call("reschedule", "POST", "/recalibration/init?interval=3", **admin)
    call("info after reschedule", "GET", info, **admin)
    call("cancel", "POST", "/recalibration/cancel", **admin)
    call("cancel again", "POST", "/recalibration/cancel", **admin)
    call("info after cancel", "GET", info, **admin)


def run_switch(client: Client) -> None:
    """Switching off and on, and what an offline device refuses"""
    call = client.call
    admin = {"user": ADMIN, "admin": "true"}
    mss = client.backend.mss
    call("status", "GET", "/switch/status", user="")
    call("off not admin", "POST", "/switch/off", user=ALICE)
    call("off", "POST", "/switch/off", **admin)
    call("status off", "GET", "/switch/status", user="")
    for method, path in (
        ("DELETE", "/me"),
        ("POST", "/bookings"),
        ("POST", "/bookings/x/cancel"),
        ("POST", "/jobs"),
        ("GET", "/jobs"),
        ("GET", "/jobs/x"),
        ("POST", "/jobs/x/cancel"),
        ("DELETE", "/jobs/x"),
        ("POST", "/recalibration/init"),
        ("POST", "/recalibration/cancel"),
        ("POST", "/switch/off"),
        ("GET", "/"),
        ("GET", "/me"),
        ("GET", "/users"),
        ("GET", "/bookings/config"),
        ("GET", "/recalibration/info"),
    ):
        call(f"offline {method} {path}", method, path, **admin)
        call(f"offline unsigned {method} {path}", method, path)
    call("offline bad json", "POST", "/bookings", body="{")
    call("offline other device", "GET", "/sim_1q/jobs", **admin)
    call("offline upload", "POST", "/jobs", body="")
    call("on", "POST", "/switch/on", **admin)
    call("on again", "POST", "/switch/on", **admin)
    mss.mode = "reject"
    call("off rejected", "POST", "/switch/off", **admin)
    call("status after rejected", "GET", "/switch/status", user="")
    call("on rejected", "POST", "/switch/on", **admin)
    mss.mode = "silent"
    call("off silent", "POST", "/switch/off", **admin)
    call("on silent", "POST", "/switch/on", **admin)
    # a job cancelled while MSS does not answer keeps its event, and those after it
    token = client.token("t", ALICE, JOBS[10])
    client.upload("upload to cancel", _job(JOBS[10]), token=token)
    call(
        "cancel while silent", "POST", f"/jobs/{JOBS[10]}/cancel", body={}, token=token
    )
    mss.mode = "accept"
    token = client.token("t", ALICE, JOBS[11])
    client.upload("upload behind kept", _job(JOBS[11]), token=token)
    call("cancel behind kept", "POST", f"/jobs/{JOBS[11]}/cancel", body={}, token=token)
    call("delete own with jobs", "DELETE", "/me", user=BOB)


def stored_rows(backend: Backend) -> Dict[str, List[str]]:
    """What the backend left in its database, without generated values"""
    queries = {
        "user": 'SELECT * FROM "user"',
        "booking": "SELECT device_name, user_id, start_utc, end_utc, total_duration"
        " FROM booking",
        "job": "SELECT device_name, job_id, user_id, status, updated_at, data, stage,"
        " estimated_duration, created_at, claimed_at, executed_at, is_booking_excluded,"
        " results_file, experiment_folder FROM job",
        "recalibration": "SELECT device_name, status, interval, started_at, error,"
        " due_at, ended_at FROM recalibration",
        "switched_off_device": "SELECT * FROM switched_off_device",
        "mss_event": "SELECT device_name, name, data, claimed_at FROM mss_event"
        " ORDER BY sequence",
        "nonces": "SELECT device_name, count(*) FROM mss_nonce GROUP BY device_name",
    }
    rows = {
        name: [normalise(repr(row)) for row in backend.query(query)]
        for name, query in queries.items()
    }
    for name in rows:
        if name != "mss_event":
            rows[name].sort()
    return rows


def run_all(backend: Backend, base: Optional[datetime] = None) -> Dict[str, Any]:
    """Replays every request against the backend

    Args:
        backend: the backend
        base: a midnight in the future that bookings are made after

    Returns:
        the recorded answers, the events MSS got and the rows stored
    """
    if base is None:
        later = datetime.now(timezone.utc) + timedelta(days=30)
        base = later.replace(hour=0, minute=0, second=0, microsecond=0)
    client = Client(backend)
    run_framework(client)
    run_auth(client)
    run_users(client)
    run_bookings(client, base)
    run_devices(client)
    run_jobs(client)
    run_circuits(client)
    run_recalibration(client)
    run_switch(client)
    events = [
        f"{event['device']} {normalise(event['frame'])}" for event in backend.mss.events
    ]
    return {
        "requests": client.records,
        "events": events,
        "paths": sorted(set(backend.mss.paths)),
        "rows": stored_rows(backend),
    }
