# Builds the BB binary for Termux. Anyone who builds the same commit gets the same SHA-256:
#
#   docker build --output out https://github.com/bitcoinbuddyhq/bitcoin-buddy-core.git#<commit>
#
# <commit> is the full hash. This repository's hashes are SHA-256, which Docker Engine reads from 28.5 on.

# The NDK's Linux tools are x86_64 only.
FROM --platform=linux/amd64 rust:1.99.0-trixie@sha256:d3ba1ad5d5b5a180ca8428b4fab8543a1b3933b32a8a7ad90a7ebbaf5497203a AS build

RUN curl -fsSL --retry 3 -o /tmp/ndk.zip https://dl.google.com/android/repository/android-ndk-r30-linux.zip \
    && echo "753611f410d002cfcd3f3dc2ef49aad532089d3180b436c060a90bf0fcb64df2  /tmp/ndk.zip" | sha256sum -c - \
    && unzip -q /tmp/ndk.zip -d /opt \
    && rm /tmp/ndk.zip

# API level 24 is Android 7, the oldest that Termux runs on.
ENV NDK_BIN=/opt/android-ndk-r30/toolchains/llvm/prebuilt/linux-x86_64/bin
ENV CC_aarch64_linux_android=$NDK_BIN/aarch64-linux-android24-clang \
    AR_aarch64_linux_android=$NDK_BIN/llvm-ar \
    CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$NDK_BIN/aarch64-linux-android24-clang

WORKDIR /bb
COPY rust-toolchain.toml ./
RUN rustup target add aarch64-linux-android

COPY Cargo.toml Cargo.lock ./
COPY src src
COPY domain domain
# rust-embed, which age uses, compiles in the time each file was unpacked unless this is set.
ENV SOURCE_DATE_EPOCH=0
RUN cargo build --release --locked --target aarch64-linux-android --package bitcoin-buddy

FROM scratch
COPY --from=build /bb/target/aarch64-linux-android/release/bitcoin-buddy /
