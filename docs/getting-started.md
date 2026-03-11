# Getting Started with VMIPS Simulator v0.3.0

This guide will walk you through the process of setting up, building, and running MIPS programs on the VMIPS Simulator. It covers both the functional and timing simulators, the new interactive debugger, advanced visualization features, web interface, and multi-core simulation capabilities.

## Prerequisites

Before you begin, ensure you have the following installed:

-   **Rust and Cargo**: Version 1.56.0 or newer (required for new async features). You can install it via `rustup`.
-   **Basic MIPS Assembly Knowledge**: Familiarity with MIPS instruction set and assembly programming concepts will be beneficial.
-   **Text Editor or IDE**: For writing and editing MIPS assembly code.
-   **Modern Web Browser**: For using the web interface (Chrome, Firefox, Safari, or Edge).
-   **Network Access**: Required for web interface features and documentation.

## New in v0.3.0 ✨

- **🔧 Interactive Debugger**: GDB-like debugging with breakpoints, watchpoints, and step control
- **📊 Advanced Visualization**: Real-time pipeline, cache, and performance visualization
- **🌐 Web Interface**: Browser-based simulator control with REST API and WebSocket support
- **🚀 Multi-Core Foundation**: Scalable architecture for multi-core processor simulation
- **📦 Feature Flags**: Modular compilation with optional components
- **⚡ Async Runtime**: High-performance concurrent access and real-time updates

## Installation

### From Source

1.  **Clone the repository**:
    ```bash
    git clone https://github.com/muditbhargava66/vmips-simulator.git
    cd vmips-simulator
    ```

2.  **Build the project**:

    **Basic build (core features only):**
    ```bash
    cargo build --release
    ```

    **Build with all features (recommended):**
    ```bash
    cargo build --release --all-features
    ```

    **Build with specific features:**
    ```bash
    # Interactive debugger support
    cargo build --release --features debugger
    
    # Advanced visualization
    cargo build --release --features visualization
    
    # Web interface
    cargo build --release --features web
    
    # Multi-core simulation
    cargo build --release --features multicore
    
    # Multiple features
    cargo build --release --features "debugger,visualization,web"
    ```

### Feature Flags

VMIPS Simulator v0.3.0 uses feature flags for modular compilation:

| Feature | Description | Dependencies |
|---------|-------------|-------------|
| `debugger` | Interactive debugging capabilities | Core Rust |
| `visualization` | Advanced visualization engine | Core Rust |
| `web` | Web interface and REST/WebSocket APIs | tokio, warp |
| `multicore` | Multi-core simulation foundation | Core Rust |

### Compiled Binaries

After building, the compiled binaries will be located in the `target/release/` directory:

-   `target/release/vmips_rust`: The main simulator executable with all enabled features
-   `target/release/main_assembler`: The standalone assembler executable

### Quick Installation Verification

```bash
# Verify basic installation
cargo run --bin vmips_rust -- --help

# Verify feature compilation
cargo run --features debugger --bin vmips_rust -- --help
cargo run --features web --bin vmips_rust -- --help
```

## Running Your First Program

VMIPS Simulator allows you to run MIPS assembly programs using either the functional or timing simulator. First, you'll need to write and assemble your MIPS code.

### Step 1: Write MIPS Assembly Code

Create a new file, for example, `my_program.s`, and add some MIPS assembly instructions. Here's a simple example:

```asm
.data
my_data: .word 10, 20, 30

.text
.globl main
main:
    lw $t0, my_data($zero)      # Load first word (10) into $t0
    lw $t1, my_data+4($zero)    # Load second word (20) into $t1
    add $t2, $t0, $t1           # Add $t0 and $t1, store in $t2 (result 30)
    li $v0, 10                  # Syscall code for exit
    syscall                     # Exit program
```

### Step 2: Assemble the Program

Use the built-in assembler to convert your `.s` file into a binary executable (`.bin`):

```bash
cargo run --bin main_assembler assemble my_program.s my_program.bin
```

This command will create `my_program.bin` in your project root directory.

### Step 3: Run the Simulator

Now you can run your assembled program using either the functional or timing simulator.

#### Using the Functional Simulator

The functional simulator executes instructions sequentially, focusing on correctness rather than timing.

```bash
cargo run --bin vmips_rust functional my_program.bin
```

#### Using the Timing Simulator

The timing simulator models a pipelined MIPS processor, including hazards, caches, and advanced features like Tomasulo's algorithm and branch prediction. It provides detailed timing statistics.

```bash
cargo run --bin vmips_rust timing my_program.bin
```

## Enhanced Features Quick Start ✨

### Interactive Debugging

Start the simulator with debugging enabled:

```bash
# Functional simulator with debugger
cargo run --features debugger --bin vmips_rust functional --debug my_program.bin

# Timing simulator with debugger and visualization
cargo run --features "debugger,visualization" --bin vmips_rust timing --debug --visualize my_program.bin
```

**Basic debugging commands:**
```bash
(vmips-debugger) help                    # Show available commands
(vmips-debugger) break 0x1000           # Set breakpoint at address
(vmips-debugger) step                    # Single step execution
(vmips-debugger) continue                # Continue execution
(vmips-debugger) info registers          # Show register contents
(vmips-debugger) info memory 0x1000     # Show memory contents
```

### Advanced Visualization

Enable real-time visualization:

```bash
# Timing simulator with pipeline visualization
cargo run --features visualization --bin vmips_rust timing --visualize my_program.bin

# Export visualizations
cargo run --features visualization --bin vmips_rust timing --export-svg pipeline.svg my_program.bin
```

### Web Interface

Start the web server for browser-based control:

```bash
# Start web server on port 8080
cargo run --features web --bin vmips_rust web --port 8080

# With all features enabled
cargo run --features "web,debugger,visualization" --bin vmips_rust web --port 8080
```

Then open your browser to:
- **Main Interface**: http://localhost:8080
- **API Documentation**: http://localhost:8080/api/docs
- **Live Visualization**: http://localhost:8080/visualization

### Multi-Core Simulation

Run multi-core simulations:

```bash
# Basic multi-core simulation
cargo run --features multicore --bin vmips_rust multicore --cores 4 my_program.bin

# With web interface
cargo run --features "multicore,web" --bin vmips_rust web --multicore --cores 4
```

## Common Usage Patterns

### Educational Use

```bash
# Student learning pipeline concepts
cargo run --features "debugger,visualization" --bin vmips_rust timing --debug --visualize program.bin

# Instructor demonstrating cache behavior
cargo run --features "web,visualization" --bin vmips_rust web --port 8080
```

### Research and Development

```bash
# Performance analysis with full logging
cargo run --features "visualization,web" --bin vmips_rust timing --export-json metrics.json program.bin

# Multi-core architecture research
cargo run --features "multicore,web,visualization" --bin vmips_rust web --multicore --cores 8
```

### Development and Testing

```bash
# Quick functional verification
cargo run --bin vmips_rust functional program.bin

# Detailed debugging session
cargo run --features debugger --bin vmips_rust functional --debug program.bin
```

## Command Line Options

The main `vmips_rust` executable supports various command-line arguments to control simulation behavior:

```bash
cargo run --bin vmips_rust <simulator_type> <binary_file> [options]
```

### Simulator Types

-   `functional`: Fast, correctness-focused simulation
-   `timing`: Detailed pipeline simulation with performance modeling
-   `web`: Start web server for browser-based interface
-   `multicore`: Multi-core processor simulation

### Common Options

-   `--memory-size <size>`: Sets the total memory size in bytes (default: 32768)
-   `--max-steps <steps>`: Maximum number of instructions to execute (default: 1,000,000)
-   `--trace`: Enables detailed instruction tracing output
-   `--debug`: Enables verbose debug output
-   `--help`: Display help information

### Debugging Options ✨ **New in v0.3.0**

-   `--debug`: Enable interactive debugger (requires `debugger` feature)
-   `--breakpoint <address>`: Set initial breakpoint at specified address
-   `--auto-step <interval>`: Enable auto-stepping with interval in milliseconds
-   `--debug-script <file>`: Execute debugger commands from file

### Visualization Options ✨ **New in v0.3.0**

-   `--visualize`: Enable real-time visualization (requires `visualization` feature)
-   `--pipeline`: Show pipeline visualization
-   `--cache`: Show cache visualization
-   `--performance`: Show performance dashboard
-   `--export-svg <file>`: Export visualization as SVG
-   `--export-json <file>`: Export performance data as JSON
-   `--export-html <file>`: Export interactive visualization as HTML

### Web Interface Options ✨ **New in v0.3.0**

-   `--port <port>`: Web server port (default: 8080)
-   `--host <host>`: Web server host (default: localhost)
-   `--session-timeout <seconds>`: Session timeout in seconds (default: 3600)
-   `--max-sessions <count>`: Maximum concurrent sessions (default: 10)

### Multi-Core Options ✨ **New in v0.3.0**

-   `--cores <num>`: Number of processor cores (default: 2)
-   `--coherence <protocol>`: Cache coherence protocol (MESI, MSI)
-   `--interconnect <type>`: Interconnect type (bus, mesh, ring)
-   `--core-config <file>`: Per-core configuration file

### Timing Simulator Specific Options

-   `--pipeline-stages <num>`: Number of pipeline stages (default: 5)
-   `--no-forwarding`: Disables data forwarding
-   `--no-branch-prediction`: Disables branch prediction
-   `--tomasulo`: Enables Tomasulo's algorithm for out-of-order execution
-   `--superscalar <width>`: Enables superscalar execution (e.g., `--superscalar 2`)
-   `--l1d-cache <size> <assoc> <block_size>`: Configure L1 data cache
-   `--l1i-cache <size> <assoc> <block_size>`: Configure L1 instruction cache
-   `--l2-cache <size> <assoc> <block_size>`: Configure L2 cache

### Examples

```bash
# Basic functional simulation
cargo run --bin vmips_rust functional program.bin

# Timing simulation with debugging and visualization
cargo run --features "debugger,visualization" --bin vmips_rust timing --debug --visualize program.bin

# Web interface with all features
cargo run --features "web,debugger,visualization,multicore" --bin vmips_rust web --port 8080

# Multi-core simulation with 4 cores
cargo run --features multicore --bin vmips_rust multicore --cores 4 program.bin

# Export pipeline visualization
cargo run --features visualization --bin vmips_rust timing --export-svg pipeline.svg program.bin

# High-performance timing simulation
cargo run --bin vmips_rust timing --superscalar 2 --tomasulo --pipeline-stages 7 program.bin
```

## Next Steps

### Core Documentation
-   Explore the [Instruction Set](instruction-set.md) documentation for a full list of supported MIPS instructions
-   Dive deeper into the simulator's design with the [Architecture Overview](architecture.md)
-   Check out the [Examples](examples.md) directory for more complex MIPS programs and usage scenarios
-   For detailed information on each simulator, refer to [Functional Simulator](functional-simulator.md) and [Timing Simulator](timing-simulator.md) documentation

### New v0.3.0 Features ✨
-   Learn interactive debugging with the [Interactive Debugger Guide](debugger.md)
-   Master advanced visualization with the [Visualization Guide](visualization.md)
-   Set up remote access with the [Web Interface Documentation](web-interface.md)
-   Explore parallel processing with the [Multi-Core Guide](multicore.md)
-   Use the [API Reference](api.md) for programmatic control

### Learning Paths

**For Students:**
1. Start with [Functional Simulator](functional-simulator.md) for basic MIPS concepts
2. Progress to [Timing Simulator](timing-simulator.md) for pipeline understanding
3. Use [Interactive Debugger](debugger.md) for hands-on learning
4. Explore [Visualization Guide](visualization.md) for visual learning

**For Researchers:**
1. Review [Architecture Overview](architecture.md) for system design
2. Use [Multi-Core Guide](multicore.md) for parallel architecture research
3. Leverage [API Reference](api.md) for automated experiments
4. Deploy [Web Interface](web-interface.md) for collaborative research

**For Developers:**
1. Understand the [API Reference](api.md) for integration
2. Follow [Web Interface Documentation](web-interface.md) for remote control
3. Use [Tutorials](tutorials.md) for step-by-step implementation guides
4. Refer to [Contributing](contributing.md) for development guidelines

## Troubleshooting

If you encounter any issues, please consult the [Troubleshooting](troubleshooting.md) guide.
