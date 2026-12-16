---
title: Installation
description: Install the release binary on macOS, Linux or Windows with one command, or build it from source.
order: 1
---

## macOS and Linux

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/casoon/auditmyvisitors/releases/latest/download/auditmyvisitors-installer.sh | sh
```

The installer picks the build for your platform from the latest release, checks its SHA-256
checksum and puts `auditmyvisitors` into `~/.local/bin` (or `$XDG_BIN_HOME`). If that directory is
not on your `PATH`, it adds it to your shell configuration. To install somewhere else without
touching `PATH`, set `AUDITMYVISITORS_UNMANAGED_INSTALL`:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/casoon/auditmyvisitors/releases/latest/download/auditmyvisitors-installer.sh | AUDITMYVISITORS_UNMANAGED_INSTALL="$HOME/bin" sh
```

To pin a release, replace `latest/download` with `download/vX.Y.Z`. The older
`install.sh` link still works and hands over to this installer; it accepts `INSTALL_DIR` and
`VERSION`.

## Windows

In PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/casoon/auditmyvisitors/releases/latest/download/auditmyvisitors-installer.ps1 | iex"
```

## Platforms

| Platform | Release archive |
| --- | --- |
| macOS, Apple Silicon (`arm64`) | `auditmyvisitors-aarch64-apple-darwin.tar.gz` |
| Linux `x86_64` (static, musl) | `auditmyvisitors-x86_64-unknown-linux-musl.tar.gz` |
| Linux `arm64` (static, musl) | `auditmyvisitors-aarch64-unknown-linux-musl.tar.gz` |
| Windows `x64` | `auditmyvisitors-x86_64-pc-windows-msvc.zip` |
| Windows `arm64` | `auditmyvisitors-aarch64-pc-windows-msvc.zip` |

Each archive contains a folder `auditmyvisitors-TARGET/` with the binary, `README.md`, `LICENSE`
and `CHANGELOG.md`. Intel Macs are not supported by the release builds; on an Intel Mac, build
from source. On an Apple Silicon Mac, `install.sh` refuses to run in a Rosetta shell (it then sees
`x86_64`); open a native terminal and run it again.

## Verify the download

Official binaries come only from the GitHub releases of `casoon/auditmyvisitors`, built there by
the release workflow. Each release lists the SHA-256 of every file in `sha256.sum` and carries
signed build provenance:

```sh
shasum -a 256 -c auditmyvisitors-aarch64-apple-darwin.tar.gz.sha256
gh attestation verify auditmyvisitors-aarch64-apple-darwin.tar.gz --repo casoon/auditmyvisitors
```

## Build from source

You need Rust 1.88 or newer ([rustup.rs](https://rustup.rs)) and OAuth credentials of a Google
Cloud project. The client ID and secret are embedded at compile time; a build without them
works, but cannot log in.

```sh
git clone https://github.com/casoon/auditmyvisitors
cd auditmyvisitors

# Credentials go into .env.local, which is git-ignored.
cat > .env.local <<'ENV'
export GOOGLE_CLIENT_ID=...
export GOOGLE_CLIENT_SECRET=...
ENV

make release
./target/release/auditmyvisitors --help
```

`make release` sources `.env.local` and runs `cargo build --release`; `make build` does the
same for a debug build.

## Check the installation

```sh
auditmyvisitors --version
```

```text
auditmyvisitors 0.3.1
```

Next: the [Quickstart](../quickstart/).
