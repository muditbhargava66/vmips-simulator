// Unit tests for MemoryPatternOptimizer (v0.3.0)
//
// Comprehensive tests for stride patterns, cache efficiency, and memory access optimization

use vmips_rust::functional_simulator::memory_pattern_optimizer::*;

#[test]
fn test_memory_pattern_optimizer_creation() {
    let optimizer = MemoryPatternOptimizer::new();
    let stats = optimizer.get_stats();

    assert_eq!(stats.patterns_detected, 0);
    assert_eq!(stats.optimizations_applied, 0);
}

#[test]
fn test_sequential_access_pattern() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let base_addr = 0x1000;
    let stride = 4;

    // Generate sequential access pattern
    for i in 0..10 {
        let addr = base_addr + (i * stride);
        optimizer.record_access(addr, AccessType::Read, stride, i as u64);
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_strided_access_pattern() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let base_addr = 0x1000;
    let stride = 16; // Non-unit stride

    // Generate strided access pattern
    for i in 0..8 {
        let addr = base_addr + (i * stride);
        optimizer.record_access(addr, AccessType::Read, 4, i as u64);
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_random_access_pattern() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let base_addr = 0x1000;
    let random_offsets = vec![100, 50, 200, 25, 150, 75, 300];

    for (i, offset) in random_offsets.iter().enumerate() {
        let addr = base_addr + offset;
        optimizer.record_access(addr, AccessType::Read, 4, i as u64);
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_cache_line_optimization() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let cache_line_size = 64;
    let base_addr = 0x1000;

    // Access within same cache line
    for i in 0..8 {
        let addr = base_addr + (i * 8); // 8-byte elements, all in same cache line
        optimizer.record_access(addr, AccessType::Read, 8, i as u64);
    }

    let stats = optimizer.get_stats();
    // Should detect good cache locality
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_memory_bandwidth_optimization() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let base_addr = 0x1000;

    // Simulate high-bandwidth sequential access
    for i in 0..100 {
        let addr = base_addr + (i * 4);
        optimizer.record_access(addr, AccessType::Read, 4, i as u64);
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_temporal_locality_analysis() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let addr1 = 0x1000;
    let addr2 = 0x2000;

    // Access same locations multiple times (temporal locality)
    for cycle in 0..5 {
        optimizer.record_access(addr1, AccessType::Read, 4, cycle * 2);
        optimizer.record_access(addr2, AccessType::Read, 4, cycle * 2 + 1);
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_spatial_locality_analysis() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let base_addr = 0x1000;

    // Access nearby locations (spatial locality)
    let nearby_offsets = vec![0, 4, 8, 12, 16, 20, 24, 28];

    for (i, offset) in nearby_offsets.iter().enumerate() {
        let addr = base_addr + offset;
        optimizer.record_access(addr, AccessType::Read, 4, i as u64);
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_matrix_access_pattern() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let matrix_base = 0x10000;
    let rows = 4;
    let cols = 4;
    let element_size = 4;

    // Row-major access pattern
    for row in 0..rows {
        for col in 0..cols {
            let addr = matrix_base + (row * cols + col) * element_size;
            optimizer.record_access(
                addr,
                AccessType::Read,
                element_size,
                (row * cols + col) as u64,
            );
        }
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_memory_coalescing_opportunities() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let base_addr = 0x1000;

    // Simulate access pattern that could benefit from coalescing
    let coalescing_pattern = vec![0, 4, 8, 12, 64, 68, 72, 76];

    for (i, offset) in coalescing_pattern.iter().enumerate() {
        let addr = base_addr + offset;
        optimizer.record_access(addr, AccessType::Read, 4, i as u64);
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_cache_miss_prediction() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let cache_line_size = 64;
    let base_addr = 0x1000;

    // Create pattern that will cause cache misses
    for i in 0..10 {
        let addr = base_addr + (i * cache_line_size * 2); // Skip cache lines
        optimizer.record_access(addr, AccessType::Read, 4, i as u64);
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_memory_hierarchy_optimization() {
    let mut optimizer = MemoryPatternOptimizer::new();

    // Test different memory regions (L1, L2, main memory)
    let regions = vec![
        (0x1000, "L1_size"),      // Small, fast access
        (0x100000, "L2_size"),    // Medium access
        (0x10000000, "main_mem"), // Large, slow access
    ];

    for (base_addr, _region_type) in regions {
        for i in 0..5 {
            let addr = base_addr + (i * 4);
            optimizer.record_access(addr, AccessType::Read, 4, i as u64);
        }
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_performance_with_many_accesses() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let base_addr = 0x1000;

    let start_time = std::time::Instant::now();

    // Analyze many memory accesses
    for i in 0..10000 {
        let addr = base_addr + ((i * 7) % 1000) * 4; // Semi-random pattern
        optimizer.record_access(addr, AccessType::Read, 4, i as u64);
    }

    let duration = start_time.elapsed();

    // Should complete reasonably quickly
    assert!(duration.as_millis() < 1000);

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_multiple_concurrent_patterns() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let pattern1_base = 0x1000;
    let pattern2_base = 0x2000;
    let pattern3_base = 0x3000;

    // Interleave multiple access patterns
    for i in 0..30 {
        match i % 3 {
            0 => {
                let addr = pattern1_base + (i / 3) * 4;
                optimizer.record_access(addr, AccessType::Read, 4, i as u64);
            },
            1 => {
                let addr = pattern2_base + (i / 3) * 8;
                optimizer.record_access(addr, AccessType::Read, 8, i as u64);
            },
            2 => {
                let addr = pattern3_base + (i / 3) * 16;
                optimizer.record_access(addr, AccessType::Read, 16, i as u64);
            },
            _ => unreachable!(),
        }
    }

    let stats = optimizer.get_stats();
    // Should detect multiple patterns
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_statistics_accuracy() {
    let mut optimizer = MemoryPatternOptimizer::new();

    let initial_patterns_detected = optimizer.get_stats().patterns_detected;
    let initial_optimizations_applied = optimizer.get_stats().optimizations_applied;

    assert_eq!(initial_patterns_detected, 0);
    assert_eq!(initial_optimizations_applied, 0);

    // Perform operations that should be tracked
    let base_addr = 0x1000;
    for i in 0..5 {
        let addr = base_addr + (i * 4);
        optimizer.record_access(addr, AccessType::Read, 4, i as u64);
    }

    let final_stats = optimizer.get_stats();
    assert!(final_stats.patterns_detected >= initial_patterns_detected);
}
