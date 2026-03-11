// Copyright (c) 2024 Mudit Bhargava
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
//

// main.rs
//
// This file contains the main entry point for the MIPS simulator.
// It provides a command-line interface for running the functional or timing
// simulator with a test program.

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use vmips_rust::elf_loader::ElfLoader;
use vmips_rust::functional_simulator::instructions::Instruction;
use vmips_rust::functional_simulator::memory::Memory;
use vmips_rust::functional_simulator::simulator::decode_instruction;
use vmips_rust::functional_simulator::simulator::Simulator as FunctionalSimulator;
use vmips_rust::timing_simulator::config::{BranchPredictorType, CacheConfig, PipelineConfig};
use vmips_rust::timing_simulator::pipeline::PipelineStageStatus;
use vmips_rust::timing_simulator::simulator::{ExecutionMode, Simulator as TimingSimulator};
use vmips_rust::utils::logger::{init_logging, LogLevel};

// Conditional imports for new features
#[cfg(feature = "debugger")]
use vmips_rust::debugger::InteractiveDebugger;
#[cfg(feature = "multicore")]
use vmips_rust::multicore::{MultiCoreConfig, MultiCoreManager};
#[cfg(feature = "web")]
use vmips_rust::web::WebServer;

#[derive(Parser)]
#[command(name = "vmips_rust")]
#[command(about = "A MIPS processor simulator written in Rust")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the functional simulator
    Functional {
        /// Input assembly or ELF file
        #[arg(short, long)]
        input: Option<PathBuf>,

        /// Memory size in bytes
        #[arg(short, long, default_value = "8192")]
        memory_size: usize,

        /// Log level (error, warn, info, debug)
        #[arg(short, long, default_value = "info")]
        log_level: String,

        /// Output log file path (requires --log)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Enable file logging
        #[arg(long)]
        log: bool,

        /// Load as ELF binary instead of raw assembly
        #[arg(long)]
        elf: bool,

        /// Enable interactive debugger
        #[cfg(feature = "debugger")]
        #[arg(long)]
        debug: bool,
    },
    /// Run the timing simulator
    Timing {
        /// Input assembly or ELF file
        #[arg(short, long)]
        input: Option<PathBuf>,

        /// Memory size in bytes
        #[arg(short, long, default_value = "8192")]
        memory_size: usize,

        /// Log level (error, warn, info, debug)
        #[arg(short, long, default_value = "info")]
        log_level: String,

        /// Output log file path (requires --log)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Enable file logging
        #[arg(long)]
        log: bool,

        /// Enable pipeline visualization
        #[arg(short, long)]
        visualize: bool,

        /// Maximum cycles to simulate
        #[arg(long, default_value = "1000")]
        max_cycles: usize,

        /// Load as ELF binary instead of raw assembly
        #[arg(long)]
        elf: bool,

        /// Enable interactive debugger
        #[cfg(feature = "debugger")]
        #[arg(long)]
        debug: bool,
    },
    /// Start web interface (requires web feature)
    #[cfg(feature = "web")]
    Web {
        /// Web server port
        #[arg(short, long, default_value = "8080")]
        port: u16,

        /// Web server host
        #[arg(long, default_value = "127.0.0.1")]
        host: String,

        /// Log level (error, warn, info, debug)
        #[arg(short, long, default_value = "info")]
        log_level: String,
    },
    /// Run multi-core simulation (requires multicore feature)
    #[cfg(feature = "multicore")]
    MultiCore {
        /// Number of cores
        #[arg(short, long, default_value = "2")]
        cores: usize,

        /// Input assembly or ELF file
        #[arg(short, long)]
        input: Option<PathBuf>,

        /// Memory size in bytes
        #[arg(short, long, default_value = "8192")]
        memory_size: usize,

        /// Log level (error, warn, info, debug)
        #[arg(short, long, default_value = "info")]
        log_level: String,

        /// Maximum cycles to simulate
        #[arg(long, default_value = "1000")]
        max_cycles: usize,

        /// Load as ELF binary instead of raw assembly
        #[arg(long)]
        elf: bool,

        /// Enable visualization
        #[arg(short, long)]
        visualize: bool,
    },
}

// Helper function to load data into memory
fn load_test_data(memory: &mut Memory) {
    // Store some test values in memory using the initialization method
    memory.write_word_init(0x1000, 10);
    memory.write_word_init(0x1004, 20);
    memory.write_word_init(0x1008, 30);
    memory.write_word_init(0x100C, 40);

    println!("Test data loaded into memory at addresses 0x1000-0x100C");
}

// Helper function to load program from file or create test program
fn load_program(
    input_file: Option<&PathBuf>,
    is_elf: bool,
) -> Result<(Vec<u8>, Option<u32>), Box<dyn std::error::Error>> {
    if let Some(file_path) = input_file {
        if is_elf {
            // Load ELF binary
            let elf_loader = ElfLoader::load_file(file_path)?;
            let entry_point = elf_loader.entry_point();

            // For ELF files, we'll return empty program data since the loader
            // will handle loading into memory directly
            Ok((Vec::new(), Some(entry_point)))
        } else {
            // Load raw binary or assembly file
            use std::fs;
            let data = fs::read(file_path)?;
            Ok((data, None))
        }
    } else {
        // Create default test program
        Ok((create_test_program(), None))
    }
}

// Helper function to create a simple test program
fn create_test_program() -> Vec<u8> {
    // Create program as u32 values
    let program_words = vec![
        0x8C021000u32, // lw $2, 0x1000($0)     - Load from 0x1000 (value 10)
        0x8C031004u32, // lw $3, 0x1004($0)     - Load from 0x1004 (value 20)
        0x00431020u32, // add $2, $2, $3        - Add values (10+20=30)
        0xAC021008u32, // sw $2, 0x1008($0)     - Store at 0x1008
        // Multiplication
        0x8C021000u32, // lw $2, 0x1000($0)     - Load again from 0x1000 (value 10)
        0x8C031004u32, // lw $3, 0x1004($0)     - Load again from 0x1004 (value 20)
        0x00430018u32, // mult $2, $3           - Multiply (10*20=200)
        0x00001012u32, // mflo $2               - Get multiplication result
        0xAC02100Cu32, // sw $2, 0x100C($0)     - Store result at 0x100C
        // Explicit termination - multiple NOPs
        0x00000000u32, // nop
        0x00000000u32, // nop
        0x00000000u32, // nop
        0x00000000u32, // nop
        0x00000000u32, // nop
    ];

    // Convert to bytes with explicit endianness
    let mut program_bytes = Vec::with_capacity(program_words.len() * 4);
    for &word in &program_words {
        program_bytes.extend_from_slice(&word.to_le_bytes());
    }

    program_bytes
}

// Helper function to display memory contents
fn display_memory_values(memory: &Memory) {
    println!("\nMemory Contents:");
    println!("Address 0x1000: {:?}", memory.read_word(0x1000));
    println!("Address 0x1004: {:?}", memory.read_word(0x1004));
    println!("Address 0x1008: {:?}", memory.read_word(0x1008));
    println!("Address 0x100C: {:?}", memory.read_word(0x100C));
    println!("Address 0x1010: {:?}", memory.read_word(0x1010));
}

// Run the functional simulator with the given program
fn run_functional_simulator(
    program: &[u8],
    memory_size: usize,
    _entry_point: Option<u32>,
    input_file: Option<&PathBuf>,
    is_elf: bool,
    #[cfg(feature = "debugger")] enable_debug: bool,
) {
    let mut simulator = FunctionalSimulator::new(memory_size);

    #[cfg(feature = "debugger")]
    let mut debugger = if enable_debug {
        Some(InteractiveDebugger::new())
    } else {
        None
    };

    // Handle ELF loading or regular program loading
    if is_elf {
        if let Some(file_path) = input_file {
            // Load ELF file directly into memory
            match ElfLoader::load_file(file_path) {
                Ok(elf_loader) => {
                    if let Err(e) = elf_loader.load_into_memory(&mut simulator.memory) {
                        eprintln!("Failed to load ELF into memory: {:?}", e);
                        return;
                    }
                    println!("ELF binary loaded successfully");
                    let segments = elf_loader.get_segments();
                    for (vaddr, size, flags) in segments {
                        println!(
                            "  Segment: 0x{:08X} - 0x{:08X} (flags: 0x{:X})",
                            vaddr,
                            vaddr + size,
                            flags
                        );
                    }
                },
                Err(e) => {
                    eprintln!("Failed to load ELF file: {:?}", e);
                    return;
                },
            }
        }
    } else {
        // First clear and then initialize memory with test data
        load_test_data(&mut simulator.memory);

        // Debug the program bytes
        println!("Loading program of size {} bytes", program.len());
        if program.len() >= 4 {
            let first_instruction =
                u32::from_le_bytes([program[0], program[1], program[2], program[3]]);
            println!("First instruction: 0x{:08X}", first_instruction);
        }

        // Dump all program instructions for debugging
        println!("Program instructions:");
        for i in (0..program.len()).step_by(4) {
            if i + 3 < program.len() {
                let instruction = u32::from_le_bytes([
                    program[i],
                    program[i + 1],
                    program[i + 2],
                    program[i + 3],
                ]);
                println!("  0x{:04X}: 0x{:08X}", i, instruction);
            }
        }

        // Load program into simulator using write_word_init to bypass permissions
        for i in (0..program.len()).step_by(4) {
            if i + 3 < program.len() {
                let instruction = u32::from_le_bytes([
                    program[i],
                    program[i + 1],
                    program[i + 2],
                    program[i + 3],
                ]);
                simulator.memory.write_word_init(i, instruction);
            }
        }
    }

    println!(
        "Program loaded. PC: 0x{:08X}, SP: 0x{:08X}",
        0,
        simulator.registers.read(29)
    ); // Using 0 as placeholder since pc is private

    // Verify memory values before running
    println!("\nVerifying memory values before execution:");
    println!("Address 0x1000: {:?}", simulator.memory.read_word(0x1000));
    println!("Address 0x1004: {:?}", simulator.memory.read_word(0x1004));
    println!(
        "First instruction at 0x0000: {:?}",
        simulator.memory.read_word(0)
    );

    println!("Running functional simulator...");

    #[cfg(feature = "debugger")]
    if let Some(ref mut debug) = debugger {
        println!("Interactive debugger enabled. Use 'help' for commands.");
        if let Err(e) = debug.start_session() {
            eprintln!("Failed to start debug session: {}", e);
        } else {
            // Simple command loop for basic debugging
            use std::io::{self, Write};
            use vmips_rust::debugger::DebugCommand;

            loop {
                print!("(vmips-debug) ");
                io::stdout().flush().unwrap();

                let mut input = String::new();
                if io::stdin().read_line(&mut input).is_ok() {
                    let input = input.trim();
                    if input.is_empty() {
                        continue;
                    }

                    let command = match input {
                        "help" | "h" => DebugCommand::ShowHelp,
                        "quit" | "q" => DebugCommand::Quit,
                        "continue" | "c" => DebugCommand::Continue,
                        "step" | "s" => DebugCommand::Step { count: Some(1) },
                        "registers" | "r" => DebugCommand::InspectRegisters,
                        _ if input.starts_with("break ") => {
                            if let Ok(addr) = u32::from_str_radix(&input[6..], 16) {
                                DebugCommand::SetBreakpoint { address: addr }
                            } else {
                                println!("Invalid address format. Use hex format (e.g., 1000)");
                                continue;
                            }
                        },
                        _ => {
                            println!(
                                "Unknown command: {}. Type 'help' for available commands.",
                                input
                            );
                            continue;
                        },
                    };

                    let result = debug.execute_command(command);
                    match result {
                        vmips_rust::debugger::CommandResult::Success(msg) => {
                            if !msg.is_empty() {
                                println!("{}", msg);
                            }
                            if input == "quit"
                                || input == "q"
                                || input == "continue"
                                || input == "c"
                            {
                                break;
                            }
                        },
                        vmips_rust::debugger::CommandResult::Error(err) => {
                            println!("Error: {}", err);
                        },
                        vmips_rust::debugger::CommandResult::NeedsInput(prompt) => {
                            println!("{}", prompt);
                        },
                        vmips_rust::debugger::CommandResult::StateChanged {
                            message,
                            new_state,
                        } => {
                            println!("{} (state: {})", message, new_state);
                        },
                        vmips_rust::debugger::CommandResult::DataOutput { data_type, content } => {
                            println!("[{}]\n{}", data_type, content);
                        },
                    }
                } else {
                    break;
                }
            }
        }
    } else {
        // Run the functional simulator
        simulator.run();
    }

    #[cfg(not(feature = "debugger"))]
    {
        // Run the functional simulator
        simulator.run();
    }

    // Display final state
    println!("\nSimulation completed.");
    println!("Final register values:");
    for i in 0..8 {
        print!("${}: {}\t", i, simulator.registers.read(i));
        if i % 4 == 3 {
            println!();
        }
    }

    // Display memory contents
    display_memory_values(&simulator.memory);
}

// Run the timing simulator with the given program and options
fn run_timing_simulator_with_options(
    program: &[u8],
    memory_size: usize,
    visualize: bool,
    max_cycles: usize,
    entry_point: Option<u32>,
    input_file: Option<&PathBuf>,
    is_elf: bool,
    #[cfg(feature = "debugger")] enable_debug: bool,
) {
    // Create pipeline configuration with builder pattern
    let pipeline_config = PipelineConfig::new(5)
        .with_latencies(vec![1, 1, 1, 1, 1])
        .with_forwarding(true)
        .with_branch_prediction(true, BranchPredictorType::TwoBit)
        .with_superscalar(1);

    // Fix the CacheConfig initializations
    let instr_cache_config = CacheConfig::new(32768, 4, 64);

    let data_cache_config = CacheConfig::new(32768, 4, 64);

    // Create and initialize the timing simulator
    let mut simulator = TimingSimulator::new(
        pipeline_config,
        instr_cache_config,
        data_cache_config,
        memory_size,
    );

    #[cfg(feature = "debugger")]
    let mut debugger = if enable_debug {
        Some(InteractiveDebugger::new())
    } else {
        None
    };

    // Enable visualization based on CLI flag
    simulator.enable_visualization(visualize);

    if visualize {
        // Configure visualization options
        simulator.configure_visualization(true, true);

        // Set visualization format - use Text format for standard output
        use vmips_rust::timing_simulator::visualization::OutputFormat;
        simulator.set_visualization_format(OutputFormat::Text);
    }

    // Handle ELF loading or regular program loading
    if is_elf {
        if let Some(file_path) = input_file {
            // Load ELF file directly into memory
            match ElfLoader::load_file(file_path) {
                Ok(elf_loader) => {
                    if let Err(e) = elf_loader.load_into_memory(&mut simulator.memory) {
                        eprintln!("Failed to load ELF into memory: {:?}", e);
                        return;
                    }
                    println!("ELF binary loaded successfully");
                    if let Some(entry) = entry_point {
                        simulator.pc = entry;
                        println!("Entry point set to: 0x{:08X}", entry);
                    }
                },
                Err(e) => {
                    eprintln!("Failed to load ELF file: {:?}", e);
                    return;
                },
            }
        }
    } else {
        // Initialize memory with test data
        load_test_data(&mut simulator.memory);

        // Load the program correctly
        println!("Loading program of size {} bytes", program.len());

        // Print program instructions for debugging
        println!("Program instructions:");
        for i in (0..program.len()).step_by(4) {
            if i + 3 < program.len() {
                let instruction = u32::from_le_bytes([
                    program[i],
                    program[i + 1],
                    program[i + 2],
                    program[i + 3],
                ]);
                println!("  0x{:04X}: 0x{:08X}", i, instruction);
            }
        }

        // Copy the program bytes to the beginning of memory using init method
        for i in (0..program.len()).step_by(4) {
            if i + 3 < program.len() {
                let instruction = u32::from_le_bytes([
                    program[i],
                    program[i + 1],
                    program[i + 2],
                    program[i + 3],
                ]);
                simulator.memory.write_word_init(i, instruction);
            }
        }
    }

    // Verify memory values
    println!("\nVerifying memory values before execution:");
    println!("Address 0x1000: {:?}", simulator.memory.read_word(0x1000));
    println!("Address 0x0000: {:?}", simulator.memory.read_word(0));

    println!("Running timing simulator...");

    #[cfg(feature = "debugger")]
    if let Some(ref mut debug) = debugger {
        println!("Interactive debugger enabled. Use 'help' for commands.");
        println!(
            "Note: Debugger integration with timing simulator provides limited functionality."
        );
        if let Err(e) = debug.start_session() {
            eprintln!("Failed to start debug session: {}", e);
        }
    }

    // Use the provided max_cycles parameter
    let mut cycle_count = 0;

    // Start execution at PC = 0
    simulator.pc = 0;

    println!("Starting execution at PC: 0x{:08X}", simulator.pc);

    // Manual execution loop
    while cycle_count < max_cycles {
        cycle_count += 1;

        // Visualize the pipeline state if enabled
        if visualize && (cycle_count <= 5 || cycle_count % 10 == 0) {
            if let Some(visualization) = &simulator.visualization {
                if let ExecutionMode::InOrder(ref pipeline) = simulator.execution_mode {
                    println!(
                        "{}",
                        visualization.visualize_pipeline(pipeline, cycle_count)
                    );
                }
            }
        }

        // Print current state every 10 cycles
        if cycle_count % 10 == 0 || cycle_count < 5 {
            println!("Cycle {}, PC: 0x{:08X}", cycle_count, simulator.pc);
        }

        // Directly fetch instruction from memory
        let instr_word = match simulator.memory.read_word(simulator.pc as usize) {
            Some(word) => word,
            None => {
                println!("Memory read error at PC: 0x{:08X}", simulator.pc);
                break;
            },
        };

        // If we hit a NOP after executing a few instructions, terminate
        if instr_word == 0 && cycle_count > 5 {
            println!(
                "Reached NOP instruction at PC: 0x{:08X}, terminating",
                simulator.pc
            );
            break;
        }

        // Decode instruction
        let instruction = decode_instruction(instr_word);

        // Update pipeline stages for visualization
        if let ExecutionMode::InOrder(ref mut pipeline) = simulator.execution_mode {
            // Simulate pipeline stages by moving instructions through the pipeline
            // Move instructions from right to left (WB -> MEM -> EX -> ID -> IF)
            for i in (1..pipeline.stages.len()).rev() {
                if let Some(prev_instr) = pipeline.stages[i - 1].instruction.clone() {
                    pipeline.stages[i].instruction = Some(prev_instr);
                    pipeline.stages[i].pc = pipeline.stages[i - 1].pc;
                    pipeline.stages[i].status = PipelineStageStatus::Busy;
                }
            }

            // Add new instruction to fetch stage
            pipeline.stages[0].instruction = Some(instruction.clone());
            pipeline.stages[0].pc = simulator.pc;
            pipeline.stages[0].status = PipelineStageStatus::Busy;
        }

        // Print the instruction being executed
        if cycle_count < 20 {
            println!(
                "Executing 0x{:08X} at PC: 0x{:08X}",
                instr_word, simulator.pc
            );
        }

        // Execute instruction manually
        match instruction {
            Instruction::Add { rd, rs, rt } => {
                let rs_value = simulator.registers.read(rs);
                let rt_value = simulator.registers.read(rt);
                let result = rs_value.wrapping_add(rt_value);
                simulator.registers.write(rd, result);
                println!("  ADD ${} = ${} + ${} = {}", rd, rs, rt, result);
            },
            Instruction::Lw { rt, base, offset } => {
                let base_value = simulator.registers.read(base);
                let address = base_value.wrapping_add(offset as u32);
                match simulator.memory.read_word(address as usize) {
                    Some(value) => {
                        simulator.registers.write(rt, value);
                        println!("  LW ${} = mem[{} + {}] = {}", rt, base, offset, value);
                    },
                    None => {
                        println!("Memory read error at address 0x{:08X}", address);
                        break;
                    },
                }
            },
            Instruction::Sw { rt, base, offset } => {
                let base_value = simulator.registers.read(base);
                let address = base_value.wrapping_add(offset as u32);
                let value = simulator.registers.read(rt);
                if simulator.memory.write_word(address as usize, value) {
                    println!("  SW mem[{} + {}] = ${} = {}", base, offset, rt, value);
                } else {
                    println!("Memory write error at address 0x{:08X}", address);
                    break;
                }
            },
            Instruction::Mult { rs, rt } => {
                let rs_value = simulator.registers.read(rs);
                let rt_value = simulator.registers.read(rt);
                let result = rs_value.wrapping_mul(rt_value);

                // Ensure we have space for LO register
                if simulator.registers.data.len() <= 32 {
                    simulator.registers.data.resize(33, 0);
                }
                simulator.registers.data[32] = result;
                println!("  MULT LO = ${} * ${} = {}", rs, rt, result);
            },
            Instruction::Mflo { rd } => {
                let lo_value = if simulator.registers.data.len() > 32 {
                    simulator.registers.data[32]
                } else {
                    0
                };
                simulator.registers.write(rd, lo_value);
                println!("  MFLO ${} = LO = {}", rd, lo_value);
            },
            Instruction::Beq { rs, rt, offset } => {
                let rs_value = simulator.registers.read(rs);
                let rt_value = simulator.registers.read(rt);
                if rs_value == rt_value {
                    let new_pc = simulator.pc.wrapping_add((offset as u32) << 2);
                    println!("  BEQ ${} == ${}, jumping to 0x{:08X}", rs, rt, new_pc);
                    simulator.pc = new_pc;
                    continue; // Skip PC increment
                } else {
                    println!("  BEQ ${} != ${}, not taken", rs, rt);
                }
            },
            Instruction::Bne { rs, rt, offset } => {
                let rs_value = simulator.registers.read(rs);
                let rt_value = simulator.registers.read(rt);
                if rs_value != rt_value {
                    let new_pc = simulator.pc.wrapping_add((offset as u32) << 2);
                    println!("  BNE ${} != ${}, jumping to 0x{:08X}", rs, rt, new_pc);
                    simulator.pc = new_pc;
                    continue; // Skip PC increment
                } else {
                    println!("  BNE ${} == ${}, not taken", rs, rt);
                }
            },
            Instruction::J { target } => {
                let new_pc = (simulator.pc & 0xF0000000) | (target << 2);
                println!("  J jumping to 0x{:08X}", new_pc);
                simulator.pc = new_pc;
                continue; // Skip PC increment
            },
            Instruction::Jr { rs } => {
                let new_pc = simulator.registers.read(rs);
                println!("  JR ${} jumping to 0x{:08X}", rs, new_pc);
                simulator.pc = new_pc;
                continue; // Skip PC increment
            },
            Instruction::InvalidInstruction => {
                println!(
                    "Invalid instruction 0x{:08X} at PC: 0x{:08X}",
                    instr_word, simulator.pc
                );
                break;
            },
            _ => {
                // Instead of trying to print the Instruction which doesn't implement Debug
                println!("  Unhandled instruction type at PC: 0x{:08X}", simulator.pc);
            },
        }

        // Increment PC to next instruction
        simulator.pc += 4;
    }

    if cycle_count >= max_cycles {
        println!(
            "Reached maximum cycle count ({}). Ending simulation.",
            max_cycles
        );
    }

    println!(
        "Simulation complete after {} cycles. Final PC: 0x{:08X}",
        cycle_count, simulator.pc
    );

    // Display final state
    println!("\nSimulation completed.");
    println!("Final register values:");
    for i in 0..8 {
        print!("${}: {}\t", i, simulator.registers.read(i));
        if i % 4 == 3 {
            println!();
        }
    }

    // Display memory contents
    display_memory_values(&simulator.memory);
}

// Start web server for browser-based interface
#[cfg(feature = "web")]
fn start_web_server(host: &str, port: u16) {
    println!("Starting web server at http://{}:{}", host, port);

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let web_server = WebServer::new(host.to_string(), port);
        match web_server.start().await {
            Ok(_) => println!("Web server started successfully"),
            Err(e) => eprintln!("Failed to start web server: {}", e),
        }
    });
}

// Run multi-core simulation
#[cfg(feature = "multicore")]
fn run_multicore_simulation(
    num_cores: usize,
    program: &[u8],
    memory_size: usize,
    max_cycles: usize,
    visualize: bool,
) {
    println!("Starting multi-core simulation with {} cores", num_cores);

    let config = MultiCoreConfig {
        num_cores,
        shared_memory_size: memory_size,
        ..MultiCoreConfig::default()
    };

    match MultiCoreManager::new(config) {
        Ok(mut manager) => {
            // Load program into first core only (simplified)
            let mut instructions = Vec::new();
            for chunk in program.chunks(4) {
                if chunk.len() == 4 {
                    let instruction = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                    instructions.push(instruction);
                }
            }

            if let Err(e) = manager.load_program(0, &instructions) {
                eprintln!("Failed to load program into core 0: {}", e);
                return;
            }

            // Start simulation
            if let Err(e) = manager.start_simulation() {
                eprintln!("Failed to start multi-core simulation: {}", e);
                return;
            }

            // Run simulation
            let mut cycle = 0;
            while cycle < max_cycles {
                match manager.execute_cycle() {
                    Ok(should_continue) => {
                        if !should_continue {
                            break;
                        }
                    },
                    Err(e) => {
                        eprintln!("Simulation error at cycle {}: {}", cycle, e);
                        break;
                    },
                }

                cycle += 1;

                if visualize && (cycle % 100 == 0 || cycle < 10) {
                    let stats = manager.get_statistics();
                    println!(
                        "Cycle {}: {} instructions, {} total cycles",
                        cycle, stats.total_instructions, stats.total_cycles
                    );
                }
            }

            // Stop simulation and get results
            match manager.stop_simulation() {
                Ok(result) => {
                    println!("Multi-core simulation completed in {:?}", result.duration);
                    println!("Total instructions: {}", result.stats.total_instructions);
                    println!("Total cycles: {}", result.stats.total_cycles);
                    println!("Aggregate IPC: {:.2}", result.stats.aggregate_ipc);
                },
                Err(e) => eprintln!("Error stopping simulation: {}", e),
            }
        },
        Err(e) => eprintln!("Failed to create multi-core manager: {}", e),
    }
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Functional {
            input,
            memory_size,
            log_level,
            output,
            log,
            elf,
            #[cfg(feature = "debugger")]
            debug,
        } => {
            // Parse log level
            let parsed_log_level = match log_level.to_lowercase().as_str() {
                "error" => LogLevel::Error,
                "warn" | "warning" => LogLevel::Warning,
                "info" => LogLevel::Info,
                "debug" => LogLevel::Debug,
                _ => LogLevel::Info,
            };

            // Initialize logging: file logging only when --log is passed
            let log_file_path = if log {
                Some(
                    output
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_else(|| "vmips_rust.log".to_string()),
                )
            } else {
                None
            };

            init_logging(log_file_path.as_deref(), parsed_log_level);
            log::info!("Starting VMIPS Rust with functional simulator");

            // Load program from file or create test program
            match load_program(input.as_ref(), elf) {
                Ok((program, entry_point)) => {
                    run_functional_simulator(
                        &program,
                        memory_size,
                        entry_point,
                        input.as_ref(),
                        elf,
                        #[cfg(feature = "debugger")]
                        debug,
                    );
                },
                Err(e) => {
                    log::error!("Failed to load program: {}", e);
                    eprintln!("Failed to load program: {}", e);
                    return;
                },
            }

            if let Some(ref path) = log_file_path {
                println!("\nLog file written to: {}", path);
            }
        },
        Commands::Timing {
            input,
            memory_size,
            log_level,
            output,
            log,
            visualize,
            max_cycles,
            elf,
            #[cfg(feature = "debugger")]
            debug,
        } => {
            // Parse log level
            let parsed_log_level = match log_level.to_lowercase().as_str() {
                "error" => LogLevel::Error,
                "warn" | "warning" => LogLevel::Warning,
                "info" => LogLevel::Info,
                "debug" => LogLevel::Debug,
                _ => LogLevel::Info,
            };

            // Initialize logging: file logging only when --log is passed
            let log_file_path = if log {
                Some(
                    output
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_else(|| "vmips_rust.log".to_string()),
                )
            } else {
                None
            };

            init_logging(log_file_path.as_deref(), parsed_log_level);
            log::info!("Starting VMIPS Rust with timing simulator");

            // Load program from file or create test program
            match load_program(input.as_ref(), elf) {
                Ok((program, entry_point)) => {
                    run_timing_simulator_with_options(
                        &program,
                        memory_size,
                        visualize,
                        max_cycles,
                        entry_point,
                        input.as_ref(),
                        elf,
                        #[cfg(feature = "debugger")]
                        debug,
                    );
                },
                Err(e) => {
                    log::error!("Failed to load program: {}", e);
                    eprintln!("Failed to load program: {}", e);
                    return;
                },
            }

            if let Some(ref path) = log_file_path {
                println!("\nLog file written to: {}", path);
            }
        },

        #[cfg(feature = "web")]
        Commands::Web {
            port,
            host,
            log_level,
        } => {
            // Parse log level
            let parsed_log_level = match log_level.to_lowercase().as_str() {
                "error" => LogLevel::Error,
                "warn" | "warning" => LogLevel::Warning,
                "info" => LogLevel::Info,
                "debug" => LogLevel::Debug,
                _ => LogLevel::Info,
            };

            init_logging(Some("vmips_web.log"), parsed_log_level);
            log::info!("Starting VMIPS Web Interface");

            start_web_server(&host, port);
        },

        #[cfg(feature = "multicore")]
        Commands::MultiCore {
            cores,
            input,
            memory_size,
            log_level,
            max_cycles,
            elf,
            visualize,
        } => {
            // Parse log level
            let parsed_log_level = match log_level.to_lowercase().as_str() {
                "error" => LogLevel::Error,
                "warn" | "warning" => LogLevel::Warning,
                "info" => LogLevel::Info,
                "debug" => LogLevel::Debug,
                _ => LogLevel::Info,
            };

            init_logging(Some("vmips_multicore.log"), parsed_log_level);
            log::info!("Starting VMIPS Multi-Core Simulation");

            // Load program from file or create test program
            match load_program(input.as_ref(), elf) {
                Ok((program, _entry_point)) => {
                    run_multicore_simulation(cores, &program, memory_size, max_cycles, visualize);
                },
                Err(e) => {
                    eprintln!("Failed to load program: {}", e);
                    return;
                },
            }
        },
    }
}
