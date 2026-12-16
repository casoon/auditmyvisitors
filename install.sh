#!/bin/sh
# Kept so older links keep working. Runs the installer that each release ships
# (built by dist), which verifies the SHA-256 checksum before installing.
# VERSION pins a release, e.g. 0.4.0 or v0.4.0 (default: latest).
# INSTALL_DIR installs into another directory than ~/.local/bin, without touching PATH.
set -eu

if [ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = x86_64 ]; then
  echo "Intel Macs are not supported by the release builds."
  echo ""
  echo "If this is an Apple Silicon Mac, you are in a Rosetta shell —"
  echo "open a native terminal and run the installer again."
  echo ""
  echo "Otherwise, build from source: https://github.com/casoon/auditmyvisitors#build-from-source"
  exit 1
fi

version="${VERSION:-latest}"
if [ "$version" = "latest" ]; then
  url="https://github.com/casoon/auditmyvisitors/releases/latest/download/auditmyvisitors-installer.sh"
else
  url="https://github.com/casoon/auditmyvisitors/releases/download/v${version#v}/auditmyvisitors-installer.sh"
fi
if [ -n "${INSTALL_DIR:-}" ]; then
  AUDITMYVISITORS_UNMANAGED_INSTALL="$INSTALL_DIR"
  export AUDITMYVISITORS_UNMANAGED_INSTALL
fi
curl --proto '=https' --tlsv1.2 -LsSf "$url" | sh
