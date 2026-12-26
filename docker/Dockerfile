# Entorno de compilación: Linux (WebKitGTK) y Windows x64 (MSVC mediante cargo-xwin).
FROM node:24-trixie-slim AS node

FROM debian:trixie
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential curl ca-certificates file git pkg-config \
    libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev \
    webkit2gtk-driver xvfb xauth xdotool imagemagick dbus-x11 fonts-noto-core fonts-noto-cjk fonts-noto-color-emoji \
    nsis lld llvm clang patchelf rpm xdg-utils \
 && rm -rf /var/lib/apt/lists/*
COPY --from=node /usr/local/ /usr/local/
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin
RUN curl -fsSL https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init -o /tmp/rustup-init \
 && echo "$(curl -fsSL https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init.sha256 | cut -d' ' -f1)  /tmp/rustup-init" | sha256sum -c \
 && chmod +x /tmp/rustup-init \
 && /tmp/rustup-init -y --profile minimal --default-toolchain 1.101.0 -c clippy,rustfmt -t x86_64-pc-windows-msvc \
 && rm /tmp/rustup-init
RUN cargo install --locked cargo-xwin cargo-deny cargo-audit && rm -rf /opt/cargo/registry
ENV XWIN_CACHE_DIR=/cache/xwin CARGO_TARGET_DIR=/cache/target
WORKDIR /src
