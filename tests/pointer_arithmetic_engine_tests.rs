// Unit tests for PointerArithmeticEngine (v0.3.0)
//
// Comprehensive tests for safe pointer operations, overflow detection, and memory validation

use vmips_rust::functional_simulator::pointer_arithmetic_engine::*;

#[test]
fn test_pointer_arithmetic_engine_creation() {
    let engine = PointerArithmeticEngine::new();
    let stats = engine.get_stats();

    assert_eq!(stats.operations_performed, 0);
    assert_eq!(stats.overflows_detected, 0);
    assert_eq!(stats.bounds_violations, 0);
    assert_eq!(stats.alignment_violations, 0);
    assert_eq!(stats.null_pointer_accesses, 0);
}

#[test]
fn test_basic_pointer_addition() {
    let mut engine = PointerArithmeticEngine::new();

    let base_ptr = 0x1000;
    let offset = 100;

    let result = engine.add_pointer(base_ptr, offset);
    assert!(result.is_ok());

    let arith_result = result.unwrap();
    assert_eq!(arith_result.result_address, 0x1064);
    assert!(!arith_result.overflow_detected);
    assert!(!arith_result.bounds_violation);

    let stats = engine.get_stats();
    assert_eq!(stats.operations_performed, 1);
}

#[test]
fn test_pointer_subtraction() {
    let mut engine = PointerArithmeticEngine::new();

    let base_ptr = 0x2000;
    let offset = -500;

    let result = engine.add_pointer(base_ptr, offset);
    assert!(result.is_ok());

    let arith_result = result.unwrap();
    assert_eq!(arith_result.result_address, base_ptr - 500);
    assert!(!arith_result.overflow_detected);
}

#[test]
fn test_overflow_detection_positive() {
    let mut engine = PointerArithmeticEngine::new();

    let base_ptr = 0xFFFF_FFF0;
    let large_offset = 100;

    let result = engine.add_pointer(base_ptr, large_offset);
    assert!(result.is_ok());

    let arith_result = result.unwrap();
    assert!(arith_result.overflow_detected);

    let stats = engine.get_stats();
    assert!(stats.overflows_detected >= 1);
}

#[test]
fn test_overflow_detection_negative() {
    let mut engine = PointerArithmeticEngine::new();

    let base_ptr = 0x10;
    let large_negative_offset = -100;

    let result = engine.add_pointer(base_ptr, large_negative_offset);
    assert!(result.is_ok());

    let arith_result = result.unwrap();
    assert!(arith_result.overflow_detected);

    let stats = engine.get_stats();
    assert!(stats.overflows_detected >= 1);
}

#[test]
fn test_pointer_registration_and_tracking() {
    let mut engine = PointerArithmeticEngine::new();

    let pointer_addr = 0x1000;
    let base_addr = 0x10000;
    let region_size = 1024;

    let pointer_info = PointerInfo {
        address: pointer_addr,
        base_address: pointer_addr,
        region_size,
        pointer_type: PointerType::Integer { size: 4 },
        is_valid: true,
        permissions: AccessPermissions {
            read: true,
            write: true,
            execute: false,
        },
    };

    engine.register_pointer(pointer_addr, pointer_info);

    // Test bounds checking with registered pointer
    let result = engine.add_pointer(pointer_addr, 100);
    assert!(result.is_ok());

    let arith_result = result.unwrap();
    assert!(!arith_result.bounds_violation);
}

#[test]
fn test_bounds_violation_detection() {
    let mut engine = PointerArithmeticEngine::new();

    let pointer_addr = 0x1000;
    let base_addr = 0x10000;
    let region_size = 100;

    let pointer_info = PointerInfo {
        address: pointer_addr,
        base_address: pointer_addr,
        region_size,
        pointer_type: PointerType::Integer { size: 4 },
        is_valid: true,
        permissions: AccessPermissions {
            read: true,
            write: true,
            execute: false,
        },
    };

    engine.register_pointer(pointer_addr, pointer_info);

    // Try to access beyond bounds
    let result = engine.add_pointer(pointer_addr, 200);
    assert!(result.is_ok());

    let arith_result = result.unwrap();
    assert!(arith_result.bounds_violation);

    let stats = engine.get_stats();
    assert!(stats.bounds_violations >= 1);
}

#[test]
fn test_alignment_violation_detection() {
    let mut engine = PointerArithmeticEngine::new();

    let pointer_addr = 0x1000;
    let base_addr = 0x10000;

    let pointer_info = PointerInfo {
        address: pointer_addr,
        base_address: base_addr,
        region_size: 1000,
        pointer_type: PointerType::Integer { size: 4 }, // 4-byte alignment required
        is_valid: true,
        permissions: AccessPermissions {
            read: true,
            write: true,
            execute: false,
        },
    };

    engine.register_pointer(pointer_addr, pointer_info);

    // Add offset that creates misalignment
    let result = engine.add_pointer(pointer_addr, 3); // Creates misaligned address
    assert!(result.is_ok());

    let arith_result = result.unwrap();
    assert!(arith_result.alignment_violation);

    let stats = engine.get_stats();
    assert!(stats.alignment_violations >= 1);
}

#[test]
fn test_null_pointer_access_detection() {
    let mut engine = PointerArithmeticEngine::new();

    let null_addr = 0;
    let result = engine.validate_access(null_addr, AccessType::Read);

    assert!(result.is_err());

    let stats = engine.get_stats();
    assert!(stats.null_pointer_accesses >= 1);
}

#[test]
fn test_memory_region_validation() {
    let mut engine = PointerArithmeticEngine::new();

    // Add a memory region
    let region = MemoryRegion {
        start_address: 0x10000,
        end_address: 0x11000,
        permissions: AccessPermissions {
            read: true,
            write: false,
            execute: false,
        },
        region_type: RegionType::Data,
    };

    engine.add_memory_region(region);

    // Test read access (should succeed)
    let read_result = engine.validate_access(0x10500, AccessType::Read);
    assert!(read_result.is_ok());

    // Test write access (should fail)
    let write_result = engine.validate_access(0x10500, AccessType::Write);
    assert!(write_result.is_err());
}

#[test]
fn test_different_pointer_types() {
    let mut engine = PointerArithmeticEngine::new();

    let pointer_types = vec![
        PointerType::Integer { size: 4 },
        PointerType::Float { size: 8 },
        PointerType::Pointer,
        PointerType::Array {
            element_size: 4,
            count: 10,
        },
        PointerType::Struct { size: 32 },
        PointerType::Void,
    ];

    for (i, ptype) in pointer_types.into_iter().enumerate() {
        let addr = 0x1000 + (i * 0x100) as u32;
        let pointer_info = PointerInfo {
            address: addr,
            base_address: 0x10000,
            region_size: 1000,
            pointer_type: ptype,
            is_valid: true,
            permissions: AccessPermissions {
                read: true,
                write: true,
                execute: false,
            },
        };

        engine.register_pointer(addr, pointer_info);

        let result = engine.add_pointer(addr, 10);
        assert!(result.is_ok());
    }
}

#[test]
fn test_array_pointer_arithmetic() {
    let mut engine = PointerArithmeticEngine::new();

    let array_ptr = 0x1000;
    let element_size = 4;
    let array_count = 20;

    let pointer_info = PointerInfo {
        address: array_ptr,
        base_address: array_ptr,
        region_size: element_size * array_count,
        pointer_type: PointerType::Array {
            element_size,
            count: array_count,
        },
        is_valid: true,
        permissions: AccessPermissions {
            read: true,
            write: true,
            execute: false,
        },
    };

    engine.register_pointer(array_ptr, pointer_info);

    // Access within bounds
    let valid_result = engine.add_pointer(array_ptr, (element_size * 5) as i32);
    assert!(valid_result.is_ok());
    assert!(!valid_result.unwrap().bounds_violation);

    // Access beyond array bounds
    let invalid_result = engine.add_pointer(array_ptr, (element_size * 25) as i32);
    assert!(invalid_result.is_ok());
    assert!(invalid_result.unwrap().bounds_violation);
}

#[test]
fn test_struct_pointer_arithmetic() {
    let mut engine = PointerArithmeticEngine::new();

    let struct_ptr = 0x1000;
    let struct_size = 64;

    let pointer_info = PointerInfo {
        address: struct_ptr,
        base_address: struct_ptr,
        region_size: struct_size,
        pointer_type: PointerType::Struct { size: struct_size },
        is_valid: true,
        permissions: AccessPermissions {
            read: true,
            write: true,
            execute: false,
        },
    };

    engine.register_pointer(struct_ptr, pointer_info);

    // Access within struct
    let result = engine.add_pointer(struct_ptr, 32);
    assert!(result.is_ok());
    assert!(!result.unwrap().bounds_violation);
}

#[test]
fn test_multiple_memory_regions() {
    let mut engine = PointerArithmeticEngine::new();

    let regions = vec![
        MemoryRegion {
            start_address: 0x10000,
            end_address: 0x11000,
            permissions: AccessPermissions {
                read: true,
                write: true,
                execute: false,
            },
            region_type: RegionType::Data,
        },
        MemoryRegion {
            start_address: 0x20000,
            end_address: 0x21000,
            permissions: AccessPermissions {
                read: true,
                write: false,
                execute: true,
            },
            region_type: RegionType::Code,
        },
        MemoryRegion {
            start_address: 0x30000,
            end_address: 0x31000,
            permissions: AccessPermissions {
                read: true,
                write: true,
                execute: false,
            },
            region_type: RegionType::Stack,
        },
    ];

    for region in regions {
        engine.add_memory_region(region);
    }

    // Test access to each region
    assert!(engine.validate_access(0x10500, AccessType::Read).is_ok());
    assert!(engine.validate_access(0x10500, AccessType::Write).is_ok());

    assert!(engine.validate_access(0x20500, AccessType::Read).is_ok());
    assert!(engine.validate_access(0x20500, AccessType::Execute).is_ok());
    assert!(engine.validate_access(0x20500, AccessType::Write).is_err());

    assert!(engine.validate_access(0x30500, AccessType::Read).is_ok());
    assert!(engine.validate_access(0x30500, AccessType::Write).is_ok());
}

#[test]
fn test_performance_with_many_operations() {
    let mut engine = PointerArithmeticEngine::new();

    let base_ptr = 0x10000;

    let start_time = std::time::Instant::now();

    // Perform many pointer arithmetic operations
    for i in 0..10000 {
        let offset = (i % 1000) as i32;
        let result = engine.add_pointer(base_ptr, offset);
        assert!(result.is_ok());
    }

    let duration = start_time.elapsed();

    // Should complete quickly
    assert!(duration.as_millis() < 1000);

    let stats = engine.get_stats();
    assert!(stats.operations_performed >= 10000);
}

#[test]
fn test_edge_case_addresses() {
    let mut engine = PointerArithmeticEngine::new();

    let edge_cases = vec![
        (0x0, 1),          // Near null
        (0xFFFF_FFFF, -1), // Near max address
        (0x8000_0000, 0),  // Middle of address space
    ];

    for (addr, offset) in edge_cases {
        let result = engine.add_pointer(addr, offset);
        assert!(result.is_ok());
        // May or may not trigger overflow detection
    }
}

#[test]
fn test_statistics_consistency() {
    let mut engine = PointerArithmeticEngine::new();

    let initial_stats = engine.get_stats();
    assert_eq!(initial_stats.operations_performed, 0);

    // Perform various operations and track expected counts
    let num_operations = 10;
    let num_null_accesses = 2;

    for i in 0..num_operations {
        engine.add_pointer(0x1000 + i, i as i32).unwrap();
    }

    for _ in 0..num_null_accesses {
        let _ = engine.validate_access(0, AccessType::Read);
    }

    let final_stats = engine.get_stats();
    assert_eq!(final_stats.operations_performed, num_operations as u64);
    assert_eq!(final_stats.null_pointer_accesses, num_null_accesses);
}
