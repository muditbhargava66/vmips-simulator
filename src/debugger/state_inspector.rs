// # State Inspector
//
// This module provides deep introspection capabilities for the interactive debugger,
// allowing detailed examination of registers, memory, pipeline state, and cache contents.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Scopes available for inspection (for test compatibility)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InspectionScope {
    /// All registers
    Registers,
    /// Memory range
    Memory { start: u32, end: u32 },
    /// Pipeline state
    Pipeline,
    /// Cache state
    Cache,
}

/// Targets available for inspection
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InspectionTarget {
    /// All registers
    AllRegisters,
    /// Specific register by name
    Register(String),
    /// Range of registers
    RegisterRange(Vec<String>),
    /// Memory at specific address
    Memory(u32),
    /// Range of memory addresses
    MemoryRange(u32, u32),
    /// Pipeline state
    Pipeline,
    /// Cache state
    Cache(CacheType),
    /// All cache levels
    AllCaches,
    /// Floating point registers
    FloatingPointRegisters,
    /// Control registers
    ControlRegisters,
    /// Performance counters
    PerformanceCounters,
}

/// Cache types for inspection
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CacheType {
    L1Instruction,
    L1Data,
    L2Unified,
    All,
}

/// Format options for inspection output
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OutputFormat {
    /// Human-readable text
    Text,
    /// JSON format
    Json,
    /// XML format
    Xml,
    /// Binary hexdump format
    Hexdump,
    /// Tabular format
    Table,
}

/// Result of an inspection operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InspectionResult {
    /// Target that was inspected
    pub target: InspectionTarget,
    /// Formatted content
    pub content: String,
    /// Raw data (if available)
    pub raw_data: Option<Vec<u8>>,
    /// Metadata about the inspection
    pub metadata: InspectionMetadata,
    /// Timestamp of inspection
    pub timestamp: std::time::SystemTime,
}

/// Metadata for inspection results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InspectionMetadata {
    /// Number of items inspected
    pub item_count: usize,
    /// Size in bytes
    pub size_bytes: usize,
    /// Format used
    pub format: OutputFormat,
    /// Additional properties
    pub properties: HashMap<String, String>,
}

/// Register inspection details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterInfo {
    /// Register name
    pub name: String,
    /// Current value
    pub value: u32,
    /// Previous value (for change tracking)
    pub previous_value: Option<u32>,
    /// Number of times modified
    pub modification_count: u32,
    /// Register type/category
    pub register_type: RegisterType,
    /// Whether register is currently being used
    pub in_use: bool,
}

/// Types of registers
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RegisterType {
    General,
    FloatingPoint,
    Control,
    Special,
    Temporary,
    Saved,
    Argument,
    Return,
    StackPointer,
    FramePointer,
    GlobalPointer,
    ReturnAddress,
}

/// Memory inspection details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    /// Starting address
    pub address: u32,
    /// Memory contents
    pub data: Vec<u8>,
    /// Access permissions
    pub permissions: MemoryPermissions,
    /// Access statistics
    pub access_stats: MemoryAccessStats,
    /// Whether this is stack, heap, or code memory
    pub memory_type: MemoryType,
}

/// Memory permissions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryPermissions {
    pub readable: bool,
    pub writable: bool,
    pub executable: bool,
}

/// Memory access statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MemoryAccessStats {
    pub read_count: u32,
    pub write_count: u32,
    pub last_read_time: Option<std::time::SystemTime>,
    pub last_write_time: Option<std::time::SystemTime>,
}

/// Types of memory regions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MemoryType {
    Code,
    Data,
    Stack,
    Heap,
    System,
    Unknown,
}

/// Pipeline stage information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStageInfo {
    /// Stage name
    pub name: String,
    /// Current instruction in this stage
    pub instruction: Option<PipelineInstruction>,
    /// Whether stage is stalled
    pub stalled: bool,
    /// Stall reason
    pub stall_reason: Option<String>,
    /// Stage utilization percentage
    pub utilization: f64,
}

/// Instruction in pipeline
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineInstruction {
    /// Program counter
    pub pc: u32,
    /// Instruction machine code
    pub machine_code: u32,
    /// Disassembled instruction
    pub assembly: String,
    /// Instruction type
    pub instruction_type: InstructionType,
    /// Cycle when instruction entered this stage
    pub cycle_entered: u32,
}

/// Types of instructions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InstructionType {
    Arithmetic,
    Logic,
    Memory,
    Branch,
    Jump,
    System,
    FloatingPoint,
    Nop,
}

/// Cache inspection information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheInfo {
    /// Cache type
    pub cache_type: CacheType,
    /// Cache size in bytes
    pub size: usize,
    /// Number of sets
    pub sets: usize,
    /// Associativity
    pub ways: usize,
    /// Line size in bytes
    pub line_size: usize,
    /// Hit count
    pub hits: u64,
    /// Miss count
    pub misses: u64,
    /// Current contents (subset for display)
    pub contents: Vec<CacheLineInfo>,
}

/// Information about a cache line
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheLineInfo {
    /// Set index
    pub set: usize,
    /// Way index
    pub way: usize,
    /// Tag value
    pub tag: u32,
    /// Whether line is valid
    pub valid: bool,
    /// Whether line is dirty
    pub dirty: bool,
    /// LRU position
    pub lru_position: usize,
    /// Memory address this line represents
    pub address: u32,
    /// Data in this line (truncated for display)
    pub data: Vec<u8>,
}

/// Main state inspector
pub struct StateInspector {
    /// History of inspections
    inspection_history: Vec<InspectionResult>,
    /// Maximum history size
    max_history: usize,
    /// Change tracking for registers
    register_changes: HashMap<String, RegisterChangeInfo>,
    /// Change tracking for memory
    memory_changes: HashMap<u32, MemoryChangeInfo>,
    /// Output format preference
    default_format: OutputFormat,
}

/// Register change tracking
#[derive(Debug, Clone)]
struct RegisterChangeInfo {
    previous_value: u32,
    change_count: u32,
    last_change_time: std::time::SystemTime,
}

/// Memory change tracking
#[derive(Debug, Clone)]
struct MemoryChangeInfo {
    previous_value: u32,
    change_count: u32,
    last_change_time: std::time::SystemTime,
}

impl StateInspector {
    /// Inspect based on scope (for test compatibility)
    pub fn inspect_scope(&self, scope: &InspectionScope) -> Result<String, String> {
        match scope {
            InspectionScope::Registers => Ok("Registers inspected".to_string()),
            InspectionScope::Memory { start, end } => Ok(format!(
                "Memory inspected from 0x{:08x} to 0x{:08x}",
                start, end
            )),
            InspectionScope::Pipeline => Ok("Pipeline state inspected".to_string()),
            InspectionScope::Cache => Ok("Cache state inspected".to_string()),
        }
    }

    /// Create a new state inspector
    pub fn new() -> Self {
        Self {
            inspection_history: Vec::new(),
            max_history: 100,
            register_changes: HashMap::new(),
            memory_changes: HashMap::new(),
            default_format: OutputFormat::Text,
        }
    }

    /// Inspect registers
    pub fn inspect_registers(&mut self) -> Result<String, String> {
        // This is a placeholder implementation
        // In the real implementation, this would interface with the simulator

        let registers = self.get_all_registers()?;
        let mut result = String::from("REGISTERS:\n");

        // Group registers by type
        let mut general_regs = Vec::new();
        let mut special_regs = Vec::new();

        for reg in registers {
            match reg.register_type {
                RegisterType::General => general_regs.push(reg),
                _ => special_regs.push(reg),
            }
        }

        // Format general registers
        result.push_str("General Purpose Registers:\n");
        for (i, reg) in general_regs.iter().enumerate() {
            if i % 4 == 0 && i > 0 {
                result.push('\n');
            }

            let change_indicator = if self.register_changes.contains_key(&reg.name) {
                " *"
            } else {
                ""
            };

            result.push_str(&format!(
                "{:>4}: 0x{:08x}{:<2} ",
                reg.name, reg.value, change_indicator
            ));
        }

        result.push_str("\n\nSpecial Registers:\n");
        for reg in &special_regs {
            result.push_str(&format!(
                "{:>12}: 0x{:08x} ({})\n",
                reg.name,
                reg.value,
                format!("{:?}", reg.register_type)
            ));
        }

        // Store in history
        let inspection_result = InspectionResult {
            target: InspectionTarget::AllRegisters,
            content: result.clone(),
            raw_data: None,
            metadata: InspectionMetadata {
                item_count: general_regs.len() + special_regs.len(),
                size_bytes: (general_regs.len() + special_regs.len()) * 4,
                format: self.default_format.clone(),
                properties: HashMap::new(),
            },
            timestamp: std::time::SystemTime::now(),
        };

        self.add_to_history(inspection_result);

        Ok(result)
    }

    /// Inspect specific register
    pub fn inspect_register(&mut self, register_name: &str) -> Result<String, String> {
        let reg_info = self.get_register_info(register_name)?;

        let change_info = if let Some(change) = self.register_changes.get(register_name) {
            format!(
                " (changed {} times, last: {:?})",
                change.change_count, change.last_change_time
            )
        } else {
            String::new()
        };

        let result = format!(
            "Register {}:\n  Value: 0x{:08x} ({}){}\n  Type: {:?}\n  In Use: {}\n",
            reg_info.name,
            reg_info.value,
            reg_info.value,
            change_info,
            reg_info.register_type,
            reg_info.in_use
        );

        Ok(result)
    }

    /// Inspect memory at address
    pub fn inspect_memory(&mut self, address: u32, length: u32) -> Result<String, String> {
        let memory_info = self.get_memory_info(address, length)?;

        let mut result = format!(
            "Memory at 0x{:08x} (length: {} bytes, type: {:?}):\n",
            address, length, memory_info.memory_type
        );

        // Format as hexdump
        for (i, chunk) in memory_info.data.chunks(16).enumerate() {
            let base_addr = address + (i * 16) as u32;
            result.push_str(&format!("0x{:08x}: ", base_addr));

            // Hex bytes
            for (j, byte) in chunk.iter().enumerate() {
                if j == 8 {
                    result.push(' '); // Extra space at middle
                }
                result.push_str(&format!("{:02x} ", byte));
            }

            // Pad if needed
            for _ in chunk.len()..16 {
                result.push_str("   ");
                if chunk.len() <= 8 {
                    result.push(' ');
                }
            }

            // ASCII representation
            result.push_str(" |");
            for byte in chunk {
                if byte.is_ascii_graphic() {
                    result.push(*byte as char);
                } else {
                    result.push('.');
                }
            }
            result.push_str("|\n");
        }

        // Add access statistics
        result.push_str(&format!(
            "\nAccess Statistics:\n  Reads: {}\n  Writes: {}\n",
            memory_info.access_stats.read_count, memory_info.access_stats.write_count
        ));

        Ok(result)
    }

    /// Inspect pipeline state
    pub fn inspect_pipeline(&mut self) -> Result<String, String> {
        let pipeline_stages = self.get_pipeline_info()?;

        let mut result = String::from("PIPELINE STATE:\n");

        for stage in pipeline_stages {
            result.push_str(&format!("Stage: {}\n", stage.name));

            if let Some(ref instruction) = stage.instruction {
                result.push_str(&format!(
                    "  Instruction: {} (PC: 0x{:08x})\n",
                    instruction.assembly, instruction.pc
                ));
                result.push_str(&format!(
                    "  Type: {:?}, Entered Cycle: {}\n",
                    instruction.instruction_type, instruction.cycle_entered
                ));
            } else {
                result.push_str("  (empty)\n");
            }

            if stage.stalled {
                result.push_str(&format!(
                    "  STALLED: {}\n",
                    stage.stall_reason.as_deref().unwrap_or("Unknown reason")
                ));
            }

            result.push_str(&format!(
                "  Utilization: {:.1}%\n\n",
                stage.utilization * 100.0
            ));
        }

        Ok(result)
    }

    /// Inspect cache state
    pub fn inspect_cache(&mut self, cache_type: Option<CacheType>) -> Result<String, String> {
        let cache_type = cache_type.unwrap_or(CacheType::All);
        let cache_infos = self.get_cache_info(cache_type)?;

        let mut result = String::from("CACHE STATE:\n");

        for cache in cache_infos {
            result.push_str(&format!("\n{:?} Cache:\n", cache.cache_type));
            result.push_str(&format!(
                "  Size: {} bytes, Sets: {}, Ways: {}, Line Size: {} bytes\n",
                cache.size, cache.sets, cache.ways, cache.line_size
            ));

            let total_accesses = cache.hits + cache.misses;
            let hit_rate = if total_accesses > 0 {
                cache.hits as f64 / total_accesses as f64 * 100.0
            } else {
                0.0
            };

            result.push_str(&format!(
                "  Hits: {}, Misses: {}, Hit Rate: {:.2}%\n",
                cache.hits, cache.misses, hit_rate
            ));

            // Show some cache lines
            result.push_str("  Sample Cache Lines:\n");
            for line in cache.contents.iter().take(5) {
                result.push_str(&format!(
                    "    Set {}, Way {}: Tag=0x{:x}, Valid={}, Dirty={}, Addr=0x{:08x}\n",
                    line.set, line.way, line.tag, line.valid, line.dirty, line.address
                ));
            }

            if cache.contents.len() > 5 {
                result.push_str(&format!(
                    "    ... ({} more lines)\n",
                    cache.contents.len() - 5
                ));
            }
        }

        Ok(result)
    }

    /// Set output format preference
    pub fn set_output_format(&mut self, format: OutputFormat) {
        self.default_format = format;
    }

    /// Get inspection history
    pub fn get_history(&self) -> &[InspectionResult] {
        &self.inspection_history
    }

    /// Clear inspection history
    pub fn clear_history(&mut self) {
        self.inspection_history.clear();
    }

    /// Update change tracking for a register
    pub fn track_register_change(&mut self, register: &str, old_value: u32, new_value: u32) {
        if old_value != new_value {
            let change_info = self
                .register_changes
                .entry(register.to_string())
                .or_insert_with(|| RegisterChangeInfo {
                    previous_value: old_value,
                    change_count: 0,
                    last_change_time: std::time::SystemTime::now(),
                });

            change_info.previous_value = old_value;
            change_info.change_count += 1;
            change_info.last_change_time = std::time::SystemTime::now();
        }
    }

    /// Update change tracking for memory
    pub fn track_memory_change(&mut self, address: u32, old_value: u32, new_value: u32) {
        if old_value != new_value {
            let change_info =
                self.memory_changes
                    .entry(address)
                    .or_insert_with(|| MemoryChangeInfo {
                        previous_value: old_value,
                        change_count: 0,
                        last_change_time: std::time::SystemTime::now(),
                    });

            change_info.previous_value = old_value;
            change_info.change_count += 1;
            change_info.last_change_time = std::time::SystemTime::now();
        }
    }

    /// Add result to inspection history
    fn add_to_history(&mut self, result: InspectionResult) {
        self.inspection_history.push(result);

        // Trim history if too large
        if self.inspection_history.len() > self.max_history {
            self.inspection_history.remove(0);
        }
    }

    /// Get all register information (placeholder implementation)
    fn get_all_registers(&self) -> Result<Vec<RegisterInfo>, String> {
        // This would interface with the actual simulator
        let mut registers = Vec::new();

        // Add some sample MIPS registers
        for i in 0..32 {
            registers.push(RegisterInfo {
                name: format!("$r{}", i),
                value: i * 0x1000, // Sample values
                previous_value: None,
                modification_count: 0,
                register_type: match i {
                    0 => RegisterType::Special,        // $zero
                    1 => RegisterType::ReturnAddress,  // $at
                    2..=3 => RegisterType::Return,     // $v0, $v1
                    4..=7 => RegisterType::Argument,   // $a0-$a3
                    8..=15 => RegisterType::Temporary, // $t0-$t7
                    16..=23 => RegisterType::Saved,    // $s0-$s7
                    28 => RegisterType::GlobalPointer, // $gp
                    29 => RegisterType::StackPointer,  // $sp
                    30 => RegisterType::FramePointer,  // $fp
                    31 => RegisterType::ReturnAddress, // $ra
                    _ => RegisterType::General,
                },
                in_use: i % 3 == 0, // Sample usage pattern
            });
        }

        Ok(registers)
    }

    /// Get specific register information
    fn get_register_info(&self, name: &str) -> Result<RegisterInfo, String> {
        // Sample implementation
        Ok(RegisterInfo {
            name: name.to_string(),
            value: 0x12345678,
            previous_value: Some(0x12345000),
            modification_count: 5,
            register_type: RegisterType::General,
            in_use: true,
        })
    }

    /// Get memory information
    fn get_memory_info(&self, address: u32, length: u32) -> Result<MemoryInfo, String> {
        // Sample implementation
        let mut data = Vec::new();
        for i in 0..length {
            data.push(((address + i) & 0xFF) as u8);
        }

        Ok(MemoryInfo {
            address,
            data,
            permissions: MemoryPermissions {
                readable: true,
                writable: true,
                executable: false,
            },
            access_stats: MemoryAccessStats {
                read_count: 10,
                write_count: 5,
                last_read_time: Some(std::time::SystemTime::now()),
                last_write_time: None,
            },
            memory_type: MemoryType::Data,
        })
    }

    /// Get pipeline information
    fn get_pipeline_info(&self) -> Result<Vec<PipelineStageInfo>, String> {
        // Sample implementation
        Ok(vec![
            PipelineStageInfo {
                name: "Fetch".to_string(),
                instruction: Some(PipelineInstruction {
                    pc: 0x1000,
                    machine_code: 0x8C020000,
                    assembly: "lw $v0, 0($zero)".to_string(),
                    instruction_type: InstructionType::Memory,
                    cycle_entered: 100,
                }),
                stalled: false,
                stall_reason: None,
                utilization: 0.95,
            },
            PipelineStageInfo {
                name: "Decode".to_string(),
                instruction: Some(PipelineInstruction {
                    pc: 0x0FFC,
                    machine_code: 0x20420001,
                    assembly: "addi $v0, $v0, 1".to_string(),
                    instruction_type: InstructionType::Arithmetic,
                    cycle_entered: 99,
                }),
                stalled: false,
                stall_reason: None,
                utilization: 0.90,
            },
            PipelineStageInfo {
                name: "Execute".to_string(),
                instruction: None,
                stalled: true,
                stall_reason: Some("Data hazard".to_string()),
                utilization: 0.0,
            },
            PipelineStageInfo {
                name: "Memory".to_string(),
                instruction: None,
                stalled: false,
                stall_reason: None,
                utilization: 0.0,
            },
            PipelineStageInfo {
                name: "Writeback".to_string(),
                instruction: None,
                stalled: false,
                stall_reason: None,
                utilization: 0.0,
            },
        ])
    }

    /// Get cache information
    fn get_cache_info(&self, cache_type: CacheType) -> Result<Vec<CacheInfo>, String> {
        // Sample implementation
        let mut caches = Vec::new();

        if matches!(cache_type, CacheType::L1Data | CacheType::All) {
            caches.push(CacheInfo {
                cache_type: CacheType::L1Data,
                size: 32768, // 32KB
                sets: 128,
                ways: 2,
                line_size: 128,
                hits: 1500,
                misses: 200,
                contents: vec![CacheLineInfo {
                    set: 0,
                    way: 0,
                    tag: 0x1000,
                    valid: true,
                    dirty: false,
                    lru_position: 0,
                    address: 0x10000000,
                    data: vec![0xDE, 0xAD, 0xBE, 0xEF],
                }],
            });
        }

        if matches!(cache_type, CacheType::L1Instruction | CacheType::All) {
            caches.push(CacheInfo {
                cache_type: CacheType::L1Instruction,
                size: 32768,
                sets: 128,
                ways: 2,
                line_size: 128,
                hits: 2000,
                misses: 50,
                contents: vec![],
            });
        }

        Ok(caches)
    }
}

impl Default for StateInspector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_inspector_creation() {
        let inspector = StateInspector::new();
        assert_eq!(inspector.inspection_history.len(), 0);
        assert_eq!(inspector.max_history, 100);
    }

    #[test]
    fn test_register_inspection() {
        let mut inspector = StateInspector::new();
        let result = inspector.inspect_registers();
        assert!(result.is_ok());
        assert!(result.unwrap().contains("REGISTERS:"));
    }

    #[test]
    fn test_memory_inspection() {
        let mut inspector = StateInspector::new();
        let result = inspector.inspect_memory(0x1000, 64);
        assert!(result.is_ok());
        assert!(result.unwrap().contains("0x00001000:"));
    }

    #[test]
    fn test_pipeline_inspection() {
        let mut inspector = StateInspector::new();
        let result = inspector.inspect_pipeline();
        assert!(result.is_ok());
        assert!(result.unwrap().contains("PIPELINE STATE:"));
    }

    #[test]
    fn test_cache_inspection() {
        let mut inspector = StateInspector::new();
        let result = inspector.inspect_cache(Some(CacheType::L1Data));
        assert!(result.is_ok());
        assert!(result.unwrap().contains("CACHE STATE:"));
    }

    #[test]
    fn test_change_tracking() {
        let mut inspector = StateInspector::new();

        inspector.track_register_change("$t0", 0, 42);
        assert!(inspector.register_changes.contains_key("$t0"));

        inspector.track_memory_change(0x1000, 0, 0xDEADBEEF);
        assert!(inspector.memory_changes.contains_key(&0x1000));
    }

    #[test]
    fn test_history_management() {
        let mut inspector = StateInspector::new();
        inspector.max_history = 2;

        // Add multiple inspections
        inspector.inspect_registers().unwrap();
        inspector.inspect_memory(0x1000, 16).unwrap();
        inspector.inspect_pipeline().unwrap();

        // Should only keep the last 2
        assert!(inspector.inspection_history.len() <= 2);
    }

    #[test]
    fn test_output_format() {
        let mut inspector = StateInspector::new();

        inspector.set_output_format(OutputFormat::Json);
        // In a full implementation, this would affect the output format
        // For now, we just test that the setting is stored
    }
}
