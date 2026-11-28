#!/usr/bin/env bash
set -Eeuo pipefail

APP_NAME="Backhaul GUI"
PROJECT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
CARGO_HOME="${CARGO_HOME:-${HOME}/.cargo}"
export CARGO_HOME
export PATH="${CARGO_HOME}/bin:${PATH}"

is_color_enabled() {
    [[ -t 1 && -z "${NO_COLOR:-}" ]]
}

paint() {
    local code="$1"
    shift
    if is_color_enabled; then
        printf '\\033[%sm%s\\033[0m\\n' "$code" "$*"
    else
        printf '%s\\n' "$*"
    fi
}

info()    { paint '36' "[*] $*"; }
success() { paint '32' "[+] $*"; }
warning() { paint '33' "[!] $*"; }
error()   { paint '31' "[-] $*" >&2; }

fail() {
    error "$*"
    exit 1
}

load_cargo_environment() {
    export PATH="${CARGO_HOME}/bin:${PATH}"
    if [[ -f "${CARGO_HOME}/env" ]]; then
        # shellcheck disable=SC1091
        source "${CARGO_HOME}/env"
    fi
    export PATH="${CARGO_HOME}/bin:${PATH}"
}

install_rust_toolchain() {
    info "Rust/Cargo was not found. Installing the official stable Rust toolchain for this user..."

    if command -v rustup >/dev/null 2>&1; then
        rustup toolchain install stable --profile minimal
        rustup default stable
    elif command -v curl >/dev/null 2>&1; then
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \\
            | sh -s -- -y --profile minimal --default-toolchain stable
    elif command -v wget >/dev/null 2>&1; then
        wget -qO- https://sh.rustup.rs \\
            | sh -s -- -y --profile minimal --default-toolchain stable
    else
        fail "Neither curl nor wget is installed. Install curl/wget, then run this script again."
    fi

    load_cargo_environment

    command -v cargo >/dev/null 2>&1 || fail "Rust installation completed, but Cargo is still unavailable. Open a new terminal and retry."
    command -v rustc >/dev/null 2>&1 || fail "Rust installation completed, but rustc is still unavailable. Open a new terminal and retry."
}

main() {
    local os machine arch

    os="$(uname -s 2>/dev/null || printf 'unknown')"
    case "$os" in
        Linux)
            ;;
        MINGW*|MSYS*|CYGWIN*|Windows_NT)
            fail "Windows support is in development. This quick-build script currently targets Linux only."
            ;;
        *)
            fail "Unsupported operating system: ${os}. Backhaul GUI is currently developed for Linux only."
            ;;
    esac

    machine="$(uname -m 2>/dev/null || printf 'unknown')"
    case "$machine" in
        x86_64|amd64) arch="x86_64" ;;
        aarch64|arm64) arch="aarch64" ;;
        armv7l) arch="armv7l" ;;
        i386|i486|i586|i686) arch="x86" ;;
        *) arch="$machine" ;;
    esac

    info "${APP_NAME} quick build"
    info "Operating system: Linux"
    info "Architecture: ${arch}"

    if [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
        warning "You are building as root. Prefer running this script as your normal user; sudo is not required."
    fi

    load_cargo_environment
    if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
        install_rust_toolchain
    fi

    info "Rust: $(rustc --version)"
    info "Cargo: $(cargo --version)"

    cd "$PROJECT_DIR"

    if command -v rustfmt >/dev/null 2>&1; then
        info "Checking Rust formatting..."
        cargo fmt --all -- --check
    elif command -v rustup >/dev/null 2>&1; then
        info "Installing the rustfmt component..."
        rustup component add rustfmt
        cargo fmt --all -- --check
    else
        warning "rustfmt is unavailable; skipping the formatting check."
    fi

    info "Running tests..."
    cargo test --all-targets

    info "Building optimized release binary..."
    cargo build --release

    local binary="${PROJECT_DIR}/target/release/backhaul-gui"
    [[ -x "$binary" ]] || fail "Build command completed, but the expected binary was not found at ${binary}."

    success "Build completed successfully."
    printf '\\nBinary: %s\\n' "$binary"
}

main "$@"
