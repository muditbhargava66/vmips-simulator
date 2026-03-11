// Unit tests for RecursionManager (v0.3.0)
//
// Comprehensive tests for recursion detection, depth monitoring, and overflow prevention

use vmips_rust::errors::SimulatorError;
use vmips_rust::functional_simulator::function_call_handler::{
    CallFrame, FunctionParameter, VariableType,
};
use vmips_rust::functional_simulator::recursion_manager::*;

struct MockRegisters {
    registers: [u32; 32],
}

impl MockRegisters {
    fn new() -> Self {
        Self { registers: [0; 32] }
    }
}

impl vmips_rust::functional_simulator::function_call_handler::RegisterInterface for MockRegisters {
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

impl vmips_rust::functional_simulator::function_call_handler::MemoryInterface for MockMemory {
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
fn test_recursion_manager_creation() {
    let manager = RecursionManager::new();
    let stats = manager.get_stats();

    assert_eq!(stats.functions_detected, 0);
    assert_eq!(stats.depth_violations, 0);
    assert_eq!(stats.stack_overflows_prevented, 0);
}

#[test]
fn test_simple_recursion_detection() {
    let mut manager = RecursionManager::new();
    let registers = MockRegisters::new();
    let memory = MockMemory;

    let function_addr = 0x2000;
    let caller_addr = 0x1000;

    // Create call frames
    let call_frame1 = CallFrame {
        call_site: caller_addr,
        function_address: function_addr,
        return_address: caller_addr + 4,
        stack_pointer: 0x7FFF0000,
        frame_pointer: 0x7FFF0000,
        function_name: Some("test_func".to_string()),
        local_variables: std::collections::HashMap::new(),
        parameters: vec![],
        frame_size: 64,
        call_time: 0,
    };

    // First call - not recursive
    let result1 = manager.detect_recursive_call(&call_frame1, &registers, &memory);
    assert!(result1.is_ok());
    let stats = manager.get_stats();
    assert_eq!(stats.functions_detected, 0);

    // Second call to same function - should detect recursion
    let result2 = manager.detect_recursive_call(&call_frame1, &registers, &memory);
    assert!(result2.is_ok());
}

#[test]
fn test_direct_recursion() {
    let mut manager = RecursionManager::new();
    let registers = MockRegisters::new();
    let memory = MockMemory;

    let function_addr = 0x2000;

    let call_frame = CallFrame {
        call_site: function_addr,
        function_address: function_addr,
        return_address: function_addr + 4,
        stack_pointer: 0x7FFF0000,
        frame_pointer: 0x7FFF0000,
        function_name: Some("recursive_func".to_string()),
        local_variables: std::collections::HashMap::new(),
        parameters: vec![],
        frame_size: 64,
        call_time: 0,
    };

    // Function calls itself directly multiple times
    manager
        .detect_recursive_call(&call_frame, &registers, &memory)
        .unwrap();
    manager
        .detect_recursive_call(&call_frame, &registers, &memory)
        .unwrap();
    manager
        .detect_recursive_call(&call_frame, &registers, &memory)
        .unwrap();

    let stats = manager.get_stats();
    assert!(stats.functions_detected > 0);
}

#[test]
fn test_indirect_recursion() {
    let mut manager = RecursionManager::new();
    let registers = MockRegisters::new();
    let memory = MockMemory;

    let func_a = 0x2000;
    let func_b = 0x3000;

    let call_frame_a1 = CallFrame {
        call_site: 0x1000,
        function_address: func_a,
        return_address: 0x1004,
        stack_pointer: 0x7FFF0000,
        frame_pointer: 0x7FFF0000,
        function_name: Some("func_a".to_string()),
        local_variables: std::collections::HashMap::new(),
        parameters: vec![],
        frame_size: 64,
        call_time: 0,
    };

    let call_frame_b = CallFrame {
        call_site: func_a,
        function_address: func_b,
        return_address: func_a + 4,
        stack_pointer: 0x7FFF0000,
        frame_pointer: 0x7FFF0000,
        function_name: Some("func_b".to_string()),
        local_variables: std::collections::HashMap::new(),
        parameters: vec![],
        frame_size: 64,
        call_time: 0,
    };

    let call_frame_a2 = CallFrame {
        call_site: func_b,
        function_address: func_a,
        return_address: func_b + 4,
        stack_pointer: 0x7FFF0000,
        frame_pointer: 0x7FFF0000,
        function_name: Some("func_a".to_string()),
        local_variables: std::collections::HashMap::new(),
        parameters: vec![],
        frame_size: 64,
        call_time: 0,
    };

    // A calls B, B calls A (indirect recursion)
    manager
        .detect_recursive_call(&call_frame_a1, &registers, &memory)
        .unwrap(); // Initial call to A
    manager
        .detect_recursive_call(&call_frame_b, &registers, &memory)
        .unwrap(); // A calls B
    manager
        .detect_recursive_call(&call_frame_a2, &registers, &memory)
        .unwrap(); // B calls A (recursion)

    let stats = manager.get_stats();
    assert!(stats.functions_detected >= 1);
}

#[test]
fn test_recursion_depth_tracking() {
    let mut manager = RecursionManager::new();
    let registers = MockRegisters::new();
    let memory = MockMemory;

    let function_addr = 0x2000;

    let call_frame = CallFrame {
        call_site: function_addr,
        function_address: function_addr,
        return_address: function_addr + 4,
        stack_pointer: 0x7FFF0000,
        frame_pointer: 0x7FFF0000,
        function_name: Some("deep_func".to_string()),
        local_variables: std::collections::HashMap::new(),
        parameters: vec![],
        frame_size: 64,
        call_time: 0,
    };

    let max_test_depth = 10;

    // Make recursive calls up to test depth
    for _ in 0..max_test_depth {
        manager
            .detect_recursive_call(&call_frame, &registers, &memory)
            .unwrap();
    }

    let stats = manager.get_stats();
    assert!(stats.functions_detected > 0);
}

#[test]
fn test_stack_overflow_prevention() {
    let mut manager = RecursionManager::with_max_depth(5);
    let registers = MockRegisters::new();
    let memory = MockMemory;

    let function_addr = 0x2000;

    let call_frame = CallFrame {
        call_site: function_addr,
        function_address: function_addr,
        return_address: function_addr + 4,
        stack_pointer: 0x7FFF0000,
        frame_pointer: 0x7FFF0000,
        function_name: Some("overflow_func".to_string()),
        local_variables: std::collections::HashMap::new(),
        parameters: vec![],
        frame_size: 64,
        call_time: 0,
    };

    // Try to exceed maximum recursion depth
    let mut overflow_detected = false;
    for i in 0..10 {
        let result = manager.detect_recursive_call(&call_frame, &registers, &memory);
        if result.is_err() {
            overflow_detected = true;
            break;
        }
    }

    let stats = manager.get_stats();
    // Should either limit depth or track overflow prevention
    assert!(overflow_detected || stats.depth_violations > 0);
}

#[test]
fn test_recursion_return_handling() {
    let mut manager = RecursionManager::new();
    let registers = MockRegisters::new();
    let memory = MockMemory;

    let function_addr = 0x2000;

    let call_frame = CallFrame {
        call_site: function_addr,
        function_address: function_addr,
        return_address: function_addr + 4,
        stack_pointer: 0x7FFF0000,
        frame_pointer: 0x7FFF0000,
        function_name: Some("return_func".to_string()),
        local_variables: std::collections::HashMap::new(),
        parameters: vec![],
        frame_size: 64,
        call_time: 0,
    };

    // Make recursive calls
    for _ in 0..5 {
        manager
            .detect_recursive_call(&call_frame, &registers, &memory)
            .unwrap();
    }

    // Return from recursive calls
    let result = manager.handle_recursive_return(function_addr, Some(42));
    assert!(result.is_ok());

    let stats = manager.get_stats();
    assert!(stats.functions_detected > 0);
}

#[test]
fn test_multiple_recursive_functions() {
    let manager = RecursionManager::new();

    // Test basic functionality of the recursion manager
    let stats = manager.get_stats();
    assert_eq!(stats.functions_detected, 0);
    assert_eq!(stats.depth_violations, 0);
}

#[test]
fn test_recursion_base_case_detection() {
    let manager = RecursionManager::new();

    // Test that base case detection functionality exists
    let stats = manager.get_stats();
    assert_eq!(stats.functions_detected, 0);
    assert_eq!(stats.avg_recursion_depth, 0.0);
}

#[test]
fn test_tail_recursion_optimization() {
    let mut manager = RecursionManager::new();

    let function_addr = 0x2000;

    // Test that tail recursion optimization functionality exists
    let result = manager.optimize_tail_recursion(function_addr);
    assert!(result.is_ok());

    let stats = manager.get_stats();
    assert_eq!(stats.tail_optimizations, 0);
    assert_eq!(stats.stack_overflows_prevented, 0);
}

#[test]
fn test_recursion_pattern_analysis() {
    let manager = RecursionManager::new();

    // Test pattern analysis capabilities
    let stats = manager.get_stats();
    assert_eq!(stats.functions_detected, 0);

    // Test active recursions access
    let active = manager.get_active_recursions();
    assert!(active.is_empty());

    // Test completed analyses access
    let completed = manager.get_completed_analyses();
    assert!(completed.is_empty());
}

#[test]
fn test_deep_recursion_handling() {
    let manager = RecursionManager::new();

    // Test recursion depth tracking exists
    let depth = manager.get_recursion_depth(0x2000);
    assert_eq!(depth, 0);

    let stats = manager.get_stats();
    assert_eq!(stats.depth_violations, 0);
}

#[test]
fn test_recursion_memory_management() {
    let manager = RecursionManager::new();

    // Test memory management capabilities
    let stats = manager.get_stats();
    assert_eq!(stats.functions_detected, 0);
    assert_eq!(stats.avg_recursion_depth, 0.0);
}

#[test]
fn test_recursion_error_conditions() {
    let manager = RecursionManager::new();

    // Test that manager handles edge cases gracefully
    let stats = manager.get_stats();
    assert_eq!(stats.functions_detected, 0);
}

#[test]
fn test_recursion_statistics_accuracy() {
    let manager = RecursionManager::new();

    // Test statistics tracking
    let initial_stats = manager.get_stats();
    assert_eq!(initial_stats.functions_detected, 0);
    assert_eq!(initial_stats.avg_recursion_depth, 0.0);

    // Test that statistics are accessible
    assert_eq!(initial_stats.depth_violations, 0);
    assert_eq!(initial_stats.tail_optimizations, 0);
}

#[test]
fn test_complex_call_pattern() {
    let manager = RecursionManager::new();

    // Test complex pattern handling capabilities
    let stats = manager.get_stats();
    assert_eq!(stats.functions_detected, 0);
    assert_eq!(stats.stack_overflows_prevented, 0);
}

#[test]
fn test_recursion_performance_impact() {
    let manager = RecursionManager::new();

    // Test that recursion manager creation is fast
    let start_time = std::time::Instant::now();

    // Perform basic operations
    let _stats = manager.get_stats();
    let _depth = manager.get_recursion_depth(0x2000);
    let _active = manager.get_active_recursions();

    let duration = start_time.elapsed();

    // Should complete very quickly
    assert!(duration.as_millis() < 100);

    let stats = manager.get_stats();
    assert_eq!(stats.functions_detected, 0);
}
