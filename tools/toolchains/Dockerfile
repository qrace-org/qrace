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

# An image for each language, for linux/amd64 and linux/arm64, on top of one that has what all need: Rust, a C++
# compiler, CMake, Python and mdBook. Build and use them with tools/toolchains/image.sh.
#
# A version is changed here and nowhere else. R, Ruby, Python and the C++ compiler are Ubuntu 24.04's own, and the
# build fails if Ubuntu serves another version than the one named here.

ARG SWIFT_VERSION=6.4.4
ARG GO_VERSION=1.27.5
ARG JDK_VERSION=25.0.5_8
ARG DOTNET_VERSION=8.0.428
ARG DART_VERSION=3.14.5
ARG UV_VERSION=0.14.0
ARG COMMON_PACKAGES="build-essential ca-certificates cmake curl git pkg-config python3 python3-dev python3-venv"

FROM golang:${GO_VERSION}-bookworm AS go-files
FROM eclipse-temurin:${JDK_VERSION}-jdk-noble AS java-files
FROM mcr.microsoft.com/dotnet/sdk:${DOTNET_VERSION}-noble AS csharp-files
FROM dart:${DART_VERSION} AS dart-files
FROM ghcr.io/astral-sh/uv:${UV_VERSION} AS uv-files

FROM ubuntu:24.04 AS base

# What is fetched is checked against the sum that its site publishes for the version, and changes with it.
ARG RUST_VERSION=1.100.1
ARG RUSTUP_VERSION=1.29.4
ARG RUSTUP_SHA256_AMD64=dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13
ARG RUSTUP_SHA256_ARM64=62688ed6e38d7331725d3d7d6029811188350be85d74f07f6edf22929a8a9125
ARG MDBOOK_VERSION=0.5.4
ARG MDBOOK_SHA256_AMD64=5222beabd3e37dc5be0d18ff99b79058469354db5c220153a1b92db5ba12be89
ARG MDBOOK_SHA256_ARM64=753e5c5c363ee8a56972344dcf91466f005a51db84a7aeffe427ae3ef83d6d44
ARG PYTHON_VERSION=3.12
ARG CXX_VERSION=13
ARG COMMON_PACKAGES
# Set by Docker to amd64 or arm64.
ARG TARGETARCH

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update \
    && apt-get install --yes --no-install-recommends ${COMMON_PACKAGES} \
    && rm -rf /var/lib/apt/lists/*
RUN python3 --version | grep -F "Python ${PYTHON_VERSION}." && g++ -dumpversion | grep -Fx "${CXX_VERSION}"
COPY --from=uv-files /uv /uvx /usr/local/bin/

RUN case "${TARGETARCH}" in \
        amd64) arch=x86_64 sha256="${MDBOOK_SHA256_AMD64}" ;; \
        arm64) arch=aarch64 sha256="${MDBOOK_SHA256_ARM64}" ;; \
        *) exit 1 ;; \
    esac \
    && curl --proto '=https' --tlsv1.2 --fail --silent --show-error --location --output /tmp/mdbook.tar.gz \
        "https://github.com/rust-lang/mdBook/releases/download/v${MDBOOK_VERSION}/mdbook-v${MDBOOK_VERSION}-${arch}-unknown-linux-musl.tar.gz" \
    && echo "${sha256}  /tmp/mdbook.tar.gz" | sha256sum --check --strict - \
    && tar --extract --gzip --file /tmp/mdbook.tar.gz --directory /usr/local/bin --no-same-owner \
    && rm /tmp/mdbook.tar.gz

# Any user may write to Cargo's home: image.sh runs commands as the user of the host. The
# registry is made here so that the volume image.sh mounts on it starts as writable as it is.
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:${PATH}
RUN case "${TARGETARCH}" in \
        amd64) arch=x86_64 sha256="${RUSTUP_SHA256_AMD64}" ;; \
        arm64) arch=aarch64 sha256="${RUSTUP_SHA256_ARM64}" ;; \
        *) exit 1 ;; \
    esac \
    && curl --proto '=https' --tlsv1.2 --fail --silent --show-error --output /tmp/rustup-init \
        "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/${arch}-unknown-linux-gnu/rustup-init" \
    && echo "${sha256}  /tmp/rustup-init" | sha256sum --check --strict - \
    && chmod +x /tmp/rustup-init \
    && /tmp/rustup-init -y --profile minimal --default-toolchain "${RUST_VERSION}" \
        --component rustfmt --component clippy \
    && rm /tmp/rustup-init \
    && mkdir --parents /usr/local/cargo/registry \
    && chmod --recursive a+rwX /usr/local/cargo /usr/local/rustup

# A home any user may write to. image.sh gives the user of the host a name to go with it.
RUN mkdir --mode 1777 /home/toolchains
ENV HOME=/home/toolchains PYO3_PYTHON=/usr/bin/python3

# Python and C++ need nothing besides, so they have no stage.

FROM base AS go
COPY --from=go-files /usr/local/go /usr/local/go
ENV PATH=/usr/local/go/bin:${PATH}
RUN go version

FROM base AS java
COPY --from=java-files /opt/java/openjdk /opt/java/openjdk
ENV JAVA_HOME=/opt/java/openjdk PATH=/opt/java/openjdk/bin:${PATH}
RUN apt-get update && apt-get install --yes --no-install-recommends unzip && rm -rf /var/lib/apt/lists/*
RUN javac --version

FROM base AS csharp
COPY --from=csharp-files /usr/share/dotnet /usr/share/dotnet
ENV DOTNET_ROOT=/usr/share/dotnet \
    DOTNET_NOLOGO=true \
    DOTNET_CLI_TELEMETRY_OPTOUT=true \
    DOTNET_SKIP_WORKLOAD_INTEGRITY_CHECK=true \
    PATH=/usr/share/dotnet:${PATH}
RUN apt-get update && apt-get install --yes --no-install-recommends libicu74 && rm -rf /var/lib/apt/lists/*
RUN dotnet --version && rm -rf /home/toolchains/.[!.]* /tmp/*

FROM base AS dart
COPY --from=dart-files /usr/lib/dart /usr/lib/dart
ENV PATH=/usr/lib/dart/bin:${PATH}
RUN dart --version

FROM base AS javascript
ARG NODE_VERSION=26.15.1
ARG NODE_SHA256_AMD64=382e7f8a496c242fcfa2063d23d7904cb5b0629a6cb059e26548f047511e41ae
ARG NODE_SHA256_ARM64=47740c479c839dec174bfffccda8207540211c4d33031759fa168472f2fa6420
ARG TYPESCRIPT_VERSION=7.1.2
ARG NODE_TYPES_VERSION=26.6.12
RUN apt-get update && apt-get install --yes --no-install-recommends xz-utils && rm -rf /var/lib/apt/lists/*
RUN case "${TARGETARCH}" in \
        amd64) arch=x64 sha256="${NODE_SHA256_AMD64}" ;; \
        arm64) arch=arm64 sha256="${NODE_SHA256_ARM64}" ;; \
        *) exit 1 ;; \
    esac \
    && curl --proto '=https' --tlsv1.2 --fail --silent --show-error --output /tmp/node.tar.xz \
        "https://nodejs.org/dist/v${NODE_VERSION}/node-v${NODE_VERSION}-linux-${arch}.tar.xz" \
    && echo "${sha256}  /tmp/node.tar.xz" | sha256sum --check --strict - \
    && tar --extract --xz --file /tmp/node.tar.xz --directory /usr/local --strip-components 1 --no-same-owner \
    && npm install --global "typescript@${TYPESCRIPT_VERSION}" "@types/node@${NODE_TYPES_VERSION}" \
    && rm -rf /tmp/* /home/toolchains/.[!.]*
ENV NODE_PATH=/usr/local/lib/node_modules
RUN tsc --version

FROM base AS r
ARG R_VERSION=4.3.3
RUN apt-get update \
    && apt-get install --yes --no-install-recommends r-base-core r-base-dev \
    && rm -rf /var/lib/apt/lists/*
RUN R --version | grep -F "R version ${R_VERSION} "

FROM base AS ruby
ARG RUBY_VERSION=3.2
RUN apt-get update && apt-get install --yes --no-install-recommends ruby-full && rm -rf /var/lib/apt/lists/*
RUN ruby --version | grep -F "ruby ${RUBY_VERSION}."

# Swift is spread over /usr, so its own image is what this one is built on, and the base is copied into it.
FROM swift:${SWIFT_VERSION}-noble AS swift
ARG COMMON_PACKAGES
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update \
    && apt-get install --yes --no-install-recommends ${COMMON_PACKAGES} \
    && rm -rf /var/lib/apt/lists/*
COPY --from=base /usr/local /usr/local
RUN mkdir --mode 1777 /home/toolchains
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    HOME=/home/toolchains \
    PYO3_PYTHON=/usr/bin/python3 \
    PATH=/usr/local/cargo/bin:${PATH}
RUN swift --version && cargo --version
