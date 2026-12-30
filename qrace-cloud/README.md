# qrace-cloud

A server that shares the devices of several [`qrace-backend`](../qrace-backend)s over the internet, among people who sign in
to it.

The laboratories open no port: their backends connect to the cloud, and it never connects to them. People use the devices from
[`qrace-sdk`](../qrace-sdk), or from any program through [its API](./docs/languages.md).

- [A device for others to use](./docs/getting-started.md): a tutorial, on one computer
- [Deployment](./docs/deployment.md): on the internet, as a service
- [Configuration](./docs/configuration.md)
- [Design](./docs/design.md): what it does, and how its parts fit
- [In each language](./docs/languages.md)
- [How to contribute](./CONTRIBUTING.md)

It began as [tergite-frontend](https://github.com/tergite/tergite-frontend), whose history is in this repository, and is
written anew in Rust. It has an API only; its web pages will be a project of their own, `qrace-ui`.

It is a part of [qrace](../README.md), under the [Apache License 2.0](./LICENSE).
