// Function Call Handler for Advanced Algorithm Support (v0.3.0)
//
// This module provides enhanced support for function calls using JAL/JALR instructions
// with automatic stack frame allocation and management.

use crate::errors::SimulatorError;
use std::collections::{HashMap, VecDeque};

/// Maximum call stack depth to prevent stack overflow
pub const MAX_CALL_STACK_DEPTH: usize = 128;

/// Default stack base address (top of memory space)
pub const DEFAULT_STACK_BASE: u32 = 0x7FFF_0000;

/// Default stack frame size in bytes
pub const DEFAULT_FRAME_SIZE: u32 = 64;

/// Information about a function call frame
#[derive(Debug, Clone)]
pub struct CallFrame {
    /// Address where the function call was made
    pub call_site: u32,
    /// Target function address
    pub function_address: u32,
    /// Return address (typically call_site + 4)
    pub return_address: u32,
    /// Stack pointer at function entry
    pub stack_pointer: u32,
    /// Frame pointer at function entry
    pub frame_pointer: u32,
    /// Function name if available
    pub function_name: Option<String>,
    /// Local variable allocation map
    pub local_variables: HashMap<String, LocalVariable>,
    /// Function parameters
    pub parameters: Vec<FunctionParameter>,
    /// Frame size in bytes
    pub frame_size: u32,
    /// Call timestamp for performance analysis
    pub call_time: u64,
}

/// Information about a local variable in a stack frame
#[derive(Debug, Clone)]
pub struct LocalVariable {
    /// Variable name
    pub name: String,
    /// Offset from frame pointer
    pub offset: i32,
    /// Variable size in bytes
    pub size: u32,
    /// Variable type (for debugging)
    pub var_type: VariableType,
}

/// Information about function parameters
#[derive(Debug, Clone)]
pub struct FunctionParameter {
    /// Parameter name
    pub name: String,
    /// Register used for parameter passing
    pub register: u32,
    /// Parameter type
    pub param_type: VariableType,
    /// Stack offset if passed on stack
    pub stack_offset: Option<i32>,
}

/// Types of variables for debugging and analysis
#[derive(Debug, Clone)]
pub enum VariableType {
    Integer,
    Float,
    Pointer,
    Array {
        element_type: Box<VariableType>,
        size: u32,
    },
    Unknown,
}

/// Function call statistics for performance analysis
#[derive(Debug, Default)]
pub struct CallStats {
    /// Total number of function calls
    pub total_calls: u32,
    /// Total number of returns
    pub total_returns: u32,
    /// Average function execution time
    pub avg_execution_time: f64,
    /// Maximum stack depth reached
    pub max_stack_depth: usize,
    /// Stack overflow incidents
    pub stack_overflows: u32,
    /// Tail call optimizations applied
    pub tail_calls_optimized: u32,
}

/// Function signature information for automatic parameter detection
#[derive(Debug, Clone)]
pub struct FunctionSignature {
    /// Function address
    pub address: u32,
    /// Function name
    pub name: String,
    /// Parameter registers used
    pub parameter_registers: Vec<u32>,
    /// Number of stack parameters
    pub stack_parameters: u32,
    /// Return register
    pub return_register: Option<u32>,
    /// Whether function uses frame pointer
    pub uses_frame_pointer: bool,
}

/// Enhanced function call handler
pub struct FunctionCallHandler {
    /// Current call stack
    call_stack: VecDeque<CallFrame>,
    /// Stack pointer register (typically $29)
    stack_pointer_reg: u32,
    /// Frame pointer register (typically $30)
    frame_pointer_reg: u32,
    /// Return address register (typically $31)
    return_address_reg: u32,
    /// Current stack base address
    #[allow(dead_code)]
    stack_base: u32,
    /// Current stack top
    stack_top: u32,
    /// Function signatures for automatic detection
    function_signatures: HashMap<u32, FunctionSignature>,
    /// Call statistics
    stats: CallStats,
    /// Stack memory allocation tracker
    stack_allocations: HashMap<u32, u32>, // address -> size
    /// Instruction counter for timing
    instruction_counter: u64,
}

impl FunctionCallHandler {
    /// Create a new function call handler
    pub fn new() -> Self {
        Self {
            call_stack: VecDeque::new(),
            stack_pointer_reg: 29,  // $sp
            frame_pointer_reg: 30,  // $fp
            return_address_reg: 31, // $ra
            stack_base: DEFAULT_STACK_BASE,
            stack_top: DEFAULT_STACK_BASE,
            function_signatures: HashMap::new(),
            stats: CallStats::default(),
            stack_allocations: HashMap::new(),
            instruction_counter: 0,
        }
    }

    /// Handle JAL (Jump and Link) instruction
    pub fn handle_jal_instruction(
        &mut self,
        call_site: u32,
        target_address: u32,
        registers: &mut dyn RegisterInterface,
        memory: &mut dyn MemoryInterface,
    ) -> Result<CallFrame, SimulatorError> {
        self.instruction_counter += 1;

        // Check stack depth
        if self.call_stack.len() >= MAX_CALL_STACK_DEPTH {
            self.stats.stack_overflows += 1;
            return Err(SimulatorError::StackOverflow {
                depth: self.call_stack.len(),
                max_depth: MAX_CALL_STACK_DEPTH,
            });
        }

        // Calculate return address
        let return_address = call_site + 4;

        // Set return address in $ra register
        registers.write_register(self.return_address_reg, return_address)?;

        // Create and setup new call frame
        let frame =
            self.create_call_frame(call_site, target_address, return_address, registers, memory)?;

        // Push frame onto call stack
        self.call_stack.push_back(frame.clone());
        self.stats.total_calls += 1;

        log::info!(
            "JAL call from 0x{:08X} to 0x{:08X}, stack depth: {}",
            call_site,
            target_address,
            self.call_stack.len()
        );

        Ok(frame)
    }

    /// Handle JALR (Jump and Link Register) instruction
    pub fn handle_jalr_instruction(
        &mut self,
        call_site: u32,
        target_register: u32,
        registers: &mut dyn RegisterInterface,
        memory: &mut dyn MemoryInterface,
    ) -> Result<CallFrame, SimulatorError> {
        self.instruction_counter += 1;

        // Get target address from register
        let target_address = registers.read_register(target_register)?;

        // Check stack depth
        if self.call_stack.len() >= MAX_CALL_STACK_DEPTH {
            self.stats.stack_overflows += 1;
            return Err(SimulatorError::StackOverflow {
                depth: self.call_stack.len(),
                max_depth: MAX_CALL_STACK_DEPTH,
            });
        }

        // Calculate return address
        let return_address = call_site + 4;

        // Set return address in $ra register
        registers.write_register(self.return_address_reg, return_address)?;

        // Create and setup new call frame
        let frame =
            self.create_call_frame(call_site, target_address, return_address, registers, memory)?;

        // Push frame onto call stack
        self.call_stack.push_back(frame.clone());
        self.stats.total_calls += 1;

        log::info!(
            "JALR call from 0x{:08X} to 0x{:08X} (via register ${}), stack depth: {}",
            call_site,
            target_address,
            target_register,
            self.call_stack.len()
        );

        Ok(frame)
    }

    /// Handle function return (JR $ra or similar)
    pub fn handle_function_return(
        &mut self,
        return_site: u32,
        registers: &mut dyn RegisterInterface,
        memory: &mut dyn MemoryInterface,
    ) -> Result<Option<CallFrame>, SimulatorError> {
        if let Some(frame) = self.call_stack.pop_back() {
            // Calculate execution time
            let execution_time = self.instruction_counter - frame.call_time;

            // Update average execution time
            let total_executions = self.stats.total_returns as f64;
            self.stats.avg_execution_time = (self.stats.avg_execution_time * total_executions
                + execution_time as f64)
                / (total_executions + 1.0);

            // Restore stack pointer and frame pointer
            registers.write_register(self.stack_pointer_reg, frame.stack_pointer)?;
            registers.write_register(self.frame_pointer_reg, frame.frame_pointer)?;

            // Deallocate stack frame
            self.deallocate_stack_frame(&frame, memory)?;

            self.stats.total_returns += 1;

            log::info!(
                "Function return from 0x{:08X} to 0x{:08X}, execution time: {} instructions",
                return_site,
                frame.return_address,
                execution_time
            );

            Ok(Some(frame))
        } else {
            log::warn!(
                "Function return without matching call at 0x{:08X}",
                return_site
            );
            Ok(None)
        }
    }

    /// Allocate space for local variables in current frame
    pub fn allocate_local_variable(
        &mut self,
        name: String,
        size: u32,
        var_type: VariableType,
        memory: &mut dyn MemoryInterface,
    ) -> Result<i32, SimulatorError> {
        if let Some(frame) = self.call_stack.back_mut() {
            // Calculate offset from frame pointer
            let offset = -(frame.local_variables.len() as i32 * 4 + size as i32);

            // Create local variable entry
            let local_var = LocalVariable {
                name: name.clone(),
                offset,
                size,
                var_type,
            };

            // Add to frame
            frame.local_variables.insert(name, local_var);

            // Allocate memory on stack
            let address = (frame.frame_pointer as i32 + offset) as u32;
            self.stack_allocations.insert(address, size);

            // Initialize memory to zero
            for i in 0..size {
                memory.write_byte(address + i, 0)?;
            }

            log::debug!(
                "Allocated local variable at offset {} (address 0x{:08X})",
                offset,
                address
            );
            Ok(offset)
        } else {
            Err(SimulatorError::InvalidOperation {
                reason: "No active function frame for local variable allocation".to_string(),
            })
        }
    }

    /// Get current call stack depth
    pub fn get_call_depth(&self) -> usize {
        self.call_stack.len()
    }

    /// Get current frame information
    pub fn get_current_frame(&self) -> Option<&CallFrame> {
        self.call_stack.back()
    }

    /// Get call statistics
    pub fn get_stats(&self) -> &CallStats {
        &self.stats
    }

    /// Register a function signature for automatic parameter detection
    pub fn register_function_signature(&mut self, signature: FunctionSignature) {
        self.function_signatures
            .insert(signature.address, signature);
    }

    /// Check if current instruction is likely a tail call
    pub fn is_tail_call(&self, call_site: u32, _target: u32) -> bool {
        // Simple heuristic: if the call is near the end of the current function
        // and no local variables are used, it might be a tail call
        if let Some(frame) = self.call_stack.back() {
            let distance_from_entry = call_site - frame.function_address;
            distance_from_entry > 20 && frame.local_variables.is_empty()
        } else {
            false
        }
    }

    // Private helper methods

    fn create_call_frame(
        &mut self,
        call_site: u32,
        function_address: u32,
        return_address: u32,
        registers: &mut dyn RegisterInterface,
        memory: &mut dyn MemoryInterface,
    ) -> Result<CallFrame, SimulatorError> {
        // Get current stack and frame pointers
        let current_sp = registers.read_register(self.stack_pointer_reg)?;
        let current_fp = registers.read_register(self.frame_pointer_reg)?;

        // Calculate new frame size
        let frame_size = self.calculate_frame_size(function_address);

        // Allocate new stack frame
        let new_sp = current_sp - frame_size;
        let new_fp = new_sp + 8; // Leave space for saved registers

        // Update stack pointer and frame pointer
        registers.write_register(self.stack_pointer_reg, new_sp)?;
        registers.write_register(self.frame_pointer_reg, new_fp)?;

        // Save previous frame pointer and return address on stack
        memory.write_word(new_fp - 4, current_fp)?;
        memory.write_word(new_fp - 8, return_address)?;

        // Get function signature if available
        let signature = self.function_signatures.get(&function_address);
        let function_name = signature.map(|s| s.name.clone());
        let parameters = signature
            .map(|s| self.extract_parameters(s, registers))
            .unwrap_or_else(|| Ok(Vec::new()))?;

        let frame = CallFrame {
            call_site,
            function_address,
            return_address,
            stack_pointer: current_sp,
            frame_pointer: current_fp,
            function_name,
            local_variables: HashMap::new(),
            parameters,
            frame_size,
            call_time: self.instruction_counter,
        };

        self.stack_top = new_sp;
        self.stats.max_stack_depth = self.stats.max_stack_depth.max(self.call_stack.len() + 1);

        Ok(frame)
    }

    fn calculate_frame_size(&self, function_address: u32) -> u32 {
        // Use signature information if available, otherwise use default
        self.function_signatures
            .get(&function_address)
            .map(|sig| DEFAULT_FRAME_SIZE + sig.stack_parameters * 4)
            .unwrap_or(DEFAULT_FRAME_SIZE)
    }

    fn extract_parameters(
        &self,
        signature: &FunctionSignature,
        _registers: &dyn RegisterInterface,
    ) -> Result<Vec<FunctionParameter>, SimulatorError> {
        let mut parameters = Vec::new();

        for (i, &reg) in signature.parameter_registers.iter().enumerate() {
            let param = FunctionParameter {
                name: format!("param_{}", i),
                register: reg,
                param_type: VariableType::Unknown,
                stack_offset: None,
            };
            parameters.push(param);
        }

        Ok(parameters)
    }

    fn deallocate_stack_frame(
        &mut self,
        frame: &CallFrame,
        memory: &mut dyn MemoryInterface,
    ) -> Result<(), SimulatorError> {
        // Clear stack allocations for this frame
        let frame_start = self.stack_top;
        let frame_end = frame.stack_pointer;

        // Remove allocations in this frame's range
        self.stack_allocations
            .retain(|&addr, _| addr < frame_start || addr >= frame_end);

        // Zero out the frame memory for security
        for addr in frame_start..frame_end {
            if memory.write_byte(addr, 0).is_err() {
                // Continue even if some addresses are invalid
            }
        }

        self.stack_top = frame.stack_pointer;
        Ok(())
    }
}

/// Trait for register interface abstraction
pub trait RegisterInterface {
    fn read_register(&self, reg: u32) -> Result<u32, SimulatorError>;
    fn write_register(&mut self, reg: u32, value: u32) -> Result<(), SimulatorError>;
}

/// Trait for memory interface abstraction
pub trait MemoryInterface {
    fn read_word(&self, address: u32) -> Result<u32, SimulatorError>;
    fn write_word(&mut self, address: u32, value: u32) -> Result<(), SimulatorError>;
    fn read_byte(&self, address: u32) -> Result<u8, SimulatorError>;
    fn write_byte(&mut self, address: u32, value: u8) -> Result<(), SimulatorError>;
}

impl Default for FunctionCallHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockRegisters {
        registers: [u32; 32],
    }

    impl MockRegisters {
        fn new() -> Self {
            Self { registers: [0; 32] }
        }
    }

    impl RegisterInterface for MockRegisters {
        fn read_register(&self, reg: u32) -> Result<u32, SimulatorError> {
            if reg < 32 {
                Ok(self.registers[reg as usize])
            } else {
                Err(SimulatorError::InvalidRegister { register: reg })
            }
        }

        fn write_register(&mut self, reg: u32, value: u32) -> Result<(), SimulatorError> {
            if reg < 32 {
                self.registers[reg as usize] = value;
                Ok(())
            } else {
                Err(SimulatorError::InvalidRegister { register: reg })
            }
        }
    }

    struct MockMemory {
        memory: HashMap<u32, u8>,
    }

    impl MockMemory {
        fn new() -> Self {
            Self {
                memory: HashMap::new(),
            }
        }
    }

    impl MemoryInterface for MockMemory {
        fn read_word(&self, address: u32) -> Result<u32, SimulatorError> {
            let mut word = 0u32;
            for i in 0..4 {
                if let Some(&byte) = self.memory.get(&(address + i)) {
                    word |= (byte as u32) << (i * 8);
                }
            }
            Ok(word)
        }

        fn write_word(&mut self, address: u32, value: u32) -> Result<(), SimulatorError> {
            for i in 0..4 {
                let byte = ((value >> (i * 8)) & 0xFF) as u8;
                self.memory.insert(address + i, byte);
            }
            Ok(())
        }

        fn read_byte(&self, address: u32) -> Result<u8, SimulatorError> {
            Ok(self.memory.get(&address).copied().unwrap_or(0))
        }

        fn write_byte(&mut self, address: u32, value: u8) -> Result<(), SimulatorError> {
            self.memory.insert(address, value);
            Ok(())
        }
    }

    #[test]
    fn test_function_call_handler_creation() {
        let handler = FunctionCallHandler::new();
        assert_eq!(handler.get_call_depth(), 0);
        assert_eq!(handler.get_stats().total_calls, 0);
    }

    #[test]
    fn test_jal_instruction_handling() {
        let mut handler = FunctionCallHandler::new();
        let mut registers = MockRegisters::new();
        let mut memory = MockMemory::new();

        // Initialize stack pointer
        registers.write_register(29, DEFAULT_STACK_BASE).unwrap();
        registers.write_register(30, DEFAULT_STACK_BASE).unwrap();

        let result = handler.handle_jal_instruction(0x1000, 0x2000, &mut registers, &mut memory);

        assert!(result.is_ok());
        assert_eq!(handler.get_call_depth(), 1);
        assert_eq!(handler.get_stats().total_calls, 1);

        // Check return address was set
        assert_eq!(registers.read_register(31).unwrap(), 0x1004);
    }

    #[test]
    fn test_function_return_handling() {
        let mut handler = FunctionCallHandler::new();
        let mut registers = MockRegisters::new();
        let mut memory = MockMemory::new();

        // Initialize registers
        registers.write_register(29, DEFAULT_STACK_BASE).unwrap();
        registers.write_register(30, DEFAULT_STACK_BASE).unwrap();

        // Make a call first
        handler
            .handle_jal_instruction(0x1000, 0x2000, &mut registers, &mut memory)
            .unwrap();
        assert_eq!(handler.get_call_depth(), 1);

        // Now return
        let result = handler.handle_function_return(0x2010, &mut registers, &mut memory);
        assert!(result.is_ok());
        assert_eq!(handler.get_call_depth(), 0);
        assert_eq!(handler.get_stats().total_returns, 1);
    }

    #[test]
    fn test_stack_overflow_protection() {
        let mut handler = FunctionCallHandler::new();
        let mut registers = MockRegisters::new();
        let mut memory = MockMemory::new();

        // Initialize registers
        registers.write_register(29, DEFAULT_STACK_BASE).unwrap();
        registers.write_register(30, DEFAULT_STACK_BASE).unwrap();

        // Try to exceed maximum call depth
        for i in 0..MAX_CALL_STACK_DEPTH {
            let result = handler.handle_jal_instruction(
                0x1000 + i as u32 * 4,
                0x2000,
                &mut registers,
                &mut memory,
            );
            assert!(result.is_ok());
        }

        // This should fail
        let result = handler.handle_jal_instruction(
            0x1000 + MAX_CALL_STACK_DEPTH as u32 * 4,
            0x2000,
            &mut registers,
            &mut memory,
        );
        assert!(result.is_err());
        assert_eq!(handler.get_stats().stack_overflows, 1);
    }

    #[test]
    fn test_local_variable_allocation() {
        let mut handler = FunctionCallHandler::new();
        let mut registers = MockRegisters::new();
        let mut memory = MockMemory::new();

        // Initialize and make a call
        registers.write_register(29, DEFAULT_STACK_BASE).unwrap();
        registers.write_register(30, DEFAULT_STACK_BASE).unwrap();
        handler
            .handle_jal_instruction(0x1000, 0x2000, &mut registers, &mut memory)
            .unwrap();

        // Allocate a local variable
        let result = handler.allocate_local_variable(
            "test_var".to_string(),
            4,
            VariableType::Integer,
            &mut memory,
        );

        assert!(result.is_ok());
        let offset = result.unwrap();
        assert!(offset < 0); // Should be negative offset from frame pointer

        // Check frame has the variable
        let frame = handler.get_current_frame().unwrap();
        assert!(frame.local_variables.contains_key("test_var"));
    }
}
