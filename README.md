# PS2 Emulator Kit 🎮

![Rust](https://img.shields.io/badge/rust-1.75+-orange.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Build](https://img.shields.io/badge/build-passing-brightgreen.svg)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-lightgrey.svg)
![Crates.io](https://img.shields.io/badge/crates.io-ps2_emulator_kit-orange.svg)

> **A comprehensive toolkit for PlayStation 2 reverse engineering, analysis, and development.**  
> Built with Rust 🦀, powered by `wgpu` for cross-platform graphics, and designed for researchers, developers, and preservationists.

---

## 🌟 Why PS2 Emulator Kit?

The PlayStation 2 remains one of the most beloved consoles in gaming history. Yet working with its binaries, BIOS files, and graphics pipeline requires specialized tools scattered across multiple projects. **PS2 Emulator Kit** consolidates these capabilities into a single, modern, cross-platform toolkit built with Rust's safety and performance.

---

## ✨ Features at a Glance

| Category | Capabilities |
|----------|--------------|
| 🔍 **BIOS Analysis** | Multi-region detection, integrity verification, hex dump, section extraction |
| 📦 **ELF Parser** | Full PS2 ELF32 support, MIPS-specific sections, symbol extraction, dynamic analysis |
| 🎨 **Shader Analyzer** | SPIR-V disassembly, reflection, cross-compilation (GLSL/HLSL/MSL/C++), DXBC support |
| 🎮 **wgpu Renderer** | Cross-platform (Vulkan/DX12/Metal/WebGL), custom WGSL shaders, BIOS visualization |
| 🔄 **Full Pipeline** | End-to-end: BIOS → ELF → Shaders → Real-time visualization |

---

## 🚀 Quick Start

### Prerequisites

| Requirement | Version | Notes |
|-------------|---------|-------|
| **Rust** | 1.75+ | Install via [rustup.rs](https://rustup.rs/) |
| **Git** | Latest | For cloning |
| **CMake** | 3.20+ | Required for some dependencies |

#### Platform-Specific Dependencies

<details>
<summary><b>🪟 Windows</b></summary>

```powershell
# Visual Studio 2022 with "Desktop development with C++" workload
# Or: Build Tools for Visual Studio 2022
# Windows 10 SDK (10.0.19041.0 or newer)
```
</details>

<details>
<summary><b>🐧 Linux (Ubuntu/Debian)</b></summary>

```bash
sudo apt update && sudo apt install -y \
  build-essential pkg-config libvulkan-dev \
  libx11-dev libxrandr-dev libxi-dev libxxf86vm-dev \
  libasound2-dev libudev-dev libwayland-dev \
  libxkbcommon-dev
```
</details>

<details>
<summary><b>🍎 macOS</b></summary>

```bash
# Xcode Command Line Tools
xcode-select --install

# Optional: MoltenVK for Vulkan on Metal
brew install moltenvk
```
</details>

---

### Installation

```bash
# 1. Clone the repository
git clone https://github.com/yourusername/ps2_emulator_kit.git
cd ps2_emulator_kit

# 2. Build in release mode (optimized)
cargo build --release

# 3. Run the binary
./target/release/ps2_emulator_kit --help
```

---

## 📖 Usage Guide

### CLI Overview

```bash
ps2_emulator_kit [COMMAND] [OPTIONS]

Commands:
  bios      Analyze PS2 BIOS files
  elf       Parse PS2 ELF executables
  shader    Analyze shader files (SPIR-V, DXBC, WGSL, etc.)
  render    Run wgpu renderer demos
  full      Full pipeline: BIOS → Shader → Render
```

---

### 🔬 BIOS Analysis

```bash
# Basic info (region, size, SHA256, type)
ps2_emulator_kit bios --path /path/to/bios.bin --mode info

# Verify integrity (size, magic bytes, known strings)
ps2_emulator_kit bios --path /path/to/bios.bin --mode verify

# Hex dump (first 256 bytes)
ps2_emulator_kit bios --path /path/to/bios.bin --mode hexdump

# Extract known sections
ps2_emulator_kit bios --path /path/to/bios.bin --mode extract
```

**Example Output:**
```
📋 BIOS Information
═══════════════════
📁 Path: /bios/scph77004-eu.bin
📏 Size: 4194304 bytes (4.00 MB)
🔐 SHA256: a1b2c3d4e5f6...
🌍 Region: Europe (PAL)
🔢 Type: PlayStation 2 BIOS
🔢 Header (16 bytes): 00 78 1a 40 00 00 00 00 59 00 41 2b 05 00 20 14
```

---

### 📦 ELF Executable Analysis

```bash
# General info (class, endian, machine, entry point)
ps2_emulator_kit elf --path game.elf --mode info

# Program headers (segments)
ps2_emulator_kit elf --path game.elf --mode headers

# Symbols (functions, variables)
ps2_emulator_kit elf --path game.elf --mode symbols

# Section headers
ps2_emulator_kit elf --path game.elf --mode sections

# Dynamic entries (dependencies, init/fini)
ps2_emulator_kit elf --path game.elf --mode dynamic

# MIPS-specific (reginfo, options, abiflags)
ps2_emulator_kit elf --path game.elf --mode mips

# Everything as JSON
ps2_emulator_kit elf --path game.elf --mode all --output analysis.json
```

**Example Symbol Output:**
```json
{
  "name": "RenderFrame",
  "value": 1073741824,
  "size": 2048,
  "bind": "GLOBAL",
  "type": "FUNC",
  "visibility": "DEFAULT",
  "shndx": 12
}
```

---

### 🎨 Shader Analysis

```bash
# Analyze SPIR-V shader
ps2_emulator_kit shader --path shader.spv --format spirv

# Analyze with JSON output
ps2_emulator_kit shader --path shader.spv --format spirv --output analysis.json

# Batch analyze directory
ps2_emulator_kit shader --path shaders/ --output all_shaders.json
```

**Features:**
- SPIR-V disassembly & instruction count
- Reflection: entry points, uniform buffers, storage buffers, sampled images, push constants
- Cross-compilation: SPIR-V → GLSL, HLSL, MSL, C++
- DXBC parsing (basic chunk detection)

---

### 🎮 Renderer Demos

```bash
# Triangle demo (default)
ps2_emulator_kit render --demo triangle

# Quad with indices
ps2_emulator_kit render --demo quad

# Compute shader demo
ps2_emulator_kit render --demo compute

# BIOS visualization (animated!)
ps2_emulator_kit render --demo bios-visualization

# Custom shader
ps2_emulator_kit render --shader "path/to/custom.wgsl"
```

> **Note**: The `bios-visualization` demo animates BIOS data in real-time using uniform buffers!

---

### 🔄 Full Pipeline

```bash
# Complete workflow: BIOS + Shaders + Visualization
ps2_emulator_kit full \
  --bios-path /path/to/bios.bin \
  --shader-dir shaders/
```

---

## 🏗️ Building from Source

### Release Build (Optimized)
```bash
cargo build --release
```

### Development Build
```bash
cargo build
```

### Run Tests
```bash
cargo test
```

### Clean Build Artifacts
```bash
cargo clean          # Remove all build artifacts
cargo clean --release # Only release artifacts
```

---

## 📁 Project Structure

```
ps2_emulator_kit/
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── assets/                 # Place BIOS files here
├── shaders/
│   ├── builtin.wgsl        # Built-in shader demos
│   └── builtin.spv         # Compiled SPIR-V
└── src/
    ├── main.rs             # CLI entry point
    ├── bios.rs             # BIOS reader & analyzer
    ├── elf_parser.rs       # ELF parser with MIPS support
    ├── renderer.rs         # wgpu renderer
    ├── shader_analysis.rs  # Shader analyzer
    └── utils.rs            # Utility functions
```

---

## 🔧 Configuration

### Cargo.toml Highlights

```toml
[dependencies]
# Core graphics
wgpu = { version = "0.19", features = ["dx12", "metal", "webgl", "vulkan-portability", "wgc", "wgsl", "naga"] }
winit = "0.29"
pollster = "0.3"
bytemuck = { version = "1.14", features = ["derive"] }

# BIOS handling
walkdir = "2"
sha2 = "0.10"

# Binary parsing
goblin = "0.7"          # ELF, PE, Mach-O parsing
scroll = "0.11"         # Binary reading

# Utilities
clap = { version = "4.4", features = ["derive", "env"] }
anyhow = "1.0"
log = "0.4"
env_logger = "0.11"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

---

## 🎯 Use Cases

| User | Use Case |
|------|----------|
| **Emulator Developers** | Debug BIOS loading, analyze ELF loading, test shader compilation |
| **Game Preservationists** | Verify BIOS dumps, extract sections, document ELF structure |
| **Graphics Researchers** | Analyze SPIR-V shaders, cross-compile to target languages |
| **Security Researchers** | Analyze ELF binaries, extract symbols, understand memory layout |
| **Students/Learners** | Learn PS2 architecture, Rust systems programming, wgpu graphics |

---

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Commit changes: `git commit -m 'Add amazing feature'`
4. Push to branch: `git push origin feature/amazing-feature`
5. Open a Pull Request

### Code Style
```bash
# Format code
cargo fmt

# Lint
cargo clippy -- -D warnings
```

---

## 📄 License

Distributed under the **MIT License**. See `LICENSE` for more information.

---

## 🙏 Acknowledgments

- **[goblin](https://github.com/m4b/goblin)** - ELF/PE/Mach-O parsing
- **[wgpu](https://github.com/gfx-rs/wgpu)** - Cross-platform GPU API
- **[naga](https://github.com/gfx-rs/naga)** - Shader translation
- **[winit](https://github.com/rust-windowing/winit)** - Window management
- **[clap](https://github.com/clap-rs/clap)** - CLI parsing
- **PS2DEV Community** - Documentation & SDKs

---

## 📞 Support

- **Issues**: [GitHub Issues](https://github.com/yourusername/ps2_emulator_kit/issues)
- **Discussions**: [GitHub Discussions](https://github.com/yourusername/ps2_emulator_kit/discussions)

---

<div align="center">

**Made with ❤️ in Rust**  
*Preserving gaming history, one binary at a time.*

[⬆ Back to Top](#ps2-emulator-kit-)

</div>