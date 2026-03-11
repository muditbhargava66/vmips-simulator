# 🔍 Interactive Debugger Guide

The VMIPS Simulator v0.3.0 includes a comprehensive interactive debugger that allows you to step through MIPS programs, set breakpoints, inspect state, and analyze performance in real-time.

## Quick Start

### Enable the Debugger

```bash
# Build with debugger feature
cargo build --features debugger

# Start functional simulator with debugger
cargo run --features debugger --bin vmips_rust functional --debug

# Start timing simulator with debugger
cargo run --features debugger --bin vmips_rust timing --debug --visualize
```

### Basic Debugging Session

```bash
# Start debugger
(vmips-debugger) help

# Set a breakpoint
(vmips-debugger) break 0x1000

# Run until breakpoint
(vmips-debugger) continue

# Examine registers
(vmips-debugger) info registers

# Single step
(vmips-debugger) step

# Continue execution
(vmips-debugger) continue
```

## Features

### 🎯 Breakpoint Management

#### Setting Breakpoints
```bash
# Set unconditional breakpoint
break 0x1000

# Set conditional breakpoint (register value)
break 0x1004 if $t0 == 42

# Set conditional breakpoint (memory value)
break 0x1008 if mem[0x2000] == 0xDEADBEEF

# Set temporary breakpoint (auto-removed after hit)
tbreak 0x100C

# List all breakpoints
info breakpoints

# Enable/disable breakpoint
enable 1
disable 1

# Remove breakpoint
delete 1
```

#### Watchpoints
```bash
# Watch register changes
watch $t0

# Watch memory location changes
watch mem[0x1000]

# Watch memory range
watch mem[0x1000:0x1100]

# List watchpoints
info watchpoints

# Remove watchpoint
delete watch 1
```

### 🚶 Step Control

```bash
# Single step (step into functions)
step

# Step over (don't enter functions)
next

# Step out (finish current function)
finish

# Continue execution
continue

# Run until specific address
until 0x2000
```

#### Auto-Stepping
```bash
# Enable auto-stepping (100ms intervals)
auto-step on 100

# Set maximum auto-steps
auto-step max 1000

# Disable auto-stepping
auto-step off
```

### 🔍 State Inspection

#### Register Inspection
```bash
# Show all registers
info registers

# Show specific register
print $t0

# Show register in different formats
print/x $t0    # hexadecimal
print/d $t0    # decimal
print/b $t0    # binary

# Show floating-point registers
info float-registers
```

#### Memory Inspection
```bash
# Examine memory at address
examine 0x1000

# Examine memory range
examine 0x1000:0x1100

# Different display formats
examine/x 0x1000   # hexadecimal
examine/d 0x1000   # decimal
examine/i 0x1000   # instruction disassembly
examine/s 0x1000   # string

# Examine with specific size
examine/4 0x1000   # 4 bytes
examine/w 0x1000   # word (4 bytes)
examine/h 0x1000   # halfword (2 bytes)
examine/b 0x1000   # byte (1 byte)
```

#### Pipeline and Cache Inspection
```bash
# Show pipeline state (timing simulator only)
info pipeline

# Show cache state
info cache

# Show performance counters
info performance

# Show call stack
info stack
```

### 📊 Performance Analysis

```bash
# Reset performance counters
reset counters

# Show detailed performance statistics
performance

# Show cache statistics
cache-stats

# Show branch prediction statistics
branch-stats

# Profile instruction execution
profile on
# ... run some code ...
profile report
```

## Advanced Features

### 🎛️ Debugger Configuration

```bash
# Set output format
set output-format text|json|xml

# Enable/disable features
set auto-print on|off
set step-mode into|over|out

# Set display preferences
set radix 16          # default number base
set print-address on  # show addresses in output
```

### 🔧 Scripting and Automation

#### Command Files
```bash
# Execute commands from file
source debug-script.txt

# Log session to file
log session.log

# Stop logging
log off
```

#### Example Debug Script (`debug-script.txt`):
```bash
# Set up debugging environment
break main
break 0x1000
watch $t0
continue
step 10
info registers
examine 0x1000:0x1020
performance
quit
```

### 🔗 Multi-Core Debugging

When using the multi-core simulator:

```bash
# Select target core for debugging
core 0
core 1

# Show all core states
info cores

# Set core-specific breakpoints
core 0 break 0x1000
core 1 break 0x2000

# Synchronize cores
sync-cores

# Show inter-core communication
info messages
```

## API Integration

### Programmatic Control

The debugger provides a programmatic interface for integration:

```rust
use vmips_rust::debugger::InteractiveDebugger;

let mut debugger = InteractiveDebugger::new();

// Attach to simulator
debugger.attach_simulator(&mut simulator);

// Set breakpoints programmatically
debugger.set_breakpoint(0x1000)?;
debugger.set_conditional_breakpoint(0x1004, condition)?;

// Control execution
debugger.step()?;
debugger.continue_execution()?;

// Inspect state
let registers = debugger.get_register_state()?;
let memory = debugger.get_memory_range(0x1000, 0x1100)?;
```

### Web Interface Integration

When using the web interface, the debugger can be controlled via REST API:

```bash
# Set breakpoint via REST API
curl -X POST http://localhost:8080/api/v1/debugger/breakpoints \
  -H "Content-Type: application/json" \
  -d '{"address": "0x1000", "condition": null}'

# Step execution
curl -X POST http://localhost:8080/api/v1/debugger/step

# Get current state
curl http://localhost:8080/api/v1/debugger/state
```

## Troubleshooting

### Common Issues

1. **Debugger not available**: Ensure you built with `--features debugger`
2. **Breakpoint not hit**: Check if address is correct and program execution reaches it
3. **Cannot inspect state**: Ensure simulator is attached and running
4. **Performance issues**: Disable unnecessary features for faster debugging

### Debug Information

```bash
# Show debugger version and features
version

# Show debugger status
status

# Show help for specific command
help <command>

# Enable verbose debugging
set verbose on
```

## Examples

### Example 1: Basic Program Debugging

```bash
# Load and debug a simple program
(vmips-debugger) break main
(vmips-debugger) continue
(vmips-debugger) step 5
(vmips-debugger) info registers
(vmips-debugger) examine/i $pc
```

### Example 2: Memory Corruption Detection

```bash
# Watch for unexpected memory changes
(vmips-debugger) watch mem[0x1000]
(vmips-debugger) continue
# Debugger will stop when memory at 0x1000 changes
(vmips-debugger) examine 0x1000
(vmips-debugger) where
```

### Example 3: Performance Analysis

```bash
# Profile a loop
(vmips-debugger) break loop_start
(vmips-debugger) continue
(vmips-debugger) reset counters
(vmips-debugger) break loop_end
(vmips-debugger) continue
(vmips-debugger) performance
```

## Best Practices

1. **Use temporary breakpoints** for one-time stops
2. **Set watchpoints** for debugging memory corruption
3. **Use conditional breakpoints** to stop only when specific conditions are met
4. **Profile performance** to identify bottlenecks
5. **Save debug sessions** to files for reproducibility
6. **Use scripting** for automated debugging workflows

## See Also

- [Getting Started Guide](getting-started.md)
- [Architecture Guide](architecture.md)
- [Web Interface Documentation](web-interface.md)
- [Multi-Core Guide](multicore.md)