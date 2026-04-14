# horos

A command-line utility for bootstrapping C projects with pre-configured build environments and language server protocol (LSP) settings.

## Installation

### From Source
```bash
cargo install --path .
```

### From Crates.io
```bash
cargo install horos
```

## Usage

```bash
horos <PROJECT_NAME> [OPTIONS]
```

### Options

*   `-t, --type <TYPE>`: Template selection. Supported: `native` (default), `web`, `kernel`.
*   `--force`: Overwrite the target directory if it already exists.
*   `--dry-run`: Output planned filesystem operations to stdout without execution.

## Project Templates

### Native
A standard C11 project configuration. Compiles with `clang` using `-O2`, `-Wall`, and `-Wextra`.

### Web
Configured for WebAssembly (Wasm) targets via Emscripten. Generates a module without a main entry point, optimized for exported functions.

### Kernel
A freestanding environment for bare-metal or OS development. Uses `-ffreestanding`, `-nostdlib`, and `-nostdinc` flags.

## Generated Output

```text
<project_name>/
├── .clangd          # Clangd configuration with auto-detected resource paths
├── .gitignore       # Build and cache exclusions
├── README.md        # Project overview
├── build.sh         # Automated build script (POSIX compliant)
├── include/         # Header files directory
└── src/             # Source files directory
```

## Security and Performance

### Path Validation
The tool prevents path traversal attacks by rejecting project names containing `..` components or absolute paths. All project names are sanitized against shell-sensitive characters (`;`, `&`, `|`, `$`, etc.) to ensure safety in the generated `build.sh`.

### Resource Management
`horos` optimizes memory usage during template generation by pre-allocating string buffers and using direct buffer writing. It caches `PathBuf` structures to minimize redundant filesystem joining operations.

### Clangd Integration
The generated `.clangd` file includes the host's `clang` resource directory (detected via `clang -print-resource-dir`) to ensure the LSP can resolve system-level headers correctly in isolated or cross-compilation environments.

## License
MIT
