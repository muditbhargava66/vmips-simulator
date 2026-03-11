// Unit tests for FunctionCallHandler (v0.3.0)
//
// Comprehensive tests for function call enhancement, stack management, and return handling

use vmips_rust::errors::SimulatorError;
use vmips_rust::functional_simulator::advanced_stack_manager::AdvancedStackManager;
use vmips_rust::functional_simulator::function_call_handler::*;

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

struct MockMemory;

impl MemoryInterface for MockMemory {
    fn read_word(&self, _address: u32) -> Result<u32, SimulatorError> {
        Ok(0)
    }

    fn write_word(&mut self, _address: u32, _value: u32) -> Result<(), SimulatorError> {
        Ok(())
    }

    fn read_byte(&self, _address: u32) -> Result<u8, SimulatorError> {
        Ok(0)
    }

    fn write_byte(&mut self, _address: u32, _value: u8) -> Result<(), SimulatorError> {
        Ok(())
    }
}

#[test]
fn test_function_call_handler_creation() {
    let handler = FunctionCallHandler::new();
    let stats = handler.get_stats();

    assert_eq!(stats.total_calls, 0);
    assert_eq!(stats.total_returns, 0);
    assert_eq!(handler.get_call_depth(), 0);
}

#[test]
fn test_basic_function_call() {
    let mut handler = FunctionCallHandler::new();
    let mut registers = MockRegisters::new();
    let mut memory = MockMemory;

    let function_addr = 0x2000;
    let call_site = 0x1000;

    // Initialize stack pointer
    registers.write_register(29, 0x7FFF0000).unwrap();
    registers.write_register(30, 0x7FFF0000).unwrap();

    // Perform function call using JAL instruction
    let result =
        handler.handle_jal_instruction(call_site, function_addr, &mut registers, &mut memory);
    assert!(result.is_ok());

    let stats = handler.get_stats();
    assert_eq!(stats.total_calls, 1);
    assert_eq!(handler.get_call_depth(), 1);
}

#[test]
fn test_function_return() {
    let mut handler = FunctionCallHandler::new();
    let mut registers = MockRegisters::new();
    let mut memory = MockMemory;

    let function_addr = 0x2000;
    let call_site = 0x1000;
    let return_addr = 0x1004;

    // Initialize stack pointer
    registers.write_register(29, 0x7FFF0000).unwrap();
    registers.write_register(30, 0x7FFF0000).unwrap();

    // Make a call first
    handler
        .handle_jal_instruction(call_site, function_addr, &mut registers, &mut memory)
        .unwrap();

    // Then return
    let result = handler.handle_function_return(return_addr, &mut registers, &mut memory);
    assert!(result.is_ok());

    let stats = handler.get_stats();
    assert_eq!(stats.total_calls, 1);
    assert_eq!(stats.total_returns, 1);
}

#[test]
fn test_nested_function_calls() {
    let mut handler = FunctionCallHandler::new();
    let mut registers = MockRegisters::new();
    let mut memory = MockMemory;

    // Initialize stack pointer
    registers.write_register(29, 0x7FFF0000).unwrap();
    registers.write_register(30, 0x7FFF0000).unwrap();

    // Main -> FuncA -> FuncB call chain
    handler
        .handle_jal_instruction(0x1000, 0x2000, &mut registers, &mut memory)
        .unwrap();
    handler
        .handle_jal_instruction(0x2004, 0x3000, &mut registers, &mut memory)
        .unwrap();

    let stats = handler.get_stats();
    assert_eq!(stats.total_calls, 2);
    assert_eq!(handler.get_call_depth(), 2);

    // Return from FuncB
    handler
        .handle_function_return(0x3010, &mut registers, &mut memory)
        .unwrap();
    // Return from FuncA
    handler
        .handle_function_return(0x2010, &mut registers, &mut memory)
        .unwrap();

    let final_stats = handler.get_stats();
    assert_eq!(final_stats.total_returns, 2);
    assert_eq!(handler.get_call_depth(), 0);
}

#[test]
fn test_call_stack_management() {
    let mut handler = FunctionCallHandler::new();
    let mut registers = MockRegisters::new();
    let mut memory = MockMemory;

    // Initialize stack pointer
    registers.write_register(29, 0x7FFF0000).unwrap();
    registers.write_register(30, 0x7FFF0000).unwrap();

    // Test multiple function calls to ensure proper stack management
    let calls = vec![(0x1000, 0x2000), (0x2004, 0x3000), (0x3004, 0x4000)];

    for (call_site, func_addr) in &calls {
        handler
            .handle_jal_instruction(*call_site, *func_addr, &mut registers, &mut memory)
            .unwrap();
    }

    let stats = handler.get_stats();
    assert_eq!(stats.total_calls, calls.len() as u32);

    // Return from all functions in reverse order
    for _ in calls.iter().rev() {
        handler
            .handle_function_return(0x5000, &mut registers, &mut memory)
            .unwrap();
    }

    let final_stats = handler.get_stats();
    assert_eq!(final_stats.total_returns, calls.len() as u32);
}

#[test]
fn test_local_variable_management() {
    let mut handler = FunctionCallHandler::new();
    let mut registers = MockRegisters::new();
    let mut memory = MockMemory;

    let function_addr = 0x2000;
    let call_site = 0x1000;

    // Initialize stack pointer
    registers.write_register(29, 0x7FFF0000).unwrap();
    registers.write_register(30, 0x7FFF0000).unwrap();

    // Make function call
    handler
        .handle_jal_instruction(call_site, function_addr, &mut registers, &mut memory)
        .unwrap();

    // Add local variables
    let result = handler.allocate_local_variable(
        "local_int".to_string(),
        4,
        VariableType::Integer,
        &mut memory,
    );

    // Variables should be tracked within the call context
    assert!(result.is_ok());
    let stats = handler.get_stats();
    assert_eq!(stats.total_calls, 1);
}

#[test]
fn test_call_depth_tracking() {
    let mut handler = FunctionCallHandler::new();
    let mut registers = MockRegisters::new();
    let mut memory = MockMemory;

    // Initialize stack pointer
    registers.write_register(29, 0x7FFF0000).unwrap();
    registers.write_register(30, 0x7FFF0000).unwrap();

    // Create deep call chain
    let max_depth = 5;
    for i in 0..max_depth {
        let call_site = 0x1000 + (i * 4) as u32;
        let func_addr = 0x2000 + (i * 0x100) as u32;
        handler
            .handle_jal_instruction(call_site, func_addr, &mut registers, &mut memory)
            .unwrap();
    }

    let stats = handler.get_stats();
    assert_eq!(stats.total_calls, max_depth as u32);
    assert_eq!(handler.get_call_depth(), max_depth);

    // Return from all calls
    for _ in (0..max_depth).rev() {
        handler
            .handle_function_return(0x5000, &mut registers, &mut memory)
            .unwrap();
    }

    let final_stats = handler.get_stats();
    assert_eq!(final_stats.total_returns, max_depth as u32);
    assert_eq!(handler.get_call_depth(), 0);
}

#[test]
fn test_error_handling() {
    let mut handler = FunctionCallHandler::new();
    let mut registers = MockRegisters::new();
    let mut memory = MockMemory;

    // Test return without call
    let result = handler.handle_function_return(0x1008, &mut registers, &mut memory);
    assert!(result.is_ok());

    // Should handle gracefully
    let stats = handler.get_stats();
    assert_eq!(stats.total_calls, 0);
    assert_eq!(stats.total_returns, 0);
}

#[test]
fn test_call_statistics_consistency() {
    let mut handler = FunctionCallHandler::new();
    let mut registers = MockRegisters::new();
    let mut memory = MockMemory;

    // Initialize stack pointer
    registers.write_register(29, 0x7FFF0000).unwrap();
    registers.write_register(30, 0x7FFF0000).unwrap();

    let initial_stats = handler.get_stats();
    assert_eq!(initial_stats.total_calls, 0);
    assert_eq!(initial_stats.total_returns, 0);
    assert_eq!(handler.get_call_depth(), 0);

    // Perform balanced calls and returns
    let num_operations = 5;
    for i in 0..num_operations {
        let call_site = 0x1000 + (i * 4) as u32;
        let func_addr = 0x2000 + (i * 0x10) as u32;
        let return_addr = 0x3000 + (i * 4) as u32;

        handler
            .handle_jal_instruction(call_site, func_addr, &mut registers, &mut memory)
            .unwrap();
        handler
            .handle_function_return(return_addr, &mut registers, &mut memory)
            .unwrap();
    }

    let final_stats = handler.get_stats();
    assert_eq!(final_stats.total_calls, num_operations as u32);
    assert_eq!(final_stats.total_returns, num_operations as u32);
}
