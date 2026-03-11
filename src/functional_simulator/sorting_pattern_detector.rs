// Sorting Pattern Detector for Algorithm Pattern Recognition (v0.3.0)
//
// This module detects and optimizes common sorting algorithms like bubble sort
// and insertion sort for educational and performance purposes.

use std::collections::{HashMap, VecDeque};

/// Maximum number of sorting patterns to track
pub const MAX_SORTING_PATTERNS: usize = 32;

/// Sorting algorithm information
#[derive(Debug, Clone)]
pub struct SortingPattern {
    /// Pattern identifier
    pub id: u32,
    /// Algorithm type detected
    pub algorithm_type: SortingAlgorithm,
    /// Array base address
    pub array_base: u32,
    /// Array size in elements
    pub array_size: u32,
    /// Element size in bytes
    pub element_size: u32,
    /// Number of comparisons made
    pub comparisons: u32,
    /// Number of swaps made
    pub swaps: u32,
    /// Algorithm execution metrics
    pub metrics: SortingMetrics,
    /// Optimization opportunities
    pub optimizations: Vec<SortingOptimization>,
    /// Detection confidence
    pub confidence: f64,
}

/// Types of sorting algorithms
#[derive(Debug, Clone)]
pub enum SortingAlgorithm {
    /// Bubble sort algorithm
    BubbleSort {
        /// Number of passes completed
        passes: u32,
        /// Direction of sorting (ascending/descending)
        direction: SortDirection,
    },
    /// Insertion sort algorithm
    InsertionSort {
        /// Current insertion position
        position: u32,
        /// Direction of sorting
        direction: SortDirection,
    },
    /// Selection sort algorithm
    SelectionSort {
        /// Current selection pass
        pass: u32,
        /// Direction of sorting
        direction: SortDirection,
    },
    /// Unknown sorting pattern
    Unknown,
}

/// Sorting direction
#[derive(Debug, Clone)]
pub enum SortDirection {
    Ascending,
    Descending,
    Unknown,
}

/// Metrics for sorting algorithm execution
#[derive(Debug, Clone, Default)]
pub struct SortingMetrics {
    /// Time complexity (actual operations)
    pub time_complexity: f64,
    /// Space complexity (extra memory used)
    pub space_complexity: u32,
    /// Cache performance
    pub cache_efficiency: f64,
    /// Memory access patterns
    pub memory_accesses: u32,
    /// Branch prediction accuracy
    pub branch_accuracy: f64,
    /// Execution time estimate
    pub execution_time: u64,
}

/// Sorting optimization opportunities
#[derive(Debug, Clone)]
pub struct SortingOptimization {
    /// Type of optimization
    pub optimization_type: SortOptimizationType,
    /// Expected performance improvement
    pub improvement_factor: f64,
    /// Implementation difficulty
    pub difficulty: OptimizationDifficulty,
    /// Prerequisites for applying optimization
    pub prerequisites: Vec<String>,
}

/// Types of sorting optimizations
#[derive(Debug, Clone)]
pub enum SortOptimizationType {
    /// Early termination when array is sorted
    EarlyTermination,
    /// Reduce unnecessary comparisons
    ComparisonReduction,
    /// Optimize memory access patterns
    MemoryOptimization,
    /// Use more efficient algorithm
    AlgorithmUpgrade { suggested_algorithm: String },
    /// Vectorization of operations
    Vectorization,
    /// Cache-friendly reordering
    CacheFriendly,
}

/// Difficulty of implementing optimization
#[derive(Debug, Clone)]
pub enum OptimizationDifficulty {
    Easy,
    Medium,
    Hard,
    VeryHard,
}

/// State for pattern detection
#[derive(Debug)]
pub struct DetectionState {
    /// Recent memory accesses
    recent_accesses: VecDeque<MemoryAccess>,
    /// Comparison pattern tracking
    comparison_pattern: ComparisonPattern,
    /// Swap pattern tracking
    swap_pattern: SwapPattern,
    /// Current analysis context
    analysis_context: AnalysisContext,
}

/// Memory access information
#[derive(Debug, Clone)]
pub struct MemoryAccess {
    /// Memory address accessed
    pub address: u32,
    /// Type of access
    pub access_type: AccessType,
    /// Value read/written
    pub value: Option<u32>,
    /// Timestamp
    pub timestamp: u64,
}

/// Types of memory access
#[derive(Debug, Clone, Copy)]
pub enum AccessType {
    Read,
    Write,
    Compare,
}

/// Pattern of comparisons
#[derive(Debug, Default)]
pub struct ComparisonPattern {
    /// Recent comparison addresses
    comparisons: VecDeque<(u32, u32)>,
    /// Comparison direction preference
    #[allow(dead_code)]
    direction_hint: Option<SortDirection>,
    /// Nested loop detection
    #[allow(dead_code)]
    nested_loops: u32,
}

/// Pattern of swaps/moves
#[derive(Debug, Default)]
pub struct SwapPattern {
    /// Recent swap operations
    #[allow(dead_code)]
    swaps: VecDeque<(u32, u32)>,
    /// Adjacent element swaps (bubble sort indicator)
    adjacent_swaps: u32,
    /// Non-adjacent swaps
    distant_swaps: u32,
}

/// Analysis context
#[derive(Debug, Default)]
pub struct AnalysisContext {
    /// Suspected array base address
    array_base: Option<u32>,
    /// Suspected array size
    #[allow(dead_code)]
    array_size: Option<u32>,
    /// Element size (4 bytes for 32-bit integers)
    element_size: u32,
    /// Analysis confidence level
    confidence: f64,
}

/// Sorting pattern detector
pub struct SortingPatternDetector {
    /// Detected patterns
    patterns: HashMap<u32, SortingPattern>,
    /// Detection state
    state: DetectionState,
    /// Statistics
    stats: DetectionStats,
    /// Next pattern ID
    next_pattern_id: u32,
}

/// Detection statistics
#[derive(Debug, Default)]
pub struct DetectionStats {
    /// Total patterns detected
    pub patterns_detected: u32,
    /// Optimizations suggested
    pub optimizations_suggested: u32,
    /// Performance improvements achieved
    pub performance_improvements: f64,
    /// Detection accuracy
    pub detection_accuracy: f64,
}

impl SortingPatternDetector {
    /// Create new sorting pattern detector
    pub fn new() -> Self {
        Self {
            patterns: HashMap::new(),
            state: DetectionState {
                recent_accesses: VecDeque::new(),
                comparison_pattern: ComparisonPattern::default(),
                swap_pattern: SwapPattern::default(),
                analysis_context: AnalysisContext {
                    element_size: 4, // Default to 32-bit integers
                    confidence: 0.0,
                    array_base: None,
                    array_size: None,
                },
            },
            stats: DetectionStats::default(),
            next_pattern_id: 1,
        }
    }

    /// Analyze memory access for sorting patterns
    pub fn analyze_access(
        &mut self,
        address: u32,
        access_type: AccessType,
        value: Option<u32>,
        timestamp: u64,
    ) -> Option<SortingPattern> {
        let access = MemoryAccess {
            address,
            access_type,
            value,
            timestamp,
        };

        // Add to recent accesses
        self.state.recent_accesses.push_back(access);
        if self.state.recent_accesses.len() > 50 {
            self.state.recent_accesses.pop_front();
        }

        // Update analysis context
        self.update_analysis_context(address);

        // Detect patterns based on access type
        match access_type {
            AccessType::Compare => self.analyze_comparison(address, timestamp),
            AccessType::Write => self.analyze_swap(address, value, timestamp),
            AccessType::Read => self.analyze_read(address, timestamp),
        }
    }

    /// Analyze comparison operation
    fn analyze_comparison(&mut self, address: u32, _timestamp: u64) -> Option<SortingPattern> {
        // Try to detect array access pattern
        if let Some(base) = self.state.analysis_context.array_base {
            let index = (address - base) / self.state.analysis_context.element_size;

            // Look for nested loop patterns (bubble sort signature)
            if self.detect_nested_comparison_pattern(index) {
                return self.create_bubble_sort_pattern();
            }

            // Look for insertion pattern
            if self.detect_insertion_pattern(index) {
                return self.create_insertion_sort_pattern();
            }
        }

        None
    }

    /// Analyze swap operation
    fn analyze_swap(
        &mut self,
        address: u32,
        value: Option<u32>,
        _timestamp: u64,
    ) -> Option<SortingPattern> {
        if let (Some(base), Some(_array_value)) = (self.state.analysis_context.array_base, value) {
            let index = (address - base) / self.state.analysis_context.element_size;

            // Track swap pattern
            if let Some(last_access) = self.state.recent_accesses.iter().rev().nth(1) {
                if let AccessType::Write = last_access.access_type {
                    let last_index =
                        (last_access.address - base) / self.state.analysis_context.element_size;

                    // Check if this is an adjacent swap (bubble sort)
                    if (index as i32 - last_index as i32).abs() == 1 {
                        self.state.swap_pattern.adjacent_swaps += 1;

                        if self.state.swap_pattern.adjacent_swaps >= 3 {
                            return self.create_bubble_sort_pattern();
                        }
                    }
                }
            }
        }

        None
    }

    /// Analyze read operation
    fn analyze_read(&mut self, address: u32, _timestamp: u64) -> Option<SortingPattern> {
        // Update context and check for array access patterns
        self.update_analysis_context(address);
        None
    }

    /// Detect nested comparison pattern (bubble sort indicator)
    fn detect_nested_comparison_pattern(&mut self, index: u32) -> bool {
        // Simple heuristic: if we see repeated comparisons in a nested pattern
        self.state
            .comparison_pattern
            .comparisons
            .push_back((index, index + 1));
        if self.state.comparison_pattern.comparisons.len() > 10 {
            self.state.comparison_pattern.comparisons.pop_front();
        }

        // Check for bubble sort pattern: (i,i+1) comparisons in nested loops
        let adjacent_comparisons = self
            .state
            .comparison_pattern
            .comparisons
            .iter()
            .filter(|(a, b)| b > a && b - a == 1)
            .count();

        adjacent_comparisons >= 5 // Threshold for detection
    }

    /// Detect insertion pattern
    fn detect_insertion_pattern(&mut self, _index: u32) -> bool {
        // Insertion sort has different comparison pattern:
        // comparisons that move backwards through the array.
        // We check the existing comparison entries without adding new ones
        // (detect_nested_comparison_pattern already adds to the deque).
        let backwards_comparisons = self
            .state
            .comparison_pattern
            .comparisons
            .iter()
            .filter(|(a, b)| a > b)
            .count();

        backwards_comparisons >= 3 // Threshold for insertion sort
    }

    /// Create bubble sort pattern
    fn create_bubble_sort_pattern(&mut self) -> Option<SortingPattern> {
        let pattern_id = self.next_pattern_id;
        self.next_pattern_id += 1;

        let array_base = self.state.analysis_context.array_base?;
        let array_size = self.estimate_array_size();

        let mut pattern = SortingPattern {
            id: pattern_id,
            algorithm_type: SortingAlgorithm::BubbleSort {
                passes: 1,
                direction: SortDirection::Ascending,
            },
            array_base,
            array_size,
            element_size: self.state.analysis_context.element_size,
            comparisons: self.state.comparison_pattern.comparisons.len() as u32,
            swaps: self.state.swap_pattern.adjacent_swaps,
            metrics: SortingMetrics::default(),
            optimizations: Vec::new(),
            confidence: 0.8,
        };

        // Calculate metrics
        self.calculate_bubble_sort_metrics(&mut pattern);

        // Generate optimizations
        self.generate_bubble_sort_optimizations(&mut pattern);

        // Store pattern
        self.patterns.insert(pattern_id, pattern.clone());
        self.stats.patterns_detected += 1;

        log::info!(
            "Detected bubble sort pattern: array_base=0x{:08X}, size={}",
            array_base,
            array_size
        );

        Some(pattern)
    }

    /// Create insertion sort pattern
    fn create_insertion_sort_pattern(&mut self) -> Option<SortingPattern> {
        let pattern_id = self.next_pattern_id;
        self.next_pattern_id += 1;

        let array_base = self.state.analysis_context.array_base?;
        let array_size = self.estimate_array_size();

        let mut pattern = SortingPattern {
            id: pattern_id,
            algorithm_type: SortingAlgorithm::InsertionSort {
                position: 1,
                direction: SortDirection::Ascending,
            },
            array_base,
            array_size,
            element_size: self.state.analysis_context.element_size,
            comparisons: self.state.comparison_pattern.comparisons.len() as u32,
            swaps: self.state.swap_pattern.adjacent_swaps + self.state.swap_pattern.distant_swaps,
            metrics: SortingMetrics::default(),
            optimizations: Vec::new(),
            confidence: 0.75,
        };

        // Calculate metrics
        self.calculate_insertion_sort_metrics(&mut pattern);

        // Generate optimizations
        self.generate_insertion_sort_optimizations(&mut pattern);

        // Store pattern
        self.patterns.insert(pattern_id, pattern.clone());
        self.stats.patterns_detected += 1;

        log::info!(
            "Detected insertion sort pattern: array_base=0x{:08X}, size={}",
            array_base,
            array_size
        );

        Some(pattern)
    }

    /// Calculate bubble sort metrics
    fn calculate_bubble_sort_metrics(&self, pattern: &mut SortingPattern) {
        let n = pattern.array_size as f64;

        // Bubble sort time complexity: O(n²)
        pattern.metrics.time_complexity = n * n;
        pattern.metrics.space_complexity = 0; // In-place
        pattern.metrics.cache_efficiency = 0.8; // Good spatial locality
        pattern.metrics.memory_accesses = (n * n * 2.0) as u32; // Read + write for each comparison
        pattern.metrics.branch_accuracy = 0.5; // Random for unsorted data
        pattern.metrics.execution_time = (n * n * 10.0) as u64; // Estimated cycles
    }

    /// Calculate insertion sort metrics
    fn calculate_insertion_sort_metrics(&self, pattern: &mut SortingPattern) {
        let n = pattern.array_size as f64;

        // Insertion sort time complexity: O(n²) worst case, O(n) best case
        pattern.metrics.time_complexity = n * n / 2.0; // Average case
        pattern.metrics.space_complexity = 0; // In-place
        pattern.metrics.cache_efficiency = 0.9; // Excellent spatial locality
        pattern.metrics.memory_accesses = (n * n) as u32;
        pattern.metrics.branch_accuracy = 0.6; // Better than bubble sort
        pattern.metrics.execution_time = (n * n * 8.0) as u64; // More efficient than bubble sort
    }

    /// Generate bubble sort optimizations
    fn generate_bubble_sort_optimizations(&self, pattern: &mut SortingPattern) {
        // Early termination optimization
        pattern.optimizations.push(SortingOptimization {
            optimization_type: SortOptimizationType::EarlyTermination,
            improvement_factor: 2.0, // Can improve by up to 2x for nearly sorted data
            difficulty: OptimizationDifficulty::Easy,
            prerequisites: vec!["Add flag to detect if any swaps were made".to_string()],
        });

        // Algorithm upgrade suggestion
        pattern.optimizations.push(SortingOptimization {
            optimization_type: SortOptimizationType::AlgorithmUpgrade {
                suggested_algorithm: "QuickSort or MergeSort".to_string(),
            },
            improvement_factor: pattern.array_size as f64 / 2.0, // Much better for large arrays
            difficulty: OptimizationDifficulty::Medium,
            prerequisites: vec!["Array size > 20 elements".to_string()],
        });
    }

    /// Generate insertion sort optimizations
    fn generate_insertion_sort_optimizations(&self, pattern: &mut SortingPattern) {
        // Memory access optimization
        pattern.optimizations.push(SortingOptimization {
            optimization_type: SortOptimizationType::MemoryOptimization,
            improvement_factor: 1.2, // 20% improvement
            difficulty: OptimizationDifficulty::Easy,
            prerequisites: vec!["Optimize inner loop memory access".to_string()],
        });

        // Binary search optimization for insertion point
        pattern.optimizations.push(SortingOptimization {
            optimization_type: SortOptimizationType::ComparisonReduction,
            improvement_factor: 1.5, // Reduce comparisons significantly
            difficulty: OptimizationDifficulty::Medium,
            prerequisites: vec!["Use binary search to find insertion point".to_string()],
        });
    }

    /// Update analysis context based on memory access
    fn update_analysis_context(&mut self, address: u32) {
        // Try to detect array base address
        if self.state.analysis_context.array_base.is_none() {
            // Simple heuristic: round down to nearest alignment boundary
            let aligned_base = address & !(0x3F); // 64-byte aligned
            self.state.analysis_context.array_base = Some(aligned_base);
        }

        // Update confidence based on access patterns
        if self.state.recent_accesses.len() > 10 {
            self.state.analysis_context.confidence = 0.7;
        }
    }

    /// Estimate array size based on access pattern
    fn estimate_array_size(&self) -> u32 {
        if let Some(base) = self.state.analysis_context.array_base {
            let max_offset = self
                .state
                .recent_accesses
                .iter()
                .map(|access| access.address.saturating_sub(base))
                .max()
                .unwrap_or(0);

            (max_offset / self.state.analysis_context.element_size) + 1
        } else {
            10 // Default estimate
        }
    }

    /// Get all detected patterns
    pub fn get_patterns(&self) -> &HashMap<u32, SortingPattern> {
        &self.patterns
    }

    /// Get detection statistics
    pub fn get_stats(&self) -> &DetectionStats {
        &self.stats
    }

    /// Reset detector state
    pub fn reset(&mut self) {
        self.patterns.clear();
        self.state = DetectionState {
            recent_accesses: VecDeque::new(),
            comparison_pattern: ComparisonPattern::default(),
            swap_pattern: SwapPattern::default(),
            analysis_context: AnalysisContext {
                element_size: 4,
                confidence: 0.0,
                array_base: None,
                array_size: None,
            },
        };
        self.next_pattern_id = 1;
    }
}

impl Default for SortingPatternDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detector_creation() {
        let detector = SortingPatternDetector::new();
        assert_eq!(detector.get_stats().patterns_detected, 0);
    }

    #[test]
    fn test_bubble_sort_detection() {
        let mut detector = SortingPatternDetector::new();

        // Simulate bubble sort memory access pattern
        let base_addr = 0x1000;

        // First pass of bubble sort
        for i in 0..5 {
            for j in 0..4 - i {
                let addr1 = base_addr + j * 4;
                let addr2 = base_addr + (j + 1) * 4;

                // Compare adjacent elements
                detector.analyze_access(
                    addr1,
                    AccessType::Compare,
                    Some(j * 10),
                    i as u64 * 10 + j as u64,
                );
                detector.analyze_access(
                    addr2,
                    AccessType::Compare,
                    Some((j + 1) * 10),
                    i as u64 * 10 + j as u64 + 1,
                );

                // Swap if needed
                if j % 2 == 0 {
                    // Simulate some swaps
                    detector.analyze_access(
                        addr1,
                        AccessType::Write,
                        Some((j + 1) * 10),
                        i as u64 * 10 + j as u64 + 2,
                    );
                    detector.analyze_access(
                        addr2,
                        AccessType::Write,
                        Some(j * 10),
                        i as u64 * 10 + j as u64 + 3,
                    );
                }
            }
        }

        assert!(detector.get_stats().patterns_detected > 0);
        assert!(!detector.get_patterns().is_empty());

        // Check that bubble sort was detected
        let patterns: Vec<_> = detector.get_patterns().values().collect();
        if let SortingAlgorithm::BubbleSort { .. } = patterns[0].algorithm_type {
            assert!(true);
        } else {
            panic!("Expected bubble sort pattern");
        }
    }
}
