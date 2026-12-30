# qrace-cloud

A server that shares the devices of several [`qrace-backend`](../qrace-backend)s over the internet, among people who sign in
to it.

**It is being built, and is of no use yet.** [The roadmap](../ROADMAP.md) says what comes next.

- [Design](./docs/design.md): what it is to do, and how its parts fit
- [Configuration](./docs/configuration.md)
- [How to contribute](./CONTRIBUTING.md)

It began as [tergite-frontend](https://github.com/tergite/tergite-frontend), whose history is in this repository, and is
written anew in Rust. It has an API only; its web pages are to come in a repository of their own, `qrace-ui`.

It is a part of [qrace](../README.md), under the [Apache License 2.0](./LICENSE).
