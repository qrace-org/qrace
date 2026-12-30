# qrace-cloud

A server through which people send jobs over the internet, to the chips of one laboratory or several. They sign in to it, and
send their circuits from [`qrace-sdk`](../qrace-sdk), or from any program through [its API](./docs/languages.md).

Each chip has a [`qrace-backend`](../qrace-backend) that runs its jobs. A chip with its backend is a **device** in these pages.
The laboratories open no port: their backends connect to the cloud, and it never connects to them.

- [A chip for others to use](./docs/getting-started.md): a tutorial, on one computer
- [Deployment](./docs/deployment.md): on the internet, as a service
- [Configuration](./docs/configuration.md)
- [Design](./docs/design.md): what it does, and how its parts fit
- [In each language](./docs/languages.md)
- [How to contribute](./CONTRIBUTING.md)

It began as [tergite-frontend](https://github.com/tergite/tergite-frontend), whose history is in this repository, and is
written anew in Rust. It has an API only; its web pages will be a project of their own, `qrace-ui`.

It is a part of [qrace](../README.md), under the [Apache License 2.0](./LICENSE).
