# Changed by the Andromeda project, 2026: see ANDROMEDA.md.
# Pinned inputs of a release build (sourced by packaging/*.sh). Bump them here only.
# shellcheck shell=sh disable=SC2034
DROIDUIN_VERSION=0.4.3
# The Debian/Arch package release of this version.
PKG_RELEASE=1
# Which build of Andromeda's changes on top of it.
ANDROMEDA_RELEASE=1
RUST_VERSION=1.100.1
# Eclipse Temurin JDK 25 (https://adoptium.net), jlink'd into the bundled runtime.
TEMURIN_RELEASE=jdk-25.0.5.1+2
TEMURIN_URL=https://github.com/adoptium/temurin25-binaries/releases/download/jdk-25.0.5.1%2B2/OpenJDK25U-jdk_x64_linux_hotspot_25.0.5.1_2.tar.gz
TEMURIN_SHA256=760f91b22c3efc9bd1b64ff950598231be82928cc807e30691a0e7a2995a62c0
TEMURIN_SOURCE_URL=https://github.com/adoptium/temurin25-binaries/releases/download/jdk-25.0.5.1%2B2/OpenJDK25U-jdk-sources_25.0.5.1_2.tar.gz
# aapt2, from Google's Maven repository, where it is under the Apache License 2.0 (its .pom).
AAPT2_URL=https://dl.google.com/android/maven2/com/android/tools/build/aapt2/8.13.2-14304508/aapt2-8.13.2-14304508-linux.jar
AAPT2_SHA256=839609d6d776d6dd60a02aa577d97193ce3e650cf1deaabf062321e23bbd6bf6
# Clang/LLVM for ARM translation's component (bridge/): its pinned libc++ needs Clang 21 or
# later, newer than Ubuntu 24.04 has. From apt.llvm.org's llvm-toolchain-noble-<major> (the
# newest <major>.x build there), its signing key pinned by SHA-256.
LLVM_MAJOR=23
LLVM_APT_KEY_URL=https://apt.llvm.org/llvm-snapshot.gpg.key
LLVM_APT_KEY_SHA256=8b2a587ffd672c4687e7581dad4b2f6c1bb2ad6b480cd9771ba2ff48e0b8c75d
