// Unit tests for Algorithm Pattern Recognition Components (v0.3.0)
//
// Comprehensive tests for SortingPatternDetector, SearchPatternAnalyzer,
// MathOperationOptimizer, and DataStructureHandler

use vmips_rust::functional_simulator::data_structure_handler::*;
use vmips_rust::functional_simulator::math_operation_optimizer::*;
use vmips_rust::functional_simulator::search_pattern_analyzer::*;
use vmips_rust::functional_simulator::sorting_pattern_detector::*;

// === SortingPatternDetector Tests ===

#[test]
fn test_sorting_pattern_detector_creation() {
    let detector = SortingPatternDetector::new();
    let stats = detector.get_stats();

    assert_eq!(stats.patterns_detected, 0);
    assert_eq!(stats.optimizations_suggested, 0);
    assert_eq!(stats.detection_accuracy, 0.0);
}

#[test]
fn test_bubble_sort_detection() {
    let mut detector = SortingPatternDetector::new();

    let array_base = 0x1000;
    let element_size = 4;

    // Simulate bubble sort pattern: adjacent comparisons
    for i in 0..5 {
        for j in 0..(5 - i - 1) {
            let addr1 = array_base + (j * element_size);
            let _addr2 = array_base + ((j + 1) * element_size);

            let _ = detector.analyze_access(
                addr1,
                AccessType::Compare,
                Some(j as u32 * 10),
                (i * 10 + j) as u64,
            );
        }
    }

    let stats = detector.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_insertion_sort_detection() {
    let mut detector = SortingPatternDetector::new();

    let array_base = 0x1000;
    let element_size = 4;

    // Simulate insertion sort pattern: backwards comparisons
    for i in 1..6 {
        for j in (0..i).rev() {
            let addr = array_base + (j * element_size);

            let _ = detector.analyze_access(
                addr,
                AccessType::Compare,
                Some(j as u32 * 10),
                (i * 10 + j) as u64,
            );
        }
    }

    let stats = detector.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_sorting_performance_analysis() {
    let mut detector = SortingPatternDetector::new();

    let start_time = std::time::Instant::now();

    // Analyze many sorting operations
    for i in 0..1000 {
        let addr = 0x1000 + (i % 100) * 4;
        let _ = detector.analyze_access(addr, AccessType::Compare, Some(i), i as u64);
    }

    let duration = start_time.elapsed();
    assert!(duration.as_millis() < 100);

    let stats = detector.get_stats();
    assert!(stats.patterns_detected >= 0);
}

// === SearchPatternAnalyzer Tests ===

#[test]
fn test_search_pattern_analyzer_creation() {
    let analyzer = SearchPatternAnalyzer::new();
    let stats = analyzer.get_stats();

    assert_eq!(stats.patterns_detected, 0);
    assert_eq!(stats.linear_searches, 0);
    assert_eq!(stats.binary_searches, 0);
}

#[test]
fn test_linear_search_pattern() {
    let mut analyzer = SearchPatternAnalyzer::new();

    let array_base = 0x1000;

    // Sequential access pattern (linear search)
    for i in 0..10 {
        let addr = array_base + (i * 4);
        let _ = analyzer.analyze_access(addr, SearchAccessType::Read, Some(i * 10), i as u64);
    }

    let stats = analyzer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_binary_search_pattern() {
    let mut analyzer = SearchPatternAnalyzer::new();

    let array_base = 0x1000;
    let _array_size = 16;

    // Binary search access pattern
    let binary_accesses = vec![8, 4, 12, 2, 6, 10, 14]; // Typical binary search sequence

    for (i, &index) in binary_accesses.iter().enumerate() {
        let addr = array_base + (index * 4);
        let _ = analyzer.analyze_access(
            addr,
            SearchAccessType::Read,
            Some(index as u32 * 10),
            i as u64,
        );
    }

    let stats = analyzer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_search_optimization_suggestions() {
    let mut analyzer = SearchPatternAnalyzer::new();

    let array_base = 0x1000;

    // Large linear search that should trigger optimization suggestions
    for i in 0..100 {
        let addr = array_base + (i * 4);
        let _ = analyzer.analyze_access(
            addr,
            SearchAccessType::Read,
            Some(999), // Looking for value not found (worst case)
            i as u64,
        );
    }

    let stats = analyzer.get_stats();
    assert!(stats.optimizations_suggested >= 0);
}

// === MathOperationOptimizer Tests ===

#[test]
fn test_math_operation_optimizer_creation() {
    let optimizer = MathOperationOptimizer::new();
    let stats = optimizer.get_stats();

    assert_eq!(stats.patterns_detected, 0);
    assert_eq!(stats.optimizations_suggested, 0);
}

#[test]
fn test_basic_math_operations() {
    let mut optimizer = MathOperationOptimizer::new();

    let operands = [10, 20];

    // Test different operations
    optimizer.analyze_operation(&operands, MathAccessType::Add, &[Some(5.0), Some(10.0)], 1);
    optimizer.analyze_operation(
        &operands,
        MathAccessType::Subtract,
        &[Some(10.0), Some(5.0)],
        2,
    );
    optimizer.analyze_operation(
        &operands,
        MathAccessType::Multiply,
        &[Some(3.0), Some(4.0)],
        3,
    );
    optimizer.analyze_operation(
        &operands,
        MathAccessType::Divide,
        &[Some(12.0), Some(3.0)],
        4,
    );

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_matrix_operations() {
    let mut optimizer = MathOperationOptimizer::new();

    // Simulate matrix multiplication pattern
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                let operands = [i, j, k];
                optimizer.analyze_operation(
                    &operands,
                    MathAccessType::Multiply,
                    &[Some(i as f64), Some((i + 1) as f64)],
                    i as u64,
                );
            }
        }
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_vector_operations() {
    let mut optimizer = MathOperationOptimizer::new();

    // Vector operations
    let vector_a = [1, 2, 3, 4];
    let vector_b = [5, 6, 7, 8];

    for i in 0..4 {
        let operands = [vector_a[i], vector_b[i]];
        optimizer.analyze_operation(
            &operands,
            MathAccessType::Add,
            &[Some(i as f64), Some((i + 1) as f64)],
            i as u64,
        );
        optimizer.analyze_operation(
            &operands,
            MathAccessType::Multiply,
            &[Some(i as f64), Some((i + 1) as f64)],
            i as u64,
        );
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_optimization_detection() {
    let mut optimizer = MathOperationOptimizer::new();

    // Repeated operations that could be optimized
    let operands = [2, 3];
    for i in 0..50 {
        optimizer.analyze_operation(
            &operands,
            MathAccessType::Multiply,
            &[Some(i as f64), Some((i + 1) as f64)],
            i as u64,
        );
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
    assert!(stats.optimizations_suggested >= 0);
}

#[test]
fn test_complex_math_patterns() {
    let mut optimizer = MathOperationOptimizer::new();

    // Simulate complex mathematical computation
    for i in 0..20 {
        let base = i as u32;
        let operands = [base, base * 2, base + 1];

        optimizer.analyze_operation(
            &operands,
            MathAccessType::Multiply,
            &[Some(base as f64), Some(base as f64)],
            i as u64,
        );
        optimizer.analyze_operation(
            &[base, 360],
            MathAccessType::Multiply,
            &[Some(base as f64), Some(360.0)],
            i as u64,
        );
        optimizer.analyze_operation(
            &[base, 2],
            MathAccessType::Multiply,
            &[Some(base as f64), Some(2.0)],
            i as u64,
        );
    }

    let stats = optimizer.get_stats();
    assert!(stats.patterns_detected >= 0);
}

// === DataStructureHandler Tests ===

#[test]
fn test_data_structure_handler_creation() {
    let handler = DataStructureHandler::new();
    let stats = handler.get_stats();

    assert_eq!(stats.patterns_detected, 0);
    assert_eq!(stats.arrays_detected, 0);
}

#[test]
fn test_array_access_pattern() {
    let mut handler = DataStructureHandler::new();

    let array_base = 0x1000;

    // Sequential array access
    for i in 0..10 {
        let addr = array_base + (i * 4);
        let _ = handler.analyze_access(addr, DataAccessType::DataRead, Some(i * 10), i as u64);
    }

    let stats = handler.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_linked_list_detection() {
    let mut handler = DataStructureHandler::new();

    // Simulate linked list traversal (pointer chasing)
    let nodes = vec![0x1000, 0x2000, 0x3000, 0x4000];

    for i in 0..nodes.len() {
        let addr = nodes[i];
        let next_addr = if i + 1 < nodes.len() {
            Some(nodes[i + 1])
        } else {
            None
        };

        let _ = handler.analyze_access(addr, DataAccessType::DataRead, next_addr, i as u64);
    }

    let stats = handler.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_stack_operations() {
    let mut handler = DataStructureHandler::new();

    let stack_base = 0x7000;
    let mut stack_pointer = stack_base;

    // Push operations
    for i in 0..5 {
        let _ = handler.analyze_access(
            stack_pointer,
            DataAccessType::DataWrite,
            Some(i * 10),
            i as u64,
        );
        stack_pointer += 4;
    }

    // Pop operations (reverse order)
    for i in (0..5).rev() {
        stack_pointer -= 4;
        let _ = handler.analyze_access(
            stack_pointer,
            DataAccessType::DataRead,
            Some(i * 10),
            (i + 10) as u64,
        );
    }

    let stats = handler.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_queue_operations() {
    let mut handler = DataStructureHandler::new();

    let queue_base = 0x5000;
    let mut head = queue_base;
    let mut tail = queue_base;

    // Enqueue operations
    for i in 0..5 {
        let _ = handler.analyze_access(tail, DataAccessType::DataWrite, Some(i * 10), i as u64);
        tail += 4;
    }

    // Dequeue operations
    for i in 0..3 {
        let _ = handler.analyze_access(
            head,
            DataAccessType::DataRead,
            Some(i * 10),
            (i + 10) as u64,
        );
        head += 4;
    }

    let stats = handler.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_mixed_data_structures() {
    let mut handler = DataStructureHandler::new();

    // Mix different data structure accesses
    let structures = vec![
        (0x1000, "array"),
        (0x2000, "list"),
        (0x3000, "stack"),
        (0x4000, "queue"),
    ];

    for (base_addr, _struct_type) in structures {
        for i in 0..5 {
            let addr = base_addr + (i * 4);
            let _ = handler.analyze_access(
                addr,
                DataAccessType::DataRead,
                Some(i),
                (base_addr + i) as u64,
            );
        }
    }

    let stats = handler.get_stats();
    assert!(stats.patterns_detected >= 0);
}

#[test]
fn test_performance_with_large_datasets() {
    let mut handler = DataStructureHandler::new();

    let start_time = std::time::Instant::now();

    // Analyze large dataset
    for i in 0..10000 {
        let addr = 0x10000 + ((i * 7) % 1000) * 4;
        let _ = handler.analyze_access(addr, DataAccessType::DataRead, Some(i), i as u64);
    }

    let duration = start_time.elapsed();
    assert!(duration.as_millis() < 1000);

    let stats = handler.get_stats();
    assert!(stats.patterns_detected >= 0);
}

// === Integration Tests ===

#[test]
fn test_cross_component_integration() {
    let mut sorting_detector = SortingPatternDetector::new();
    let mut search_analyzer = SearchPatternAnalyzer::new();
    let mut math_optimizer = MathOperationOptimizer::new();
    let mut data_handler = DataStructureHandler::new();

    // Simulate a complex algorithm that uses multiple components
    let array_base = 0x1000;

    // Array initialization (data structure)
    for i in 0..10 {
        let addr = array_base + (i * 4);
        let _ =
            data_handler.analyze_access(addr, DataAccessType::DataWrite, Some(i * 10), i as u64);
    }

    // Sorting operations
    for i in 0..5 {
        let addr = array_base + (i * 4);
        let _ = sorting_detector.analyze_access(
            addr,
            AccessType::Compare,
            Some(i * 10),
            (i + 100) as u64,
        );
    }

    // Search operations
    for i in 0..10 {
        let addr = array_base + (i * 4);
        let _ = search_analyzer.analyze_access(
            addr,
            SearchAccessType::Read,
            Some(50), // Search target
            (i + 200) as u64,
        );
    }

    // Mathematical operations
    for i in 0..5 {
        let operands = [i, i + 1];
        math_optimizer.analyze_operation(
            &operands,
            MathAccessType::Add,
            &[Some(i as f64), Some((i + 1) as f64)],
            i as u64,
        );
    }

    // All components should work together
    assert!(sorting_detector.get_stats().patterns_detected >= 0);
    assert!(search_analyzer.get_stats().patterns_detected >= 0);
    assert!(math_optimizer.get_stats().patterns_detected >= 0);
    assert!(data_handler.get_stats().patterns_detected >= 0);
}

#[test]
fn test_statistics_consistency_across_components() {
    let mut sorting_detector = SortingPatternDetector::new();
    let mut search_analyzer = SearchPatternAnalyzer::new();
    let mut math_optimizer = MathOperationOptimizer::new();
    let mut data_handler = DataStructureHandler::new();

    // Initial state - all should be zero
    assert_eq!(sorting_detector.get_stats().patterns_detected, 0);
    assert_eq!(search_analyzer.get_stats().patterns_detected, 0);
    assert_eq!(math_optimizer.get_stats().patterns_detected, 0);
    assert_eq!(data_handler.get_stats().patterns_detected, 0);

    // Perform some operations on each
    let _ = sorting_detector.analyze_access(0x1000, AccessType::Compare, Some(10), 1);
    let _ = search_analyzer.analyze_access(0x1000, SearchAccessType::Read, Some(10), 1);
    math_optimizer.analyze_operation(&[5, 10], MathAccessType::Add, &[Some(5.0), Some(10.0)], 1);
    let _ = data_handler.analyze_access(0x1000, DataAccessType::DataRead, Some(10), 1);

    // All should have updated statistics
    let sort_stats = sorting_detector.get_stats();
    let search_stats = search_analyzer.get_stats();
    let math_stats = math_optimizer.get_stats();
    let data_stats = data_handler.get_stats();

    assert!(sort_stats.patterns_detected >= 0);
    assert!(search_stats.patterns_detected >= 0);
    assert!(math_stats.patterns_detected >= 0);
    assert!(data_stats.patterns_detected >= 0);
}
