# Architecture Overview

The VMIPS Rust simulator is designed with a modular architecture, allowing for flexible simulation of various MIPS processor configurations. Version 0.3.0 introduces significant architectural enhancements including an **Interactive Debugger**, **Advanced Visualization Engine**, **Web-based Interface**, and **Multi-Core Simulation Foundation**, building upon the existing **Functional Simulator**, **Timing Simulator**, **Assembler**, and **Visualization Tools**.

## High-Level System Flow

```
+-----------------+       +-----------------+
| MIPS Assembly   |       | VMIPS Rust      |
| Code (.s files) |------>| Assembler       |
+-----------------+       | (main_assembler)|
                          +--------+--------+
                                   |
                                   v
                          +-----------------+
                          | Binary Program  |
                          | (.bin file)     |
                          +--------+--------+
                                   |
                                   v
                 +-------------------------------------+
                 |          VMIPS Rust Simulator       |
                 |          (vmips_rust executable)    |
                 +-------------------------------------+
                 |                                     |
        +--------v--------+                   +--------v--------+
        | Functional      |                   | Timing Simulator|
        | Simulator       |                   | (Pipelined,     |
        | (Correctness)   |                   |  Performance)   |
        +-----------------+                   +-----------------+
                 |                                     |
        +--------v-------------------------------------v--------+
        |                     Enhanced Features (v0.3.0)        |
        +-------------------------------------------------------+
        |  🔧 Interactive    📊 Advanced      🌐 Web            |
        |  Debugger         Visualization    Interface          |
        |                                                       |
        |  🚀 Multi-Core     📱 Real-time     🔗 REST API       |
        |  Foundation       Updates          & WebSocket        |
        +-------------------------------------------------------+
```

## Enhanced Architecture (v0.3.0)

### New Component Integration

The v0.3.0 architecture introduces four major enhancement layers:

1. **Interactive Debugging Layer** (`src/debugger/`)
2. **Advanced Visualization Engine** (`src/visualization/`)
3. **Web Interface Layer** (`src/web/`)
4. **Multi-Core Foundation** (`src/multicore/`)

### Component Interaction Flow

```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Web Client    │◄──►│  WebSocket      │◄──►│ Visualization   │
│   (Browser)     │    │  Server         │    │ Engine          │
└─────────────────┘    └─────────────────┘    └─────────────────┘
         │                       │                       │
         ▼                       ▼                       ▼
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   REST API      │◄──►│ Simulator Core  │◄──►│ Interactive     │
│   Endpoints     │    │ (Functional/    │    │ Debugger        │
└─────────────────┘    │  Timing)        │    └─────────────────┘
         │             └─────────────────┘               │
         │                       │                       │
         ▼                       ▼                       ▼
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Session       │    │ Multi-Core      │    │ State           │
│   Management    │    │ Manager         │    │ Inspector       │
└─────────────────┘    └─────────────────┘    └─────────────────┘
```

## Component Breakdown

### Enhanced Components (v0.3.0)

#### 🔧 Interactive Debugger (`src/debugger/`)

A comprehensive debugging system that provides GDB-like functionality for MIPS simulation:

**Key Sub-components:**
- **Breakpoint Manager** (`breakpoint_manager.rs`): Manages conditional breakpoints, watchpoints, and hit counting
- **Step Controller** (`step_controller.rs`): Handles single-step, step-over, step-into, and step-out operations
- **State Inspector** (`state_inspector.rs`): Deep introspection of registers, memory, pipeline, and cache state
- **Command Parser** (`commands.rs`): Parses and validates debugger commands
- **Debugger Core** (`mod.rs`): Main debugger interface and session management

**Features:**
- Conditional breakpoints with register/memory value comparisons
- Watchpoints for monitoring memory and register changes
- Call stack tracking and backtrace generation
- Performance profiling with built-in counters
- Auto-stepping with configurable intervals

#### 📊 Advanced Visualization Engine (`src/visualization/`)

A powerful visualization system that provides real-time, interactive views of processor state:

**Key Sub-components:**
- **Visualization Engine** (`mod.rs`): Core rendering engine with plugin architecture
- **Renderers** (`renderers.rs`): Base renderer implementations for different view types
- **Pipeline Viewer** (`pipeline_viewer.rs`): Real-time pipeline visualization with multiple modes
- **Cache Viewer** (`cache_viewer.rs`): 3D cache hierarchy visualization and analysis
- **Performance Viewer** (`performance_viewer.rs`): Performance analytics dashboard

**Features:**
- Multiple rendering formats (SVG, PNG, HTML, JSON, CSV)
- Real-time updates with configurable frequencies
- Interactive 3D cache visualization
- Performance trend analysis and alerting
- Custom renderer plugin support
- Export capabilities for reports and presentations

#### 🌐 Web Interface (`src/web/`)

A modern web-based interface for remote simulation control and monitoring:

**Key Sub-components:**
- **Web Server** (`mod.rs`): HTTP server with session management using Warp framework
- **WebSocket Handler** (`websocket.rs`): Real-time bidirectional communication
- **REST API Handlers** (`handlers.rs`): RESTful endpoints for simulator control
- **Session Management**: Multi-user support with isolated simulation sessions

**Features:**
- Real-time WebSocket communication for live updates
- RESTful API for programmatic control
- Session isolation for concurrent users
- Authentication and authorization support
- Responsive web interface compatible with modern browsers

#### 🚀 Multi-Core Simulation Foundation (`src/multicore/`)

Scalable architecture for multi-core processor simulation and research:

**Key Sub-components:**
- **Multi-Core Manager** (`core_manager.rs`): Manages multiple processor cores and coordination
- **Simulator Core** (`simulator_core.rs`): Individual core simulation with local state
- **Memory Coherence** (`memory_coherence.rs`): Cache coherence protocol implementation
- **Interconnect** (`interconnect.rs`): Inter-core communication infrastructure
- **Scheduling** (`scheduling.rs`): Core scheduling and synchronization primitives

**Features:**
- Configurable number of cores with individual configurations
- Basic cache coherence protocol (MESI foundation)
- Inter-core message passing and synchronization
- Shared memory system with conflict tracking
- Performance analysis for multi-core workloads

### Core Components (Enhanced)

#### 1. Assembler (`src/assembler/`)

The built-in assembler converts MIPS assembly code (`.s` files) into machine code (binary programs). It supports a wide range of MIPS instructions, directives (e.g., `.data`, `.text`, `.word`, `.byte`, `.half`, `.ascii`, `.asciiz`, `.space`, `.align`), and pseudo-instructions (e.g., `move`, `li`, `la`, `b`). It performs two passes to handle labels and symbol resolution.

**Enhanced in v0.3.0:**
- Integration with debugger for source-level debugging
- Support for debug symbol generation
- Enhanced error reporting with line numbers and context

#### 2. Functional Simulator (`src/functional_simulator/`)

The functional simulator focuses solely on the correct execution of MIPS instructions and the accurate update of the architectural state (registers and memory). It does not model any timing aspects or pipeline behavior. It's primarily used for verifying the correctness of instruction implementations and for simple program execution.

**Key Sub-components:**
-   **Simulator Core**: Manages the simulation loop, instruction fetch-decode-execute cycle, PC management, and exception handling.
-   **Instruction Set**: Defines and implements the behavior of each MIPS instruction.
-   **Memory System**: Models byte-addressable memory with word, halfword, and byte access modes, including alignment checks.
-   **Register File**: Implements 32 general-purpose registers, HI/LO registers, and 32 floating-point registers.

**Enhanced in v0.3.0:**
- Debugger integration for breakpoint support
- Enhanced error reporting and exception handling
- Performance counter integration
- Web API endpoints for remote control

#### 3. Timing Simulator (`src/timing_simulator/`)

The timing simulator is a more advanced component that models the cycle-by-cycle behavior of a MIPS processor, including various microarchitectural features:

-   **Pipelined Execution**: Implements a configurable pipeline (default 5-stage: Fetch, Decode, Execute, Memory, Writeback) with adjustable stage latencies.
-   **Hazard Detection and Resolution**: Detects and handles data hazards (RAW, WAR, WAW) and control hazards (branches, jumps) through stalling and forwarding mechanisms.
-   **Data Forwarding**: Implements data forwarding paths to reduce stalls caused by data dependencies.
-   **Cache Hierarchy**: Models a multi-level cache system (L1 instruction cache, L1 data cache, and optional L2 cache) with configurable parameters such as size, associativity, block size, replacement policies (LRU, FIFO, Random, LFU), write policies (write-through, write-back), and allocation policies (write-allocate, no-write-allocate). It also supports prefetching strategies.
-   **Branch Prediction**: Incorporates advanced branch prediction techniques, including a 2-bit saturating counter for dynamic prediction and a Branch Target Buffer (BTB) for predicting branch targets.
-   **Tomasulo's Algorithm (Out-of-Order Execution)**: A key feature enabling out-of-order execution. This implementation includes:
    -   **Reservation Stations**: Buffers for holding instructions and their operands.
    -   **Reorder Buffer (ROB)**: Ensures in-order commitment of instructions.
    -   **Common Data Bus (CDB)**: Broadcasts results from functional units.
    -   **Register Renaming**: Eliminates WAR and WAW hazards.
-   **Superscalar Execution**: Can be configured to simulate a superscalar processor, allowing it to issue multiple independent instructions per cycle.

**Enhanced in v0.3.0:**
- Real-time visualization integration with pipeline viewer
- Advanced cache visualization with 3D representations
- Debugger integration for cycle-accurate debugging
- Performance analytics dashboard integration
- WebSocket streaming for real-time monitoring
- Multi-core simulation foundation support

#### 4. Enhanced Visualization and Debugging Tools

The simulator provides extensive tools for understanding and debugging program execution:

**Traditional Features (Enhanced):**
-   **Cycle-by-Cycle Pipeline Visualization**: Now with interactive controls, multiple viewing modes, and real-time updates
-   **Cache Hierarchy Visualization**: Enhanced with 3D views, heat maps, and detailed access pattern analysis
-   **Register and Memory Dumps**: Now with change tracking and conditional monitoring
-   **Instruction Tracing**: Enhanced with source-level correlation and performance annotation
-   **Performance Statistics**: Expanded metrics with trend analysis and alerting

**New in v0.3.0:**
-   **Interactive Debugging**: GDB-like debugging with breakpoints, watchpoints, and step control
-   **Real-time Dashboard**: Live performance monitoring with customizable widgets
-   **Web-based Interface**: Browser-accessible simulation control and monitoring
-   **3D Visualizations**: Advanced 3D cache and processor visualizations
-   **Export Capabilities**: Multiple export formats for analysis and presentation
-   **Multi-Core Analysis**: Tools for analyzing multi-core performance and behavior

## Architectural Principles

### Modularity and Feature Flags

The v0.3.0 architecture uses Rust feature flags to enable modular compilation:

```toml
[features]
default = []
debugger = []           # Interactive debugging capabilities
visualization = []      # Advanced visualization engine
web = ["tokio", "warp"] # Web interface and WebSocket support
multicore = []          # Multi-core simulation foundation
```

### Async Architecture

The web interface uses Tokio-based async architecture for high-performance concurrent access:

- **Non-blocking I/O**: WebSocket and HTTP handling
- **Concurrent Sessions**: Multiple users can access different simulation instances
- **Real-time Updates**: Live streaming of simulation state changes
- **Resource Management**: Efficient handling of long-running simulations

### Plugin Architecture

The visualization engine supports a plugin-based architecture:

- **Custom Renderers**: Users can create custom visualization renderers
- **Extensible Formats**: Support for additional export formats
- **Event System**: Subscribe to simulation events for custom processing
- **Theme Support**: Customizable color schemes and layouts

### Performance Considerations

- **Lazy Evaluation**: Visualizations are rendered only when needed
- **Caching**: Expensive operations are cached with configurable limits
- **Streaming**: Real-time data is streamed efficiently via WebSockets
- **Memory Management**: Careful memory management for long-running simulations

This modular and feature-rich architecture makes VMIPS Rust a powerful tool for both learning and research in computer architecture, with v0.3.0 adding significant capabilities for debugging, visualization, web-based access, and multi-core simulation research.
