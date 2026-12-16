#!/bin/bash
set -euo pipefail

# Riptide install script
# Usage: curl -fsSL https://github.com/fezzik-the-giant/riptide/releases/download/latest/install.sh | bash

REPO="fezzik-the-giant/riptide"
INSTALL_DIR="${INSTALL_DIR:-/usr/local/bin}"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1" >&2
}

# Detect OS and architecture
detect_platform() {
    local os_type=$(uname -s)
    local arch=$(uname -m)

    case "$os_type" in
        Linux)
            OS="linux"
            ;;
        Darwin)
            OS="darwin"
            ;;
        *)
            log_error "Unsupported OS: $os_type"
            exit 1
            ;;
    esac

    case "$arch" in
        x86_64)
            ARCH="x86_64"
            ;;
        aarch64|arm64)
            ARCH="aarch64"
            ;;
        *)
            log_error "Unsupported architecture: $arch"
            exit 1
            ;;
    esac

    log_info "Detected: $OS/$ARCH"
}

# Get latest release version
get_latest_version() {
    local api_url="https://api.github.com/repos/$REPO/releases/latest"

    if command -v curl &> /dev/null; then
        VERSION=$(curl -s "$api_url" | grep '"tag_name"' | head -1 | cut -d'"' -f4)
    elif command -v wget &> /dev/null; then
        VERSION=$(wget -q -O- "$api_url" | grep '"tag_name"' | head -1 | cut -d'"' -f4)
    else
        log_error "curl or wget required to download latest version"
        exit 1
    fi

    if [ -z "$VERSION" ]; then
        log_error "Failed to get latest version"
        exit 1
    fi

    log_info "Latest version: $VERSION"
}

# Determine the correct binary name
get_binary_name() {
    if [ "$OS" = "linux" ]; then
        BINARY_NAME="riptide-${VERSION}-x86_64-linux-gnu"
    elif [ "$OS" = "darwin" ]; then
        # Homebrew no longer bottles mpv or chafa for Intel Macs, so no
        # release ships an Intel binary (#99).
        if [ "$ARCH" = "x86_64" ]; then
            log_error "There is no prebuilt binary for Intel Macs."
            log_error "Build from source instead: https://github.com/$REPO#build-from-source"
            exit 1
        fi
        BINARY_NAME="riptide-${VERSION}-aarch64-apple-darwin"
    fi

    log_info "Binary: $BINARY_NAME"
}

# Download and extract binary
download_and_extract() {
    local download_url="https://github.com/$REPO/releases/download/$VERSION/$BINARY_NAME.tar.gz"
    local checksum_url="https://github.com/$REPO/releases/download/$VERSION/$BINARY_NAME.tar.gz.sha256"

    log_info "Downloading from: $download_url"

    local temp_dir="/tmp/riptide-install"
    rm -rf "$temp_dir"
    mkdir -p "$temp_dir"
    trap "rm -rf $temp_dir" EXIT

    # Download binary
    if command -v curl &> /dev/null; then
        if ! curl -fsSL "$download_url" -o "$temp_dir/riptide.tar.gz"; then
            log_error "Failed to download binary"
            exit 1
        fi
        # Try to download checksum, but don't fail if it's not available
        curl -fsSL "$checksum_url" -o "$temp_dir/riptide.tar.gz.sha256" 2>/dev/null || true
    elif command -v wget &> /dev/null; then
        if ! wget -q "$download_url" -O "$temp_dir/riptide.tar.gz"; then
            log_error "Failed to download binary"
            exit 1
        fi
        # Try to download checksum, but don't fail if it's not available
        wget -q "$checksum_url" -O "$temp_dir/riptide.tar.gz.sha256" 2>/dev/null || true
    else
        log_error "curl or wget required"
        exit 1
    fi

    # Verify checksum if available
    if [ -f "$temp_dir/riptide.tar.gz.sha256" ] && [ -s "$temp_dir/riptide.tar.gz.sha256" ]; then
        log_info "Verifying checksum..."
        # Update checksum file to reference our renamed binary
        sed -i 's/riptide-[^[:space:]]*\.tar\.gz/riptide.tar.gz/' "$temp_dir/riptide.tar.gz.sha256"

        if command -v sha256sum &> /dev/null; then
            cd "$temp_dir"
            if sha256sum -c riptide.tar.gz.sha256 > /dev/null 2>&1; then
                cd - > /dev/null
                log_info "Checksum verified!"
            else
                cd - > /dev/null
                log_warn "Checksum verification failed"
            fi
        elif command -v shasum &> /dev/null; then
            cd "$temp_dir"
            if shasum -a 256 -c riptide.tar.gz.sha256 > /dev/null 2>&1; then
                cd - > /dev/null
                log_info "Checksum verified!"
            else
                cd - > /dev/null
                log_warn "Checksum verification failed"
            fi
        else
            log_warn "sha256sum/shasum not found, skipping verification"
        fi
    else
        log_warn "Checksum file not available, skipping verification"
    fi

    # Extract binary
    log_info "Extracting..."
    if ! tar -xzf "$temp_dir/riptide.tar.gz" -C "$temp_dir"; then
        log_error "Failed to extract binary"
        exit 1
    fi

    if [ ! -f "$temp_dir/riptide" ]; then
        log_error "Binary not found in archive"
        exit 1
    fi

    # Make executable and copy to install directory
    chmod +x "$temp_dir/riptide"

    if [ "$INSTALL_DIR" = "/usr/local/bin" ] || [ "$INSTALL_DIR" = "/usr/bin" ]; then
        log_info "Installing to $INSTALL_DIR (requires sudo)"
        sudo cp "$temp_dir/riptide" "$INSTALL_DIR/riptide"
    else
        log_info "Installing to $INSTALL_DIR"
        mkdir -p "$INSTALL_DIR"
        cp "$temp_dir/riptide" "$INSTALL_DIR/riptide"
    fi
}

# Verify installation
verify_install() {
    if command -v riptide &> /dev/null; then
        local installed_version=$(riptide --version 2>/dev/null || echo "unknown")
        log_info "Riptide installed successfully!"
        log_info "Version: $installed_version"
        log_info "Location: $(command -v riptide)"
    else
        log_error "Failed to verify installation"
        log_warn "Make sure $INSTALL_DIR is in your PATH"
        exit 1
    fi
}

# Main installation flow
main() {
    log_info "Installing Riptide..."
    detect_platform
    get_latest_version
    get_binary_name
    download_and_extract
    verify_install
    log_info "Installation complete!"
}

main "$@"
