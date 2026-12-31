#!/bin/sh
# Builds Karaoke's Rust FFT into app/src/main/jniLibs. Needs cargo-ndk and the Android NDK.
# Without it the app still works, using the Kotlin FFT.
set -e
cd "$(dirname "$0")"
# 16KB page alignment, for Android 15+ devices with 16KB kernels
RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384" cargo ndk -P 26 \
    -t arm64-v8a -t armeabi-v7a -t x86_64 \
    -o ../../app/src/main/jniLibs build --release --locked
