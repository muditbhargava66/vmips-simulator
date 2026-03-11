# VMIPS Simulator Documentation

Welcome to the documentation for the VMIPS Simulator project. This directory contains detailed information about the simulator's architecture, features, and usage.

## Table of Contents

- [Getting Started](getting-started.md) - Installation and basic usage
- [Architecture Overview](architecture.md) - High-level design of the simulator
- [Interactive Debugger](debugger.md) - Comprehensive debugging capabilities
- [Advanced Visualization](visualization.md) - Enhanced visualization features
- [Web Interface](web-interface.md) - Browser-based interface and real-time monitoring
- [Multi-Core Simulation](multicore.md) - Multi-core processor simulation foundation
- [Instruction Set](instruction-set.md) - Supported MIPS instructions
- [Functional Simulator](functional-simulator.md) - Details about the functional simulator
- [Timing Simulator](timing-simulator.md) - Details about the pipelined timing simulator
- [Assembler](assembler.md) - Using the assembler to convert assembly code to machine code
- [API Reference](api.md) - REST API and WebSocket documentation
- [Examples](examples.md) - Example programs and usage scenarios
- [Tutorials](tutorials.md) - Step-by-step guides and learning resources
- [Troubleshooting](troubleshooting.md) - Common issues and solutions
- [Contributing](contributing.md) - Guidelines for contributing to the project

## Project Overview

VMIPS Simulator v0.3.0 is a comprehensive MIPS processor simulator written in Rust with enhanced features for education and research. It includes:

### Core Simulation Engines
1.  **Functional Simulator** - Accurately executes MIPS instructions with enhanced error handling
2.  **Timing Simulator** - Models configurable pipeline with improved visualization
   - 5-stage pipeline with hazard detection
   - Tomasulo's algorithm for out-of-order execution
   - Superscalar capabilities and advanced branch prediction
   - Real-time pipeline visualization with instruction flow
3.  **Enhanced Assembler** - Converts MIPS assembly code to machine code

### ✨ New in v0.3.0 - Enhanced Features

#### 🔧 Interactive Debugger
- **Comprehensive Breakpoint Management**: Set conditional breakpoints and watchpoints
- **Advanced Step Control**: Single-step, step-over, step-into, and step-out debugging
- **Deep State Inspection**: Real-time examination of registers, memory, pipeline, and cache
- **GDB-like Command Interface**: Familiar debugging commands and workflows
- **Performance Profiling**: Built-in performance counters and analysis tools

#### 📊 Advanced Visualization
- **Real-time Pipeline Viewer**: Multiple viewing modes (horizontal, vertical, datapath, timeline)
- **3D Cache Visualization**: Interactive cache hierarchy with heat maps and statistics
- **Performance Analytics Dashboard**: Live metrics tracking with trend analysis
- **Multiple Export Formats**: SVG, PNG, HTML, JSON, and CSV export capabilities
- **Customizable Themes**: Support for different color schemes and accessibility options

#### 🌐 Web-based Interface
- **Modern Browser Interface**: Responsive web-based simulator control
- **Real-time Communication**: WebSocket-based live updates and monitoring
- **RESTful API**: Complete HTTP API for programmatic control
- **Session Management**: Multi-user support with session isolation
- **Remote Access**: Run simulations remotely with web-based control

#### 🚀 Multi-Core Simulation Foundation
- **Core Management**: Configurable multi-core processor simulation
- **Memory Coherence**: Basic cache coherence protocol implementation
- **Inter-Core Communication**: Message passing and synchronization primitives
- **Scalable Architecture**: Foundation for future multi-core processor research

### Enhanced Capabilities
- **Feature Flags**: Modular compilation with `debugger`, `visualization`, `web`, and `multicore` features
- **Async Runtime**: Tokio-based async architecture for web services
- **Real-time Monitoring**: Live performance metrics and visualization updates
- **Educational Tools**: Comprehensive learning resources and interactive tutorials

### Previous Features (Enhanced)
- **Advanced Visualization Tools** - Pipeline behavior, cache hierarchy, and memory/register state
   - Multiple output formats (Text, CSV, JSON, SVG, HTML)
   - Status indicators for pipeline stages
   - Comprehensive instruction type support
   - Real-time updates and interactive controls

This simulator is designed for educational purposes and research, allowing users to understand processor behavior, pipeline hazards, cache performance, multi-core architectures, and advanced concepts like out-of-order execution and memory coherence.

## Quick Start

```bash
# Clone the repository
git clone https://github.com/muditbhargava66/vmips-simulator
cd vmips-simulator

# Build with all features (requires Rust 1.56+)
cargo build --release --all-features

# Run functional simulator with debugger
cargo run --features debugger --bin vmips_rust functional --debug

# Start web interface
cargo run --features web --bin vmips_rust web --port 8080

# Run timing simulator with visualization
cargo run --features "visualization,debugger" --bin vmips_rust timing --visualize --debug
```

## Dependencies

### Core Dependencies
- `clap` - Command-line interface
- `serde` - Serialization framework
- `log` - Logging infrastructure
- `colored` - Terminal color output

### Enhanced Features (v0.3.0)
- `tokio` - Async runtime for web services
- `warp` - Web framework for HTTP/WebSocket server
- `tungstenite` - WebSocket protocol implementation
- `uuid` - Unique identifier generation
- `thiserror` / `anyhow` - Enhanced error handling

## License

This project is licensed under the MIT License - see the [LICENSE](../LICENSE) file for details.
