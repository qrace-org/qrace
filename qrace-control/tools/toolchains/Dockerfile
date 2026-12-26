# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

# The compiler and package tool of every language a wrapper is written in, each at one version,
# for linux/amd64 and linux/arm64. Build and use it with tools/toolchains/image.sh.
#
# A version is changed here and nowhere else. Swift's image is the base, since Swift installs
# into /usr; R, Ruby, Python and the C++ compiler are Ubuntu 24.04's own, and the build fails
# if Ubuntu serves another version than the one named here.

ARG SWIFT_VERSION=6.4.4
ARG GO_VERSION=1.27.5
ARG JDK_VERSION=25.0.5_8
ARG DOTNET_VERSION=8.0.428
ARG DART_VERSION=3.14.5
ARG UV_VERSION=0.14.0

FROM golang:${GO_VERSION}-bookworm AS go
FROM eclipse-temurin:${JDK_VERSION}-jdk-noble AS jdk
FROM mcr.microsoft.com/dotnet/sdk:${DOTNET_VERSION}-noble AS dotnet
FROM dart:${DART_VERSION} AS dart
FROM ghcr.io/astral-sh/uv:${UV_VERSION} AS uv

FROM swift:${SWIFT_VERSION}-noble

ARG RUST_VERSION=1.100.1
ARG NODE_VERSION=26.15.1
ARG TYPESCRIPT_VERSION=7.1.2
ARG NODE_TYPES_VERSION=26.6.12
ARG PYTHON_VERSION=3.12
ARG R_VERSION=4.3.3
ARG RUBY_VERSION=3.2
ARG CXX_VERSION=13
# Set by Docker to amd64 or arm64.
ARG TARGETARCH

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update \
    && apt-get install --yes --no-install-recommends \
        build-essential ca-certificates curl git libicu74 pkg-config unzip xz-utils \
        python3 python3-dev python3-venv \
        r-base-core r-base-dev \
        ruby-full \
    && rm -rf /var/lib/apt/lists/*
RUN python3 --version | grep -F "Python ${PYTHON_VERSION}." \
    && R --version | grep -F "R version ${R_VERSION} " \
    && ruby --version | grep -F "ruby ${RUBY_VERSION}." \
    && g++ -dumpversion | grep -Fx "${CXX_VERSION}"

COPY --from=go /usr/local/go /usr/local/go
COPY --from=jdk /opt/java/openjdk /opt/java/openjdk
COPY --from=dotnet /usr/share/dotnet /usr/share/dotnet
COPY --from=dart /usr/lib/dart /usr/lib/dart
COPY --from=uv /uv /uvx /usr/local/bin/

RUN case "${TARGETARCH}" in amd64) node_arch=x64 ;; arm64) node_arch=arm64 ;; *) exit 1 ;; esac \
    && curl --fail --silent --show-error --location \
        "https://nodejs.org/dist/v${NODE_VERSION}/node-v${NODE_VERSION}-linux-${node_arch}.tar.xz" \
        | tar --extract --xz --directory /usr/local --strip-components 1 --no-same-owner \
    && npm install --global "typescript@${TYPESCRIPT_VERSION}" "@types/node@${NODE_TYPES_VERSION}" \
    && npm cache clean --force

# Any user may write to Cargo's home: image.sh runs commands as the user of the host. The
# registry is made here so that the volume image.sh mounts on it starts as writable as it is.
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo
RUN curl --proto '=https' --tlsv1.2 --fail --silent --show-error https://sh.rustup.rs \
        | sh -s -- -y --profile minimal --default-toolchain "${RUST_VERSION}" \
            --component rustfmt --component clippy \
    && mkdir --parents /usr/local/cargo/registry \
    && chmod --recursive a+rwX /usr/local/cargo /usr/local/rustup

# A home any user may write to, and a list of users any user may add themselves to: see
# entry.sh.
RUN mkdir --mode 1777 /home/toolchains && chmod a+w /etc/passwd

ENV HOME=/home/toolchains \
    JAVA_HOME=/opt/java/openjdk \
    DOTNET_ROOT=/usr/share/dotnet \
    DOTNET_CLI_TELEMETRY_OPTOUT=1 \
    DOTNET_NOLOGO=1 \
    DOTNET_NOLOGO=true \
    DOTNET_CLI_TELEMETRY_OPTOUT=true \
    DOTNET_SKIP_WORKLOAD_INTEGRITY_CHECK=true \
    NODE_PATH=/usr/local/lib/node_modules \
    PYO3_PYTHON=/usr/bin/python3 \
    PATH=/usr/local/cargo/bin:/usr/local/go/bin:/opt/java/openjdk/bin:/usr/share/dotnet:/usr/lib/dart/bin:${PATH}

COPY versions.sh /usr/local/bin/toolchain-versions
COPY entry.sh /usr/local/bin/toolchain-entry
RUN toolchain-versions && rm -rf /home/toolchains/* /home/toolchains/.[!.]* /tmp/*
ENTRYPOINT ["toolchain-entry"]
