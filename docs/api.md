# VMIPS Rust API Documentation

This document provides comprehensive API documentation for the VMIPS Rust simulator library, including the new v0.3.0 REST API and WebSocket interfaces.

## Table of Contents

1. [Core Modules](#core-modules)
2. [Functional Simulator](#functional-simulator)
3. [Timing Simulator](#timing-simulator)
4. [Interactive Debugger API](#interactive-debugger-api) ✨ **New in v0.3.0**
5. [Visualization API](#visualization-api) ✨ **New in v0.3.0**
6. [REST API](#rest-api) ✨ **New in v0.3.0**
7. [WebSocket API](#websocket-api) ✨ **New in v0.3.0**
8. [Multi-Core API](#multi-core-api) ✨ **New in v0.3.0**
9. [Memory System](#memory-system)
10. [Instruction Set](#instruction-set)
11. [Utilities](#utilities)
12. [Examples](#examples)

## Core Modules

### `vmips_rust::functional_simulator`

The functional simulator provides cycle-accurate simulation of MIPS instruction execution without timing details.

#### Key Components

- `Simulator`: Main functional simulator struct
- `Memory`: Memory subsystem implementation
- `Registers`: Register file implementation
- `Instructions`: MIPS instruction definitions and execution logic

### `vmips_rust::timing_simulator`

The timing simulator provides detailed pipeline simulation with configurable timing parameters.

#### Key Components

- `Simulator`: Main timing simulator struct
- `Pipeline`: Pipeline implementation with hazard detection
- `Cache`: Cache hierarchy simulation
- `BranchPredictor`: Branch prediction mechanisms
- `Tomasulo`: Out-of-order execution engine

## Functional Simulator

### Creating a Functional Simulator

```rust
use vmips_rust::functional_simulator::simulator::Simulator;

// Create simulator with 8KB memory
let mut simulator = Simulator::new(8192);
```

### Loading Programs

```rust
// Load instruction at address 0
simulator.memory.write_word_init(0, 0x20010001); // ADDI $1, $0, 1

// Load data into memory
simulator.memory.write_word_init(0x1000, 42);
```

### Executing Instructions

```rust
// Execute single instruction
simulator.step();

// Run until completion
simulator.run();
```

### Accessing State

```rust
// Read register values
let reg_value = simulator.registers.read(1);

// Read memory
let mem_value = simulator.memory.read_word(0x1000);

// Get program counter (through public interface)
// Note: PC is managed internally
```

## Timing Simulator

### Configuration

```rust
use vmips_rust::timing_simulator::config::{PipelineConfig, CacheConfig, BranchPredictorType};
use vmips_rust::timing_simulator::simulator::Simulator;

// Configure pipeline
let pipeline_config = PipelineConfig::new(5)  // 5-stage pipeline
    .with_latencies(vec![1, 1, 1, 1, 1])      // Stage latencies
    .with_forwarding(true)                     // Enable forwarding
    .with_branch_prediction(true, BranchPredictorType::TwoBit);

// Configure caches
let icache_config = CacheConfig::new(32768, 4, 64);  // 32KB, 4-way, 64B blocks
let dcache_config = CacheConfig::new(32768, 4, 64);

// Create simulator
let mut simulator = Simulator::new(
    pipeline_config,
    icache_config,
    dcache_config,
    65536  // 64KB memory
);
```

### Visualization

```rust
// Enable pipeline visualization
simulator.enable_visualization(true);
simulator.configure_visualization(true, true);  // Show pipeline and cache stats

// Set output format
use vmips_rust::timing_simulator::visualization::OutputFormat;
simulator.set_visualization_format(OutputFormat::Text);
```

### Execution Modes

```rust
use vmips_rust::timing_simulator::simulator::ExecutionMode;

// The simulator supports different execution modes:
// - InOrder: Traditional in-order pipeline
// - OutOfOrder: Tomasulo-based out-of-order execution

// Mode is configured automatically based on pipeline configuration
```

## Interactive Debugger API ✨ **New in v0.3.0**

The interactive debugger provides comprehensive debugging capabilities with a programmatic interface.

### Creating a Debugger

```rust
use vmips_rust::debugger::InteractiveDebugger;

let mut debugger = InteractiveDebugger::new();
debugger.start_session()?;
```

### Breakpoint Management

```rust
use vmips_rust::debugger::commands::DebugCommand;

// Set unconditional breakpoint
let cmd = DebugCommand::SetBreakpoint { address: 0x1000 };
let result = debugger.execute_command(cmd);

// Set conditional breakpoint
let cmd = DebugCommand::SetConditionalBreakpoint {
    condition: "$t0 == 42".to_string(),
    address: Some(0x1004),
};
let result = debugger.execute_command(cmd);

// Remove breakpoint
let cmd = DebugCommand::RemoveBreakpoint { address: 0x1000 };
let result = debugger.execute_command(cmd);
```

### Step Control

```rust
// Single step
let cmd = DebugCommand::Step { count: Some(1) };
debugger.execute_command(cmd);

// Step over function calls
let cmd = DebugCommand::StepOver;
debugger.execute_command(cmd);

// Continue execution
let cmd = DebugCommand::Continue;
debugger.execute_command(cmd);
```

### State Inspection

```rust
// Inspect all registers
let cmd = DebugCommand::InspectRegisters;
let result = debugger.execute_command(cmd);

// Inspect specific register
let cmd = DebugCommand::InspectRegister { 
    register: "$t0".to_string() 
};
let result = debugger.execute_command(cmd);

// Inspect memory
let cmd = DebugCommand::InspectMemory { 
    address: 0x1000, 
    length: Some(64) 
};
let result = debugger.execute_command(cmd);
```

## Visualization API ✨ **New in v0.3.0**

The visualization engine provides programmatic control over real-time visualizations.

### Creating Visualization Engine

```rust
use vmips_rust::visualization::{VisualizationEngine, VisualizationView};

let mut engine = VisualizationEngine::new();

// Add visualization views
engine.add_view("pipeline".to_string(), VisualizationView::Pipeline);
engine.add_view("cache".to_string(), VisualizationView::Cache);
engine.add_view("performance".to_string(), VisualizationView::Performance);
```

### Pipeline Visualization

```rust
use vmips_rust::visualization::{PipelineViewer, ViewingMode};

let mut viewer = PipelineViewer::new();
viewer.set_viewing_mode(ViewingMode::Horizontal);
viewer.enable_real_time_updates(true);

// Render pipeline state
let output = viewer.render(&simulator_state)?;
let svg_content = String::from_utf8(output.content)?;
```

### Cache Visualization

```rust
use vmips_rust::visualization::{CacheViewer, CacheVisualizationMode};

let mut cache_viewer = CacheViewer::new();
cache_viewer.set_visualization_mode(CacheVisualizationMode::ThreeDimensional);
cache_viewer.enable_heat_map(true);

let output = cache_viewer.render(&cache_state)?;
```

### Export Capabilities

```rust
use vmips_rust::visualization::ExportFormat;

// Export as SVG
let svg_data = engine.export_visualization("pipeline", ExportFormat::SVG)?;

// Export as JSON data
let json_data = engine.export_visualization("performance", ExportFormat::JSON)?;

// Export as PNG (requires additional dependencies)
let png_data = engine.export_visualization("cache", ExportFormat::PNG)?;
```

## REST API ✨ **New in v0.3.0**

The REST API provides HTTP endpoints for remote simulator control.

### Starting the Web Server

```bash
# Start server on port 8080
cargo run --features web --bin vmips_rust web --port 8080
```

### API Endpoints

#### Simulator Control

**Start Simulation**
```http
POST /api/v1/simulator/start
Content-Type: application/json

{
  "program": "base64_encoded_binary",
  "memory_size": 65536,
  "simulator_type": "timing"
}
```

**Step Execution**
```http
POST /api/v1/simulator/step
Content-Type: application/json

{
  "steps": 1
}
```

**Get Simulator State**
```http
GET /api/v1/simulator/state
```

Response:
```json
{
  "pc": 4096,
  "registers": {
    "$t0": 42,
    "$t1": 84
  },
  "cycle_count": 156,
  "status": "running"
}
```

#### Debugger Control

**Set Breakpoint**
```http
POST /api/v1/debugger/breakpoints
Content-Type: application/json

{
  "address": "0x1000",
  "condition": null
}
```

**List Breakpoints**
```http
GET /api/v1/debugger/breakpoints
```

**Continue Execution**
```http
POST /api/v1/debugger/continue
```

#### Visualization Control

**Get Available Views**
```http
GET /api/v1/visualization/views
```

**Configure Visualization**
```http
POST /api/v1/visualization/config
Content-Type: application/json

{
  "color_scheme": "Dark",
  "update_frequency": "HighFrequency",
  "animation": {
    "enabled": true,
    "duration_ms": 250
  }
}
```

**Export Visualization**
```http
GET /api/v1/visualization/export/{view_type}/{format}
```

Example:
```http
GET /api/v1/visualization/export/pipeline/svg
```

#### Multi-Core Control

**Create Multi-Core Simulation**
```http
POST /api/v1/multicore/create
Content-Type: application/json

{
  "num_cores": 4,
  "memory_size": 1048576,
  "coherence_protocol": "MESI"
}
```

**Get Core States**
```http
GET /api/v1/multicore/cores/state
```

### Error Responses

All endpoints return consistent error responses:

```json
{
  "error": "InvalidRequest",
  "message": "Detailed error description",
  "code": 400
}
```

## WebSocket API ✨ **New in v0.3.0**

Real-time communication via WebSocket for live updates and interactive control.

### Connecting to WebSocket

```javascript
const ws = new WebSocket('ws://localhost:8080/ws');

ws.onopen = function(event) {
    console.log('Connected to VMIPS simulator');
};

ws.onmessage = function(event) {
    const message = JSON.parse(event.data);
    handleMessage(message);
};
```

### Message Types

#### Subscription Management

**Subscribe to Events**
```json
{
  "type": "subscribe",
  "events": ["state_update", "breakpoint_hit", "visualization_update"]
}
```

**Unsubscribe from Events**
```json
{
  "type": "unsubscribe",
  "events": ["state_update"]
}
```

#### Simulator Control

**Start Simulation**
```json
{
  "type": "simulator_command",
  "command": "start",
  "params": {
    "program": "base64_encoded_binary",
    "memory_size": 65536
  }
}
```

**Step Execution**
```json
{
  "type": "simulator_command",
  "command": "step",
  "params": {
    "count": 1
  }
}
```

#### Debugger Commands

**Set Breakpoint**
```json
{
  "type": "debugger_command",
  "command": "set_breakpoint",
  "params": {
    "address": "0x1000"
  }
}
```

#### Real-time Updates

**State Update Event**
```json
{
  "type": "state_update",
  "data": {
    "pc": 4100,
    "registers": {"$t0": 42},
    "cycle": 157,
    "timestamp": "2024-01-15T10:30:45Z"
  }
}
```

**Breakpoint Hit Event**
```json
{
  "type": "breakpoint_hit",
  "data": {
    "address": "0x1000",
    "pc": 4096,
    "instruction": "0x20010001",
    "hit_count": 1
  }
}
```

**Visualization Update Event**
```json
{
  "type": "visualization_update",
  "data": {
    "view_type": "pipeline",
    "content_type": "image/svg+xml",
    "content": "base64_encoded_svg",
    "timestamp": "2024-01-15T10:30:45Z"
  }
}
```

### Error Handling

```json
{
  "type": "error",
  "error_code": "INVALID_COMMAND",
  "message": "Unknown command: invalid_cmd",
  "request_id": "req_123"
}
```

## Multi-Core API ✨ **New in v0.3.0**

Programmatic interface for multi-core processor simulation.

### Creating Multi-Core Manager

```rust
use vmips_rust::multicore::{MultiCoreManager, MultiCoreConfig, CoreConfig};

// Configure multi-core system
let config = MultiCoreConfig {
    num_cores: 4,
    memory_size: 1048576, // 1MB shared memory
    interconnect_config: Default::default(),
    coherence_protocol: CoherenceProtocol::MESI,
    core_configs: vec![
        CoreConfig {
            core_id: 0,
            frequency_mhz: 1000,
            l1_cache_size: 32768,
            out_of_order: false,
        },
        // ... more cores
    ],
};

let mut manager = MultiCoreManager::new(config)?;
```

### Core Management

```rust
// Start simulation on all cores
manager.start_simulation()?;

// Execute cycles
for cycle in 0..1000 {
    manager.execute_cycle()?;
}

// Get core states
let states = manager.get_cores_state();
for (core_id, state) in states {
    println!("Core {}: {:?}", core_id, state);
}
```

### Inter-Core Communication

```rust
use vmips_rust::multicore::interconnect::MessageType;

// Send message between cores
manager.send_inter_core_message(
    0, // from core
    1, // to core
    MessageType::DataRequest,
    vec![0x42, 0x43, 0x44, 0x45], // data
)?;
```

### Memory Coherence

```rust
// The memory coherence is handled automatically,
// but you can access coherence statistics
let stats = manager.get_statistics();
println!("Cache coherence misses: {}", stats.coherence_misses);
println!("Inter-core messages: {}", stats.inter_core_messages);
```

### Performance Analysis

```rust
// Get comprehensive multi-core statistics
let result = manager.stop_simulation()?;

println!("Total simulation time: {:?}", result.duration);
println!("Total cycles: {}", result.stats.total_cycles);
println!("Instructions executed: {}", result.stats.total_instructions);
println!("Average IPC: {:.2}", result.stats.aggregate_ipc);

// Per-core metrics
for (core_id, metrics) in result.per_core_metrics {
    println!("Core {} IPC: {:.2}", core_id, metrics.ipc);
}
```

## Memory System

### Memory Interface

```rust
use vmips_rust::functional_simulator::memory::Memory;

let mut memory = Memory::new(4096);  // 4KB memory

// Write operations
memory.write_word(0x1000, 0x12345678);      // Normal write
memory.write_word_init(0x1004, 0x87654321); // Initialization write

// Read operations
let value = memory.read_word(0x1000);  // Returns Option<u32>

// Byte operations
memory.write_byte(0x2000, 0xFF);
let byte_val = memory.read_byte(0x2000);
```

### Cache Configuration

```rust
use vmips_rust::timing_simulator::config::CacheConfig;

// Create cache configuration
let cache_config = CacheConfig::new(
    32768,  // Size in bytes
    4,      // Associativity
    64      // Block size in bytes
);

// Cache policies are configured internally:
// - LRU replacement policy
// - Write-back with write-allocate
```

## Instruction Set

### Supported Instructions

The simulator supports a comprehensive MIPS instruction set:

#### R-Type Instructions
- Arithmetic: `ADD`, `SUB`, `MULT`, `DIV`, `DIVU`
- Logical: `AND`, `OR`, `XOR`, `NOR`
- Shift: `SLL`, `SRL`, `SRA`, `SLLV`, `SRLV`, `SRAV`
- Comparison: `SLT`, `SLTU`
- Jump: `JR`, `JALR`
- Move: `MFHI`, `MFLO`, `MTHI`, `MTLO`

#### I-Type Instructions
- Arithmetic: `ADDI`, `ADDIU`
- Logical: `ANDI`, `ORI`, `XORI`
- Comparison: `SLTI`, `SLTIU`
- Memory: `LW`, `SW`, `LB`, `LBU`, `LH`, `LHU`, `SB`, `SH`
- Branch: `BEQ`, `BNE`, `BGTZ`, `BLEZ`, `BLTZ`, `BGEZ`
- Load Upper: `LUI`

#### J-Type Instructions
- Jump: `J`, `JAL`

#### Floating-Point Instructions
- Arithmetic: `ADD.S`, `SUB.S`, `MUL.S`, `DIV.S`
- Conversion: `CVT.S.W`, `CVT.W.S`
- Comparison: `C.EQ.S`, `C.LT.S`, `C.LE.S`
- Move: `MOV.S`, `ABS.S`, `NEG.S`
- Memory: `LWC1`, `SWC1`
- Branch: `BC1T`, `BC1F`

#### Special Instructions
- `NOP`: No operation
- `SYSCALL`: System call
- `BREAK`: Breakpoint

### Instruction Encoding

```rust
use vmips_rust::functional_simulator::instructions::Instruction;
use vmips_rust::functional_simulator::simulator::decode_instruction;

// Decode instruction from 32-bit word
let instruction = decode_instruction(0x20010001);  // ADDI $1, $0, 1

match instruction {
    Instruction::Addi { rt, rs, immediate } => {
        println!("ADDI ${}, ${}, {}", rt, rs, immediate);
    }
    _ => {}
}
```

## Utilities

### Logging

```rust
use vmips_rust::utils::logger::{Logger, LogLevel};

// Create logger
let mut logger = Logger::new(Some("simulation.log"), LogLevel::Debug);

// Log messages
logger.info("Starting simulation");
logger.debug("Detailed debug information");
logger.warning("Warning message");
logger.error("Error occurred");
```

### Assembly Parsing

```rust
use vmips_rust::assembler::Assembler;

// Create assembler
let mut assembler = Assembler::new();

// Assemble MIPS code
let assembly = "
    addi $t0, $zero, 10
    addi $t1, $zero, 20
    add $t2, $t0, $t1
";

let machine_code = assembler.assemble(assembly);
```

### ELF Loading

```rust
use vmips_rust::elf_loader::ElfLoader;

// Load ELF file
let elf_loader = ElfLoader::load_file("program.elf")?;

// Get entry point
let entry_point = elf_loader.entry_point();

// Load into memory
elf_loader.load_into_memory(&mut simulator.memory)?;
```

## Examples

### Basic Functional Simulation

```rust
use vmips_rust::functional_simulator::simulator::Simulator;

fn main() {
    let mut simulator = Simulator::new(4096);
    
    // Load simple program: add two numbers
    simulator.memory.write_word_init(0, 0x20010005);  // ADDI $1, $0, 5
    simulator.memory.write_word_init(4, 0x2002000A);  // ADDI $2, $0, 10
    simulator.memory.write_word_init(8, 0x00221820);  // ADD $3, $1, $2
    
    // Execute program
    for _ in 0..3 {
        simulator.step();
    }
    
    // Check result
    assert_eq!(simulator.registers.read(3), 15);
}
```

### Timing Simulation with Visualization

```rust
use vmips_rust::timing_simulator::config::{PipelineConfig, CacheConfig};
use vmips_rust::timing_simulator::simulator::Simulator;

fn main() {
    let pipeline_config = PipelineConfig::new(5).with_forwarding(true);
    let cache_config = CacheConfig::new(1024, 2, 32);
    
    let mut simulator = Simulator::new(
        pipeline_config,
        cache_config.clone(),
        cache_config,
        4096
    );
    
    // Enable visualization
    simulator.enable_visualization(true);
    
    // Load and run program
    // ... (load instructions)
    
    // Run with cycle limit
    let max_cycles = 100;
    for cycle in 0..max_cycles {
        // Visualization output will be generated automatically
        if simulator.pc >= program_end {
            break;
        }
    }
}
```

### Performance Analysis

```rust
use vmips_rust::timing_simulator::simulator::Simulator;

fn analyze_performance(simulator: &Simulator) {
    // Access performance statistics
    if let Some(stats) = simulator.get_statistics() {
        println!("Instructions executed: {}", stats.instructions_executed);
        println!("Cycles elapsed: {}", stats.cycles_elapsed);
        println!("CPI: {:.2}", stats.cycles_elapsed as f64 / stats.instructions_executed as f64);
        
        // Cache statistics
        println!("I-Cache hit rate: {:.2}%", stats.icache_hit_rate * 100.0);
        println!("D-Cache hit rate: {:.2}%", stats.dcache_hit_rate * 100.0);
        
        // Branch prediction statistics
        println!("Branch prediction accuracy: {:.2}%", stats.branch_prediction_accuracy * 100.0);
    }
}
```

## Error Handling

Most API functions return `Result` types or `Option` types for error handling:

```rust
// Memory operations return Option<T>
match memory.read_word(address) {
    Some(value) => println!("Read value: {}", value),
    None => println!("Invalid memory access"),
}

// File operations return Result<T, E>
match ElfLoader::load_file("program.elf") {
    Ok(loader) => { /* use loader */ },
    Err(e) => println!("Failed to load ELF: {:?}", e),
}
```

## Thread Safety

The simulator components are not thread-safe by default. For multi-threaded usage, wrap components in appropriate synchronization primitives:

```rust
use std::sync::{Arc, Mutex};

let simulator = Arc::new(Mutex::new(Simulator::new(4096)));

// Use from multiple threads
let sim_clone = simulator.clone();
std::thread::spawn(move || {
    let mut sim = sim_clone.lock().unwrap();
    sim.step();
});
```

## Performance Considerations

- Use `write_word_init()` for initial memory setup to bypass permission checks
- Enable compiler optimizations with `--release` flag for production use
- Consider memory size carefully - larger memories increase simulation overhead
- Cache configurations significantly impact timing simulation performance
- Visualization adds overhead - disable for performance-critical simulations

## Version Compatibility

This API documentation is for VMIPS Rust v0.3.0. 

### New in v0.3.0
- Interactive Debugger API with comprehensive debugging capabilities
- Advanced Visualization API with real-time rendering and export
- REST API for remote simulator control via HTTP
- WebSocket API for real-time bidirectional communication
- Multi-Core API for multi-processor simulation and analysis
- Enhanced error handling and async support

### Breaking Changes from v0.2.x
- Some internal APIs have been refactored for better modularity
- Feature flags are now required for advanced features (`debugger`, `visualization`, `web`, `multicore`)
- WebSocket and REST APIs require async runtime (Tokio)

### Backward Compatibility
- Core simulation APIs remain compatible with v0.2.x
- Existing programs and configurations should work without modification
- Legacy visualization format is still supported alongside new formats

Breaking changes between versions will be documented in the CHANGELOG.md file.