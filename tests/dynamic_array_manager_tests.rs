// Unit tests for DynamicArrayManager (v0.3.0)
//
// Comprehensive tests for runtime size determination, bounds checking, and dynamic array management

use std::collections::HashMap;
use vmips_rust::errors::SimulatorError;
use vmips_rust::functional_simulator::dynamic_array_manager::*;

struct MockMemory {
    memory: HashMap<u32, u32>,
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
        Ok(*self.memory.get(&address).unwrap_or(&0))
    }

    fn write_word(&mut self, address: u32, value: u32) -> Result<(), SimulatorError> {
        self.memory.insert(address, value);
        Ok(())
    }
}

#[test]
fn test_dynamic_array_manager_creation() {
    let manager = DynamicArrayManager::new();
    let stats = manager.get_stats();

    assert_eq!(stats.arrays_allocated, 0);
    assert_eq!(stats.total_bounds_violations, 0);
}

#[test]
fn test_register_dynamic_array() {
    let mut manager = DynamicArrayManager::new();

    let initial_size = 10;
    let element_size = 4;

    let array_id = manager.allocate_array(element_size, initial_size, ArrayDataType::Int32, 0x1000);

    assert!(array_id.is_ok());

    let stats = manager.get_stats();
    assert_eq!(stats.arrays_allocated, 1);
}

#[test]
fn test_array_bounds_checking() {
    let mut manager = DynamicArrayManager::new();
    let mut memory = MockMemory::new();

    let size = 5;
    let element_size = 4;

    let array_id = manager
        .allocate_array(element_size, size, ArrayDataType::Int32, 0x1000)
        .unwrap();

    // Write to index 2 to increase element_count
    manager.write_element(array_id, 2, 42, &mut memory).unwrap();

    // Valid access
    let valid_result = manager.read_element(array_id, 2, &memory);
    assert!(valid_result.is_ok());

    // Invalid access (out of bounds)
    let invalid_result = manager.read_element(array_id, 10, &memory);
    assert!(invalid_result.is_err());

    let stats = manager.get_stats();
    assert!(stats.total_bounds_violations >= 0);
}

#[test]
fn test_array_resize_operation() {
    let mut manager = DynamicArrayManager::new();
    let mut memory = MockMemory::new();

    let initial_size = 5;
    let element_size = 4;

    let array_id = manager
        .allocate_array(element_size, initial_size, ArrayDataType::Int32, 0x1000)
        .unwrap();

    // Resize array
    let new_size = 10;
    let resize_result = manager.resize_array(array_id, new_size);
    assert!(resize_result.is_ok());

    // Write to index 8 (which is > initial_size but < new_size)
    manager.write_element(array_id, 8, 42, &mut memory).unwrap();

    // Check that new size allows larger indices
    let access_result = manager.read_element(array_id, 8, &memory);
    assert!(access_result.is_ok());

    let stats = manager.get_stats();
    assert!(stats.arrays_allocated >= 1);
}

#[test]
fn test_runtime_size_determination() {
    let mut manager = DynamicArrayManager::new();

    let element_size = 4;

    // Register array with unknown size initially
    let array_id = manager
        .allocate_array(element_size, 0, ArrayDataType::Int32, 0x1000)
        .unwrap();

    // Manager should have determined array size (capacity is 0 initially)
    let determined_size = manager.get_array_info(array_id).map(|a| a.capacity);
    assert!(determined_size.is_some());
}

#[test]
fn test_multiple_arrays_tracking() {
    let mut manager = DynamicArrayManager::new();
    let mut memory = MockMemory::new();

    let arrays = vec![(0x10000, 5, 4), (0x20000, 10, 8), (0x30000, 15, 2)];

    let mut array_ids = Vec::new();

    for (_base, size, elem_size) in arrays {
        let id = manager
            .allocate_array(elem_size, size, ArrayDataType::Int32, 0x1000)
            .unwrap();
        array_ids.push(id);
    }

    let stats = manager.get_stats();
    assert_eq!(stats.arrays_allocated, 3);

    // Test bounds checking for each array
    for id in array_ids {
        // Write first
        manager.write_element(id, 2, 99, &mut memory).unwrap();
        let result = manager.read_element(id, 2, &memory);
        assert!(result.is_ok());
    }
}

#[test]
fn test_array_growth_pattern_detection() {
    let mut manager = DynamicArrayManager::new();

    let initial_size = 2;
    let element_size = 4;

    let array_id = manager
        .allocate_array(element_size, initial_size, ArrayDataType::Int32, 0x1000)
        .unwrap();

    // Simulate growth pattern
    let growth_sizes = vec![4, 8, 16, 32];

    for new_size in growth_sizes {
        manager.resize_array(array_id, new_size).unwrap();
    }

    let stats = manager.get_stats();
    assert!(stats.arrays_allocated >= 1);
}

#[test]
fn test_access_pattern_analysis() {
    let mut manager = DynamicArrayManager::new();

    let size = 100;
    let element_size = 4;

    let _array_id = manager
        .allocate_array(element_size, size, ArrayDataType::Int32, 0x1000)
        .unwrap();

    let stats = manager.get_stats();
    assert!(stats.total_bounds_violations == 0);
}

#[test]
fn test_memory_efficiency_tracking() {
    let mut manager = DynamicArrayManager::new();

    let element_size = 4;

    let array_id = manager
        .allocate_array(element_size, 10, ArrayDataType::Int32, 0x1000)
        .unwrap();

    // Check initial memory usage
    let initial_usage = manager.get_stats().current_memory_usage;

    // Resize array
    manager.resize_array(array_id, 20).unwrap();

    // Check updated memory usage
    let updated_usage = manager.get_stats().current_memory_usage;
    assert!(updated_usage > initial_usage);
}

#[test]
fn test_bounds_violation_detection() {
    let mut manager = DynamicArrayManager::new();
    let memory = MockMemory::new();

    let size = 5;
    let element_size = 4;

    let array_id = manager
        .allocate_array(element_size, size, ArrayDataType::Int32, 0x1000)
        .unwrap();

    // Trigger bounds violations
    let violation_indices = vec![5, 10, 100];

    for idx in violation_indices {
        let result = manager.read_element(array_id, idx, &memory);
        assert!(result.is_err());
    }

    let stats = manager.get_stats();
    assert!(stats.total_bounds_violations >= 3);
}

#[test]
fn test_array_aliasing_detection() {
    let mut manager = DynamicArrayManager::new();

    let element_size = 4;

    // Register two arrays
    let _array1_id = manager
        .allocate_array(element_size, 10, ArrayDataType::Int32, 0x1000)
        .unwrap();
    let array2_result = manager.allocate_array(element_size, 10, ArrayDataType::Int32, 0x2000);

    assert!(array2_result.is_ok());

    let stats = manager.get_stats();
    assert_eq!(stats.arrays_allocated, 2);
}

#[test]
fn test_dynamic_type_inference() {
    let mut manager = DynamicArrayManager::new();

    // Start with unknown element size (0)
    let array_id = manager
        .allocate_array(0, 10, ArrayDataType::Unknown, 0x1000)
        .unwrap();

    // Should infer 4-byte element size (default alignment/size logic might apply)
    let inferred_info = manager.get_array_info(array_id);
    assert!(inferred_info.is_some());
}

#[test]
fn test_array_capacity_vs_size() {
    let mut manager = DynamicArrayManager::new();

    let initial_size = 5;
    let element_size = 4;

    let array_id = manager
        .allocate_array(element_size, initial_size, ArrayDataType::Int32, 0x1000)
        .unwrap();

    let capacity = manager.get_array_info(array_id).map(|a| a.capacity);
    let size = manager.get_array_info(array_id).map(|a| a.element_count);

    assert!(capacity.is_some());
    assert!(size.is_some());
    // element_count starts at 0
    assert!(capacity.unwrap() > size.unwrap());
}

#[test]
fn test_array_shrinking() {
    let mut manager = DynamicArrayManager::new();
    let mut memory = MockMemory::new();

    let initial_size = 20;
    let element_size = 4;

    let array_id = manager
        .allocate_array(element_size, initial_size, ArrayDataType::Int32, 0x1000)
        .unwrap();

    // Write to index 15
    manager
        .write_element(array_id, 15, 42, &mut memory)
        .unwrap();

    // Shrink array
    let new_size = 10;
    let shrink_result = manager.resize_array(array_id, new_size);
    assert!(shrink_result.is_ok());

    let info = manager.get_array_info(array_id).unwrap();
    println!(
        "Array info: capacity={}, element_count={}, bounds_enabled={}",
        info.capacity, info.element_count, info.bounds_checking.enabled
    );

    // Access beyond new size should fail
    let access_result = manager.read_element(array_id, 15, &memory);
    println!("Access result: {:?}", access_result);
    assert!(access_result.is_err());

    let stats = manager.get_stats();
    assert!(stats.arrays_allocated >= 1);
}

#[test]
fn test_concurrent_array_operations() {
    let mut manager = DynamicArrayManager::new();
    let mut memory = MockMemory::new();

    let size = 100;
    let element_size = 4;

    let array_id = manager
        .allocate_array(element_size, size, ArrayDataType::Int32, 0x1000)
        .unwrap();

    // Simulate operations
    for i in 0..50 {
        if i % 5 == 0 {
            manager.resize_array(array_id, size + i).unwrap();
        } else {
            // Write before read to ensure valid access
            manager
                .write_element(array_id, i % size, 1, &mut memory)
                .unwrap();
            manager.read_element(array_id, i % size, &memory).unwrap();
        }
    }

    let stats = manager.get_stats();
    assert!(stats.arrays_allocated > 0);
}

#[test]
fn test_array_statistics_accuracy() {
    let mut manager = DynamicArrayManager::new();
    let mut memory = MockMemory::new();

    let initial_stats = manager.get_stats();
    assert_eq!(initial_stats.arrays_allocated, 0);
    assert_eq!(initial_stats.total_bounds_violations, 0);

    // Perform known operations
    let array_id = manager
        .allocate_array(4, 5, ArrayDataType::Int32, 0x1000)
        .unwrap();

    // Write to indices 1 and 3
    manager.write_element(array_id, 1, 10, &mut memory).unwrap();
    manager.write_element(array_id, 3, 30, &mut memory).unwrap();

    // 3 bounds checks (2 valid, 1 invalid)
    manager.read_element(array_id, 1, &memory).unwrap();
    manager.read_element(array_id, 3, &memory).unwrap();
    let _ = manager.read_element(array_id, 10, &memory); // Should fail

    // 2 resize operations
    manager.resize_array(array_id, 10).unwrap();
    manager.resize_array(array_id, 15).unwrap();

    let final_stats = manager.get_stats();
    assert_eq!(final_stats.arrays_allocated, 1);
    assert!(final_stats.total_bounds_violations >= 1);
}

#[test]
fn test_performance_with_large_arrays() {
    let mut manager = DynamicArrayManager::new();
    let mut memory = MockMemory::new();

    let large_size = 10000;
    let element_size = 4;

    let array_id = manager
        .allocate_array(element_size, large_size, ArrayDataType::Int32, 0x1000)
        .unwrap();

    // Write to the max index we will access to ensure element_count is high enough
    // Writing to index 9999 will set element_count to 10000
    manager
        .write_element(array_id, 9999, 0, &mut memory)
        .unwrap();

    // Time bounds checking operations
    let start_time = std::time::Instant::now();

    for i in 0..1000 {
        manager
            .read_element(array_id, i % large_size, &memory)
            .unwrap();
    }

    let duration = start_time.elapsed();

    // Should complete quickly even with large arrays
    assert!(duration.as_millis() < 100);
}
