# VMIPS Rust Simulator v0.3.0 Release Notes

## Release Highlights

VMIPS Rust Simulator v0.3.0 introduces major architectural enhancements focused on advanced algorithm support, sophisticated memory management, and multi-core simulation capabilities. This release also includes a comprehensive overhaul of the logging system and numerous code quality improvements.

## What's New

### Advanced Algorithm Support
- **Nested Loop Manager**: Detection and optimization for up to 3 levels of nested loops.
- **Function Call Handler**: Robust stack frame allocation and parameter management for JAL/JALR instructions.
- **Recursion Manager**: Stack-based recursion tracking with built-in depth limits.
- **Complex Branching Handler**: Advanced branching analysis and execution optimization.

### Advanced Memory Management
- **Dynamic Array Manager**: Runtime size determination and strict bounds checking.
- **Pointer Arithmetic Engine**: Safe pointer operations featuring overflow detection.
- **Memory Pattern Optimizer**: Stride pattern analysis for improved cache efficiency.
- **Advanced Stack Manager**: Automatic stack allocation and overflow prevention mechanisms.

### Algorithm Pattern Recognition
- **Sorting Pattern Detector**: Automated detection of sorting algorithms such as bubble sort and insertion sort.
- **Search Pattern Analyzer**: Optimization strategies for linear and binary search implementations.
- **Math Operation Optimizer**: Optimizations tailored for matrix and vector operations.
- **Data Structure Handler**: Analysis tools for array and linked structure manipulation.

### Multi-Core Simulation
- **Core Manager**: Independent execution management of multiple MIPS cores.
- **Memory Coherence**: Full MESI protocol implementation ensuring cache consistency across cores.
- **Interconnect Topologies**: Support for Bus, Ring, Mesh, and Crossbar configurations.
- **Visualization Tools**: Real-time state and communication monitoring for multi-core environments.

### Core System Improvements
- **Logging System Overhaul**: Replaced localized logger pattern with robust `log` and `env_logger` integration. Log messages now persist throughout the simulation lifecycle. File logging is completely opt-in via the `--log` CLI flag.
- **CLI Enhancements**: Added support for `--output <path>` to customize log file locations alongside the `--log` flag.
- **Runtime Visibility**: Added clear runtime warnings for unimplemented features (conditional breakpoints, watchpoints, pipeline resets, tail recursion detection) directly into the simulation output.

## Bug Fixes

- **Bubble Sort Detection**: Fixed a failure in `test_bubble_sort_detection` where the insertion pattern detector was incorrectly causing duplicate comparison deque entries.
- **Code Quality**: Reduced Clippy warnings significantly (from 91 to 6) through extensive codebase cleanup and modernization.
- **Clippy Warnings**: Fixed all remaining clippy warnings in the codebase
  - Prefixed unused parameters (`_memory`, `_rt`) in pipeline execution methods
  - Clean build with zero warnings
- **Logging System**: Verified and confirmed `--log` flag works correctly for file logging
  - Log files are created only when `--log` flag is passed
  - Console output works without `--log` flag
  - Log file path can be customized with `--output` flag

## Migration and Compatibility

- This release maintains backward compatibility for existing single-core MIPS assembly programs.
- Programs utilizing the new multi-core or advanced pipeline features should reference the updated documentation in the `README.md` and `docs/getting-started.md`.
- Ensure you pass the `--log` flag if you require detailed execution logs, as they are no longer generated implicitly.

## Installation

Download the appropriate binary for your platform from the GitHub Releases page, or build locally:
```bash
cargo build --release
```

Run a simple functional simulation with logging enabled:
```bash
cargo run --bin vmips_rust functional --log
```
