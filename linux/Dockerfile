# Builds and tests Gennium for Linux on any system: linux/build.sh --docker
# The oldest distribution that is supported, so that what is built here runs on newer ones too.
FROM ubuntu:24.04
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        build-essential ca-certificates curl pkg-config \
        libgtk-4-dev libwebkitgtk-6.0-dev libsoup-3.0-dev libgnutls28-dev libsqlite3-dev glib-networking gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-libav gstreamer1.0-gl \
        iproute2 \
        adwaita-icon-theme fonts-inter fonts-noto-core fonts-noto-cjk dbus-x11 xvfb xauth x11-utils xdotool openbox imagemagick \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:$PATH
RUN curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --component clippy && chmod -R a+rwX /opt/cargo /opt/rustup
# WebKit locks every page in, which does not work for root; so Gennium is tried as somebody else.
RUN useradd -m uji
WORKDIR /src
