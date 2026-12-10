#!/bin/sh
# zhul universal installer for Linux and macOS
# Usage: curl -fsSL https://raw.githubusercontent.com/zhul-lang/zhul/main/install.sh | sh
set -eu

REPO="zhul-lang/zhul"
INSTALL_DIR="${ZL_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"

case "$OS" in
  linux)  OS_TAG="linux" ;;
  darwin) OS_TAG="darwin" ;;
  *)
    echo "Unsupported OS: $OS" >&2
    exit 1
    ;;
esac

case "$ARCH" in
  x86_64|amd64)  ARCH_TAG="x86_64" ;;
  arm64|aarch64) ARCH_TAG="arm64" ;;
  *)
    echo "Unsupported architecture: $ARCH" >&2
    exit 1
    ;;
esac

PLATFORM="${OS_TAG}-${ARCH_TAG}"

if [ -n "${ZL_VERSION:-}" ]; then
  TAG="v${ZL_VERSION#v}"
else
  TAG="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" \
    | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' \
    | head -n 1)"
fi

if [ -z "$TAG" ]; then
  echo "Failed to resolve latest zhul release tag." >&2
  exit 1
fi

VER="${TAG#v}"
ARCHIVE="zl-${VER}-${PLATFORM}.tar.gz"
BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"

TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT

echo "Downloading ${ARCHIVE} (${TAG})..."
curl -fsSL "${BASE_URL}/${ARCHIVE}" -o "${TMPDIR}/${ARCHIVE}"

if curl -fsSL "${BASE_URL}/SHA256SUMS" -o "${TMPDIR}/SHA256SUMS" 2>/dev/null; then
  EXPECTED="$(grep " ${ARCHIVE}$" "${TMPDIR}/SHA256SUMS" | awk '{print $1}' | head -n 1)"
  if [ -n "$EXPECTED" ]; then
    if command -v sha256sum >/dev/null 2>&1; then
      ACTUAL="$(sha256sum "${TMPDIR}/${ARCHIVE}" | awk '{print $1}')"
    elif command -v shasum >/dev/null 2>&1; then
      ACTUAL="$(shasum -a 256 "${TMPDIR}/${ARCHIVE}" | awk '{print $1}')"
    else
      ACTUAL=""
    fi
    if [ -n "$ACTUAL" ] && [ "$ACTUAL" != "$EXPECTED" ]; then
      echo "SHA256 mismatch for ${ARCHIVE}: expected ${EXPECTED}, got ${ACTUAL}" >&2
      exit 1
    fi
    echo "Verified SHA256 checksum."
  fi
fi

tar -xzf "${TMPDIR}/${ARCHIVE}" -C "${TMPDIR}"
mkdir -p "${INSTALL_DIR}"
install -m 0755 "${TMPDIR}/zl-${VER}-${PLATFORM}/bin/zl" "${INSTALL_DIR}/zl"

echo "Installed zl ${VER} to ${INSTALL_DIR}/zl"
case ":${PATH}:" in
  *":${INSTALL_DIR}:"*) ;;
  *)
    echo "Add ${INSTALL_DIR} to your PATH:"
    echo "  export PATH=\"${INSTALL_DIR}:\$PATH\""
    ;;
esac
