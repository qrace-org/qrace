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
# What installs Rust, and Node's archive, are fetched and checked against these: each sum is
# the one its site publishes for the version, and changes with it.
ARG RUSTUP_VERSION=1.29.4
ARG RUSTUP_SHA256_AMD64=dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13
ARG RUSTUP_SHA256_ARM64=62688ed6e38d7331725d3d7d6029811188350be85d74f07f6edf22929a8a9125
ARG NODE_VERSION=26.15.1
ARG NODE_SHA256_AMD64=382e7f8a496c242fcfa2063d23d7904cb5b0629a6cb059e26548f047511e41ae
ARG NODE_SHA256_ARM64=47740c479c839dec174bfffccda8207540211c4d33031759fa168472f2fa6420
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

RUN case "${TARGETARCH}" in \
        amd64) node_arch=x64 node_sha256="${NODE_SHA256_AMD64}" ;; \
        arm64) node_arch=arm64 node_sha256="${NODE_SHA256_ARM64}" ;; \
        *) exit 1 ;; \
    esac \
    && curl --fail --silent --show-error --location --output /tmp/node.tar.xz \
        "https://nodejs.org/dist/v${NODE_VERSION}/node-v${NODE_VERSION}-linux-${node_arch}.tar.xz" \
    && echo "${node_sha256}  /tmp/node.tar.xz" | sha256sum --check --strict - \
    && tar --extract --xz --file /tmp/node.tar.xz --directory /usr/local --strip-components 1 \
        --no-same-owner \
    && rm /tmp/node.tar.xz \
    && npm install --global "typescript@${TYPESCRIPT_VERSION}" "@types/node@${NODE_TYPES_VERSION}" \
    && npm cache clean --force

# Any user may write to Cargo's home: image.sh runs commands as the user of the host. The
# registry is made here so that the volume image.sh mounts on it starts as writable as it is.
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo
RUN case "${TARGETARCH}" in \
        amd64) rust_arch=x86_64 rustup_sha256="${RUSTUP_SHA256_AMD64}" ;; \
        arm64) rust_arch=aarch64 rustup_sha256="${RUSTUP_SHA256_ARM64}" ;; \
        *) exit 1 ;; \
    esac \
    && curl --proto '=https' --tlsv1.2 --fail --silent --show-error --output /tmp/rustup-init \
        "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/${rust_arch}-unknown-linux-gnu/rustup-init" \
    && echo "${rustup_sha256}  /tmp/rustup-init" | sha256sum --check --strict - \
    && chmod +x /tmp/rustup-init \
    && /tmp/rustup-init -y --profile minimal --default-toolchain "${RUST_VERSION}" \
        --component rustfmt --component clippy \
    && rm /tmp/rustup-init \
    && mkdir --parents /usr/local/cargo/registry \
    && chmod --recursive a+rwX /usr/local/cargo /usr/local/rustup

# A home any user may write to. image.sh gives the user of the host a name to go with it.
RUN mkdir --mode 1777 /home/toolchains

ENV HOME=/home/toolchains \
    JAVA_HOME=/opt/java/openjdk \
    DOTNET_ROOT=/usr/share/dotnet \
    DOTNET_NOLOGO=true \
    DOTNET_CLI_TELEMETRY_OPTOUT=true \
    DOTNET_SKIP_WORKLOAD_INTEGRITY_CHECK=true \
    NODE_PATH=/usr/local/lib/node_modules \
    PYO3_PYTHON=/usr/bin/python3 \
    PATH=/usr/local/cargo/bin:/usr/local/go/bin:/opt/java/openjdk/bin:/usr/share/dotnet:/usr/lib/dart/bin:${PATH}

COPY versions.sh /usr/local/bin/toolchain-versions
RUN toolchain-versions && rm -rf /home/toolchains/* /home/toolchains/.[!.]* /tmp/*
