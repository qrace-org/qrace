# Design

`qrace-cloud` shares the devices of several `qrace-backend`s over the internet. People sign in to it, and send it circuits
from their programs. It gives each circuit to the backend of the device it is for, and keeps the results.

**It is being built.** What is not there yet is marked *to come*.

## Who opens a connection to whom

Everyone connects to the cloud, and the cloud to no one. A laboratory's backend connects out to it (*to come*), so the
laboratory opens no port and its network stays closed. Circuits and results pass through the cloud.

| Who | Shows who they are with |
| --- | --- |
| A person in a browser | a login with their organization, over OAuth2 or OpenID. The cloud keeps no password |
| A person's program | a token, which they made in their browser, for one project |
| A backend | a signature with its own key (*to come*) |

## People, projects and tokens

- A **user** is someone who has signed in. An **administrator** may do everything, and makes others administrators.
- A **project** has members, one of whom is its owner, and seconds on the devices, which its jobs use up. Its owner decides on
  its members, and an administrator on its time. Each user has a project of their own as well.
- A **token** of a user is for one project, and does nothing but run its jobs. One that is for no project does what its user
  may do, for scripts; but neither makes other tokens.

## Safe on the open internet

- **Encrypted, or on one machine only.** A cloud whose address is without `https` refuses to listen to other machines. A
  proxy in front has the certificate.
- **Limits.** Each address may ask so many times a minute, with bodies of a limited size, and each request has a limited
  time.
- **Whom a request is from** is believed of the proxies in `server.trusted_proxies` only.
- **The log** has each request's address, method and path, but not what follows the `?`, which may be a secret. An address is
  personal data: keep the log no longer than you need it.
- **A stolen database opens nothing.** Of tokens and sessions it has only hashes.
- **Other sites cannot act for a user.** A change that a browser asks for has to come from the cloud's own address, and a login
  has to end in the browser where it began.
- **What one may not see is not there.** The answer is that of something that does not exist. A test asks every route as a
  stranger.
- **Who changed what** is in the table `audit`.
- **Its own faults are not told** to the one who asks. They are in the log.

## The API

It is below `/api/v1`, and describes itself in OpenAPI at `/api/v1/openapi.json`. The description is also in the repository,
in `openapi/openapi.json`, where a test keeps it right.

`server.pages` may name a folder of web pages, which are served beside the API and use nothing else. The official ones are
to come in the repository `qrace-ui`.

## Its parts

| Folder | Crate | What it does |
| --- | --- | --- |
| `crates/cloud` | `qrace-cloud` | The library and the program: configuration, limits, the API |
| `crates/services/accounts` | `qrace-cloud-accounts` | Users, logins, projects and tokens |
| `crates/libs/db` | `qrace-cloud-db` | The database and its tables, in SQLite or PostgreSQL |
| `crates/libs/test-db` | `qrace-cloud-test-db` | A database for each test |
| `crates/libs/test-login` | `qrace-cloud-test-login` | A provider that signs in whom a test says |
