# UniCraft Build and Release Guide

## Prerequisites

- Rust 1.95 or newer
- Cargo workspace with `resolver = "3"`
- Native dependencies: C toolchain, pkg-config, fontconfig / libx11 / libwayland (Linux)

## Building Locally

```bash
# Build UniCraft executable
cargo build --release -p unicraft

# Run UniCraft
cargo run --release -p unicraft
```

## Supported Target Packages

- **Linux**: AppImage, Flatpak, `.tar.gz`
- **Windows**: Portable ZIP, MSI Installer
- **macOS**: `.app` bundle, DMG
