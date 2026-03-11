# 🏗️ Multi-Core Simulation Guide

The VMIPS Simulator v0.3.0 introduces comprehensive multi-core simulation capabilities, including memory coherence protocols, inter-core communication, and parallel execution analysis.

## Quick Start

### Basic Multi-Core Simulation

```bash
# Build with multicore feature
cargo build --features multicore

# Run 2-core simulation (default)
cargo run --features multicore --bin vmips_rust multicore

# Run 4-core simulation with visualization
cargo run --features multicore --bin vmips_rust multicore --cores 4 --visualize

# Run with specific memory size
cargo run --features multicore --bin vmips_rust multicore --cores 8 --memory-size 16384
```

### Configuration Options

```bash
vmips_rust multicore [OPTIONS]
    -c, --cores <NUM>            Number of cores [default: 2]
    -m, --memory-size <SIZE>     Shared memory size [default: 8192]
    -v, --visualize              Enable multi-core visualization
    --max-cycles <CYCLES>        Maximum simulation cycles [default: 1000]
    --protocol <PROTOCOL>        Coherence protocol: mesi, msi, moesi [default: mesi]
    --topology <TOPOLOGY>        Interconnect topology: bus, ring, mesh, crossbar [default: bus]
    --scheduling <POLICY>        Scheduling policy: round_robin, priority, load_balanced [default: round_robin]
```

## Architecture Overview

### Core Components

```
┌─────────────────────────────────────────────────┐
│               Multi-Core Manager                │
├─────────────────────────────────────────────────┤
│  Core 0  │  Core 1  │  Core 2  │  Core 3  │...  │
├─────────────────────────────────────────────────┤
│              Memory Coherence Controller        │
├─────────────────────────────────────────────────┤
│                 Interconnect Network            │
├─────────────────────────────────────────────────┤
│                Shared Memory System             │
└─────────────────────────────────────────────────┘
```

### Key Features

- **Independent Core Execution**: Each core runs its own instruction stream
- **Memory Coherence**: MESI, MSI, and MOESI protocols
- **Inter-Core Communication**: Message passing and shared memory
- **Load Balancing**: Multiple scheduling policies
- **Performance Analysis**: Per-core and aggregate metrics
- **Visualization**: Real-time multi-core state monitoring

## Memory Coherence

### Supported Protocols

#### MESI Protocol (Default)
- **Modified**: Cache has exclusive, modified copy
- **Exclusive**: Cache has exclusive, clean copy  
- **Shared**: Cache has shared, clean copy
- **Invalid**: Cache line is invalid

```bash
# Run with MESI protocol
cargo run --features multicore --bin vmips_rust multicore --protocol mesi
```

#### MSI Protocol
- **Modified**: Cache has exclusive, modified copy
- **Shared**: Cache has shared, clean copy
- **Invalid**: Cache line is invalid

```bash
# Run with MSI protocol
cargo run --features multicore --bin vmips_rust multicore --protocol msi
```

#### MOESI Protocol
- **Modified**: Cache has exclusive, modified copy
- **Owned**: Cache has ownership, may be shared
- **Exclusive**: Cache has exclusive, clean copy
- **Shared**: Cache has shared, clean copy
- **Invalid**: Cache line is invalid

```bash
# Run with MOESI protocol
cargo run --features multicore --bin vmips_rust multicore --protocol moesi
```

### Coherence Operations

The simulator automatically handles:
- **Cache-to-cache transfers**: Direct data sharing between cores
- **Invalidation messages**: Maintain coherence on writes
- **Write-back operations**: Update shared memory when needed
- **Snooping**: Monitor bus transactions for coherence

## Interconnect Networks

### Topology Options

#### Bus Topology (Default)
- All cores connected to shared bus
- Simple but limited scalability
- Good for 2-8 cores

```bash
cargo run --features multicore --bin vmips_rust multicore --topology bus
```

#### Ring Topology
- Cores connected in ring formation
- Better scalability than bus
- Predictable latency

```bash
cargo run --features multicore --bin vmips_rust multicore --topology ring
```

#### Mesh Topology
- 2D grid of cores with nearest-neighbor connections
- Excellent scalability
- Configurable dimensions

```bash
# 2x2 mesh for 4 cores
cargo run --features multicore --bin vmips_rust multicore --cores 4 --topology mesh
```

#### Crossbar Topology
- Full connectivity between all cores
- Maximum bandwidth but expensive
- Best for small core counts

```bash
cargo run --features multicore --bin vmips_rust multicore --topology crossbar
```

### Network Configuration

```rust
// Programmatic configuration
use vmips_rust::multicore::{MultiCoreConfig, InterconnectConfig, InterconnectTopology};

let config = MultiCoreConfig {
    num_cores: 4,
    interconnect_config: InterconnectConfig {
        topology: InterconnectTopology::Mesh { width: 2, height: 2 },
        link_bandwidth: 1000, // MB/s
        hop_latency: 5,       // cycles
        buffer_size: 64,      // messages
    },
    ..Default::default()
};
```

## Core Scheduling

### Scheduling Policies

#### Round Robin (Default)
- Equal time slices for all cores
- Fair but may not be optimal

```bash
cargo run --features multicore --bin vmips_rust multicore --scheduling round_robin
```

#### Priority-Based
- Cores scheduled based on workload priority
- Higher priority tasks run first

```bash
cargo run --features multicore --bin vmips_rust multicore --scheduling priority
```

#### Load Balanced
- Dynamically balance load across cores
- Minimizes idle time

```bash
cargo run --features multicore --bin vmips_rust multicore --scheduling load_balanced
```

#### Work Stealing
- Idle cores steal work from busy cores
- Automatic load balancing

```bash
cargo run --features multicore --bin vmips_rust multicore --scheduling work_stealing
```

### Workload Management

```rust
use vmips_rust::multicore::scheduling::{CoreScheduler, WorkloadType, ResourceRequirements};

let mut scheduler = CoreScheduler::new(SchedulingPolicy::LoadBalanced, 4);

// Add compute-intensive workload
let workload_id = scheduler.add_workload(
    WorkloadType::Compute,
    5, // priority
    Duration::from_millis(100), // estimated duration
    ResourceRequirements {
        cpu_utilization: 0.8,
        memory_bytes: 1024 * 1024,
        network_bandwidth: 100,
        ..Default::default()
    }
);
```

## Programming Multi-Core Applications

### Shared Memory Programming

```assembly
# Core 0: Producer
.text
.globl producer
producer:
    li $t0, 0x2000      # Shared memory address
    li $t1, 42          # Data to write
    sw $t1, 0($t0)      # Write to shared memory
    # Synchronization barrier
    sync
    jr $ra

# Core 1: Consumer  
.text
.globl consumer
consumer:
    li $t0, 0x2000      # Shared memory address
    # Wait for data
wait_loop:
    lw $t1, 0($t0)      # Read from shared memory
    beq $t1, $zero, wait_loop
    # Process data in $t1
    jr $ra
```

### Message Passing

```rust
// Send message between cores
manager.send_inter_core_message(
    0, // from core
    1, // to core  
    MessageType::DataTransfer,
    vec![1, 2, 3, 4], // data
)?;
```

### Synchronization Primitives

#### Barriers
```assembly
# Wait for all cores to reach this point
.text
barrier_wait:
    li $t0, 0x3000      # Barrier counter address
    ll $t1, 0($t0)      # Load-linked
    addi $t1, $t1, 1    # Increment counter
    sc $t1, 0($t0)      # Store-conditional
    beq $t1, $zero, barrier_wait  # Retry if failed
    
    # Check if all cores reached barrier
    li $t2, 4           # Number of cores
barrier_poll:
    lw $t1, 0($t0)
    bne $t1, $t2, barrier_poll
    jr $ra
```

#### Atomic Operations
```assembly
# Atomic compare-and-swap
.text
atomic_cas:
    # $a0 = address, $a1 = expected, $a2 = new_value
    ll $t0, 0($a0)      # Load-linked
    bne $t0, $a1, cas_failed
    sc $a2, 0($a0)      # Store-conditional
    beq $a2, $zero, atomic_cas  # Retry if failed
    li $v0, 1           # Success
    jr $ra
cas_failed:
    li $v0, 0           # Failed
    jr $ra
```

## Performance Analysis

### Metrics Collection

```bash
# Run with performance monitoring
cargo run --features multicore --bin vmips_rust multicore --cores 4 --visualize

# Output includes:
# - Per-core IPC
# - Cache hit rates
# - Coherence traffic
# - Load balance metrics
# - Communication patterns
```

### Performance Metrics

#### Per-Core Metrics
- Instructions executed
- Cycles elapsed
- Cache hit/miss rates
- Pipeline utilization
- Memory access patterns

#### System-Wide Metrics
- Aggregate IPC
- Load balance variance
- Communication overhead
- Memory bandwidth utilization
- Coherence efficiency

#### Example Output
```
Multi-Core Simulation Results:
==============================
Total Cores: 4
Simulation Time: 2.5s
Total Cycles: 10000

Per-Core Performance:
Core 0: 2500 instructions, 3000 cycles, IPC: 0.83
Core 1: 2400 instructions, 2900 cycles, IPC: 0.83  
Core 2: 2300 instructions, 2800 cycles, IPC: 0.82
Core 3: 2200 instructions, 2700 cycles, IPC: 0.81

Aggregate IPC: 0.82
Load Balance Variance: 0.01

Memory Coherence:
Cache-to-cache transfers: 245
Invalidations sent: 89
Write-backs: 34
Coherence efficiency: 92.3%

Communication:
Messages sent: 1024
Average latency: 12.5 cycles
Network utilization: 23.4%
```

## Visualization

### Real-Time Monitoring

When running with `--visualize`, the simulator provides:

- **Core State View**: Real-time status of each core
- **Pipeline Visualization**: Per-core pipeline states
- **Cache Coherence View**: Coherence state transitions
- **Communication Graph**: Inter-core message flow
- **Performance Dashboard**: Live metrics and trends

### Visualization Commands

```bash
# Enable all visualizations
cargo run --features "multicore,visualization" --bin vmips_rust multicore --visualize

# The output shows:
# [Core 0] PC:0x1000 State:Running Pipeline:[F|D|E|M|W]
# [Core 1] PC:0x2000 State:WaitingMemory Pipeline:[F|D|E|-|W]
# [Coherence] 0x1000: M->S (Core 0), 0x2000: I->E (Core 1)
# [Network] Messages: 12, Latency: 8.5 cycles, Utilization: 15.2%
```

## Debugging Multi-Core Applications

### Core-Specific Debugging

```bash
# Debug specific core
(vmips-debugger) core 0
(vmips-debugger) break 0x1000
(vmips-debugger) continue

# Switch to another core
(vmips-debugger) core 1
(vmips-debugger) break 0x2000
(vmips-debugger) continue

# Show all core states
(vmips-debugger) info cores
```

### Coherence Debugging

```bash
# Monitor coherence events
(vmips-debugger) watch coherence 0x1000
(vmips-debugger) continue
# Debugger stops when coherence state changes for address 0x1000

# Show coherence statistics
(vmips-debugger) info coherence
```

### Communication Debugging

```bash
# Monitor inter-core messages
(vmips-debugger) watch messages
(vmips-debugger) continue

# Show message queue states
(vmips-debugger) info messages
```

## API Reference

### MultiCoreManager

```rust
use vmips_rust::multicore::{MultiCoreManager, MultiCoreConfig};

// Create manager
let config = MultiCoreConfig::default();
let mut manager = MultiCoreManager::new(config)?;

// Load program into specific core
manager.load_program(0, &instructions)?;

// Start simulation
manager.start_simulation()?;

// Execute cycles
while manager.execute_cycle()? {
    // Process events
}

// Get final results
let results = manager.stop_simulation()?;
```

### Core Configuration

```rust
use vmips_rust::multicore::{CoreConfig, CoreType};

let core_config = CoreConfig {
    core_id: 0,
    frequency_mhz: 2000,
    l1_cache_size: 65536,
    out_of_order: true,
    pipeline_depth: 7,
    core_type: CoreType::Performance,
};
```

### Memory Coherence Control

```rust
use vmips_rust::multicore::memory_coherence::{CoherenceController, CoherenceProtocol};

let mut controller = CoherenceController::new(CoherenceProtocol::MESI, 4);

// Handle memory operations
let data = controller.handle_read_request(0, 0x1000)?;
controller.handle_write_request(0, 0x1000, vec![1, 2, 3, 4])?;

// Get statistics
let stats = controller.get_stats();
```

## Best Practices

### Performance Optimization

1. **Choose appropriate topology**: Bus for ≤8 cores, mesh for larger systems
2. **Optimize memory access patterns**: Minimize false sharing
3. **Use appropriate coherence protocol**: MESI for most applications
4. **Balance workloads**: Use load-balanced scheduling for varying workloads
5. **Minimize communication**: Keep related data on same core when possible

### Debugging Guidelines

1. **Start with single core**: Debug logic before adding parallelism
2. **Use visualization**: Monitor coherence and communication patterns
3. **Check synchronization**: Verify barriers and atomic operations
4. **Profile performance**: Identify bottlenecks and load imbalances
5. **Test different configurations**: Try various topologies and protocols

### Common Pitfalls

1. **Race conditions**: Use proper synchronization
2. **Deadlocks**: Avoid circular dependencies
3. **False sharing**: Align data structures properly
4. **Load imbalance**: Monitor core utilization
5. **Excessive communication**: Minimize inter-core dependencies

## Examples

### Parallel Matrix Multiplication

```assembly
# Core 0: Process rows 0-1 of result matrix
# Core 1: Process rows 2-3 of result matrix
# Shared memory layout:
# 0x1000: Matrix A (4x4)
# 0x1040: Matrix B (4x4)  
# 0x1080: Result matrix (4x4)
# 0x10C0: Synchronization barrier

.text
.globl parallel_matmul
parallel_matmul:
    # Each core computes assigned rows
    # Implementation details...
    jr $ra
```

### Producer-Consumer with Multiple Producers

```assembly
# Multiple producers, single consumer
# Shared circular buffer with atomic operations

.text
.globl producer
producer:
    # Atomically increment buffer head
    # Write data to buffer
    # Signal consumer
    jr $ra

.text  
.globl consumer
consumer:
    # Check for available data
    # Atomically increment buffer tail
    # Process data
    jr $ra
```

## See Also

- [Getting Started Guide](getting-started.md)
- [Architecture Guide](architecture.md) 
- [Debugger Guide](debugger.md)
- [Web Interface Documentation](web-interface.md)
- [Visualization Documentation](visualization.md)