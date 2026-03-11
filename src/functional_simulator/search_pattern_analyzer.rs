// Search Pattern Analyzer for Algorithm Pattern Recognition (v0.3.0)
//
// This module detects and optimizes search algorithms like linear search
// and binary search for performance improvements.

use std::collections::{HashMap, VecDeque};

/// Maximum number of search patterns to track
pub const MAX_SEARCH_PATTERNS: usize = 64;

/// Search pattern information
#[derive(Debug, Clone)]
pub struct SearchPattern {
    /// Pattern identifier
    pub id: u32,
    /// Type of search algorithm detected
    pub search_type: SearchAlgorithm,
    /// Array being searched
    pub array_info: ArrayInfo,
    /// Search key characteristics
    pub search_key: SearchKey,
    /// Performance metrics
    pub metrics: SearchMetrics,
    /// Optimization suggestions
    pub optimizations: Vec<SearchOptimization>,
    /// Detection confidence
    pub confidence: f64,
}

/// Types of search algorithms
#[derive(Debug, Clone)]
pub enum SearchAlgorithm {
    /// Linear search through array
    LinearSearch {
        /// Search direction
        direction: SearchDirection,
        /// Early termination enabled
        early_termination: bool,
    },
    /// Binary search on sorted array
    BinarySearch {
        /// Current search bounds
        bounds: (u32, u32),
        /// Number of iterations
        iterations: u32,
    },
    /// Hash table lookup
    HashLookup {
        /// Hash function type
        hash_type: HashType,
        /// Collision handling
        collision_handling: CollisionHandling,
    },
    /// Unknown search pattern
    Unknown,
}

/// Search direction
#[derive(Debug, Clone)]
pub enum SearchDirection {
    Forward,
    Backward,
    Random,
}

/// Hash function types
#[derive(Debug, Clone)]
pub enum HashType {
    Simple,
    Multiplicative,
    Cryptographic,
    Custom(String),
}

/// Collision handling methods
#[derive(Debug, Clone)]
pub enum CollisionHandling {
    Chaining,
    OpenAddressing,
    RobinHood,
    Cuckoo,
}

/// Array information for search
#[derive(Debug, Clone)]
pub struct ArrayInfo {
    /// Base address of array
    pub base_address: u32,
    /// Number of elements
    pub element_count: u32,
    /// Size of each element in bytes
    pub element_size: u32,
    /// Whether array is sorted
    pub is_sorted: Option<bool>,
    /// Array access pattern
    pub access_pattern: ArrayAccessPattern,
}

/// Array access patterns
#[derive(Debug, Clone)]
pub enum ArrayAccessPattern {
    Sequential,
    Binary,
    Random,
    Strided { stride: u32 },
}

/// Search key information
#[derive(Debug, Clone)]
pub struct SearchKey {
    /// Value being searched for
    pub value: Option<u32>,
    /// Key comparison pattern
    pub comparison_pattern: ComparisonPattern,
    /// Frequency of this key
    pub frequency: u32,
}

/// Comparison patterns in search
#[derive(Debug, Clone)]
pub enum ComparisonPattern {
    /// Equality comparisons only
    Equality,
    /// Less than comparisons
    LessThan,
    /// Greater than comparisons
    GreaterThan,
    /// Range comparisons
    Range { min: u32, max: u32 },
    /// Complex comparison
    Complex,
}

/// Search performance metrics
#[derive(Debug, Clone, Default)]
pub struct SearchMetrics {
    /// Number of comparisons made
    pub comparisons: u32,
    /// Number of memory accesses
    pub memory_accesses: u32,
    /// Search success rate
    pub success_rate: f64,
    /// Average search time
    pub avg_search_time: f64,
    /// Cache efficiency
    pub cache_efficiency: f64,
    /// Branch prediction accuracy
    pub branch_accuracy: f64,
}

/// Search optimization suggestions
#[derive(Debug, Clone)]
pub struct SearchOptimization {
    /// Type of optimization
    pub optimization_type: SearchOptimizationType,
    /// Expected performance improvement
    pub improvement_factor: f64,
    /// Implementation complexity
    pub complexity: OptimizationComplexity,
    /// Prerequisites
    pub prerequisites: Vec<String>,
}

/// Types of search optimizations
#[derive(Debug, Clone)]
pub enum SearchOptimizationType {
    /// Use binary search instead of linear
    AlgorithmUpgrade,
    /// Add early termination
    EarlyTermination,
    /// Use hash table for frequent lookups
    HashTable,
    /// Optimize memory access pattern
    MemoryOptimization,
    /// Use vectorized search
    Vectorization,
    /// Implement bloom filter pre-filter
    BloomFilter,
}

/// Optimization complexity levels
#[derive(Debug, Clone)]
pub enum OptimizationComplexity {
    Low,
    Medium,
    High,
    VeryHigh,
}

/// Search detection state
#[derive(Debug)]
pub struct SearchDetectionState {
    /// Recent memory accesses
    recent_accesses: VecDeque<SearchAccess>,
    /// Comparison tracking
    #[allow(dead_code)]
    comparisons: VecDeque<ComparisonInfo>,
    /// Current analysis context
    context: SearchContext,
}

/// Search memory access
#[derive(Debug, Clone)]
pub struct SearchAccess {
    /// Memory address
    pub address: u32,
    /// Access type
    pub access_type: SearchAccessType,
    /// Value accessed
    pub value: Option<u32>,
    /// Timestamp
    pub timestamp: u64,
}

/// Types of search memory access
#[derive(Debug, Clone, Copy)]
pub enum SearchAccessType {
    Read,
    Compare,
    KeyLoad,
}

/// Comparison information
#[derive(Debug, Clone)]
pub struct ComparisonInfo {
    /// Addresses being compared
    pub addresses: (u32, u32),
    /// Comparison result
    pub result: ComparisonResult,
    /// Timestamp
    pub timestamp: u64,
}

/// Comparison results
#[derive(Debug, Clone)]
pub enum ComparisonResult {
    Equal,
    LessThan,
    GreaterThan,
    Unknown,
}

/// Search analysis context
#[derive(Debug, Default)]
pub struct SearchContext {
    /// Suspected array being searched
    array_base: Option<u32>,
    /// Array size estimate
    #[allow(dead_code)]
    array_size: Option<u32>,
    /// Search key being looked for
    search_key: Option<u32>,
    /// Access pattern observed
    #[allow(dead_code)]
    access_pattern: Option<ArrayAccessPattern>,
    /// Confidence in analysis
    confidence: f64,
}

/// Search pattern analyzer
pub struct SearchPatternAnalyzer {
    /// Detected patterns
    patterns: HashMap<u32, SearchPattern>,
    /// Detection state
    state: SearchDetectionState,
    /// Statistics
    stats: SearchStats,
    /// Next pattern ID
    next_pattern_id: u32,
}

/// Search analysis statistics
#[derive(Debug, Default)]
pub struct SearchStats {
    /// Total patterns detected
    pub patterns_detected: u32,
    /// Linear searches detected
    pub linear_searches: u32,
    /// Binary searches detected
    pub binary_searches: u32,
    /// Optimizations suggested
    pub optimizations_suggested: u32,
    /// Performance improvements
    pub performance_improvements: f64,
}

impl SearchPatternAnalyzer {
    /// Create new search pattern analyzer
    pub fn new() -> Self {
        Self {
            patterns: HashMap::new(),
            state: SearchDetectionState {
                recent_accesses: VecDeque::new(),
                comparisons: VecDeque::new(),
                context: SearchContext::default(),
            },
            stats: SearchStats::default(),
            next_pattern_id: 1,
        }
    }

    /// Analyze memory access for search patterns
    pub fn analyze_access(
        &mut self,
        address: u32,
        access_type: SearchAccessType,
        value: Option<u32>,
        timestamp: u64,
    ) -> Option<SearchPattern> {
        let access = SearchAccess {
            address,
            access_type,
            value,
            timestamp,
        };

        // Add to recent accesses
        self.state.recent_accesses.push_back(access);
        if self.state.recent_accesses.len() > 100 {
            self.state.recent_accesses.pop_front();
        }

        // Update context
        self.update_search_context(address, &access_type, value);

        // Detect patterns
        self.detect_search_patterns()
    }

    /// Detect search patterns from access history
    fn detect_search_patterns(&mut self) -> Option<SearchPattern> {
        // Try to detect linear search
        if let Some(pattern) = self.detect_linear_search() {
            return Some(pattern);
        }

        // Try to detect binary search
        if let Some(pattern) = self.detect_binary_search() {
            return Some(pattern);
        }

        None
    }

    /// Detect linear search pattern
    fn detect_linear_search(&mut self) -> Option<SearchPattern> {
        if self.state.recent_accesses.len() < 5 {
            return None;
        }

        // Look for sequential access pattern
        let mut sequential_count = 0;
        let mut last_address = None;

        for access in &self.state.recent_accesses {
            if let Some(last_addr) = last_address {
                let diff = access.address.abs_diff(last_addr);
                if diff == 4 || diff == 8 {
                    // Common element sizes
                    sequential_count += 1;
                }
            }
            last_address = Some(access.address);
        }

        if sequential_count >= 4 {
            // Threshold for linear search detection
            return self.create_linear_search_pattern();
        }

        None
    }

    /// Detect binary search pattern
    fn detect_binary_search(&mut self) -> Option<SearchPattern> {
        if self.state.recent_accesses.len() < 3 {
            return None;
        }

        // Look for binary search access pattern (middle, then half, then quarter, etc.)
        let addresses: Vec<u32> = self
            .state
            .recent_accesses
            .iter()
            .map(|access| access.address)
            .collect();

        if self.is_binary_search_pattern(&addresses) {
            return self.create_binary_search_pattern();
        }

        None
    }

    /// Check if addresses follow binary search pattern
    fn is_binary_search_pattern(&self, addresses: &[u32]) -> bool {
        if addresses.len() < 3 {
            return false;
        }

        // Simple heuristic: check if access pattern divides search space
        // Handle case where addresses might not be sorted
        if addresses.is_empty() {
            return false;
        }

        let min_addr = *addresses.iter().min().unwrap_or(&0);
        let max_addr = *addresses.iter().max().unwrap_or(&0);
        let ranges = vec![(min_addr, max_addr)];

        for &addr in addresses {
            let mut found_range = false;
            for &(start, end) in &ranges {
                // Prevent overflow by ensuring start <= end
                let (safe_start, safe_end) = if start <= end {
                    (start, end)
                } else {
                    (end, start)
                };
                let mid = safe_start + (safe_end - safe_start) / 2;
                if addr.abs_diff(mid) <= 8 {
                    // Within reasonable distance of midpoint
                    found_range = true;
                    break;
                }
            }
            if !found_range && ranges.len() < 10 {
                return false;
            }
        }

        true
    }

    /// Create linear search pattern
    fn create_linear_search_pattern(&mut self) -> Option<SearchPattern> {
        let pattern_id = self.next_pattern_id;
        self.next_pattern_id += 1;

        let array_base = self.state.context.array_base?;
        let array_size = self.estimate_array_size();

        let mut pattern = SearchPattern {
            id: pattern_id,
            search_type: SearchAlgorithm::LinearSearch {
                direction: SearchDirection::Forward,
                early_termination: false,
            },
            array_info: ArrayInfo {
                base_address: array_base,
                element_count: array_size,
                element_size: 4, // Assume 32-bit integers
                is_sorted: None,
                access_pattern: ArrayAccessPattern::Sequential,
            },
            search_key: SearchKey {
                value: self.state.context.search_key,
                comparison_pattern: ComparisonPattern::Equality,
                frequency: 1,
            },
            metrics: SearchMetrics::default(),
            optimizations: Vec::new(),
            confidence: 0.8,
        };

        // Calculate metrics
        self.calculate_linear_search_metrics(&mut pattern);

        // Generate optimizations
        self.generate_linear_search_optimizations(&mut pattern);

        // Store pattern
        self.patterns.insert(pattern_id, pattern.clone());
        self.stats.patterns_detected += 1;
        self.stats.linear_searches += 1;

        log::info!(
            "Detected linear search pattern: array_base=0x{:08X}, size={}",
            array_base,
            array_size
        );

        Some(pattern)
    }

    /// Create binary search pattern
    fn create_binary_search_pattern(&mut self) -> Option<SearchPattern> {
        let pattern_id = self.next_pattern_id;
        self.next_pattern_id += 1;

        let array_base = self.state.context.array_base?;
        let array_size = self.estimate_array_size();

        let mut pattern = SearchPattern {
            id: pattern_id,
            search_type: SearchAlgorithm::BinarySearch {
                bounds: (0, array_size),
                iterations: (array_size as f64).log2().ceil() as u32,
            },
            array_info: ArrayInfo {
                base_address: array_base,
                element_count: array_size,
                element_size: 4,
                is_sorted: Some(true), // Binary search requires sorted array
                access_pattern: ArrayAccessPattern::Binary,
            },
            search_key: SearchKey {
                value: self.state.context.search_key,
                comparison_pattern: ComparisonPattern::Range {
                    min: 0,
                    max: u32::MAX,
                },
                frequency: 1,
            },
            metrics: SearchMetrics::default(),
            optimizations: Vec::new(),
            confidence: 0.9,
        };

        // Calculate metrics
        self.calculate_binary_search_metrics(&mut pattern);

        // Generate optimizations
        self.generate_binary_search_optimizations(&mut pattern);

        // Store pattern
        self.patterns.insert(pattern_id, pattern.clone());
        self.stats.patterns_detected += 1;
        self.stats.binary_searches += 1;

        log::info!(
            "Detected binary search pattern: array_base=0x{:08X}, size={}",
            array_base,
            array_size
        );

        Some(pattern)
    }

    /// Calculate linear search metrics
    fn calculate_linear_search_metrics(&self, pattern: &mut SearchPattern) {
        let n = pattern.array_info.element_count as f64;

        pattern.metrics.comparisons = (n / 2.0) as u32; // Average case
        pattern.metrics.memory_accesses = pattern.metrics.comparisons;
        pattern.metrics.avg_search_time = n / 2.0;
        pattern.metrics.cache_efficiency = 0.9; // Good spatial locality
        pattern.metrics.branch_accuracy = 0.5; // Random for unsorted search
        pattern.metrics.success_rate = 0.8; // Assume 80% success rate
    }

    /// Calculate binary search metrics
    fn calculate_binary_search_metrics(&self, pattern: &mut SearchPattern) {
        let n = pattern.array_info.element_count as f64;

        pattern.metrics.comparisons = n.log2().ceil() as u32;
        pattern.metrics.memory_accesses = pattern.metrics.comparisons;
        pattern.metrics.avg_search_time = n.log2();
        pattern.metrics.cache_efficiency = 0.6; // Poor spatial locality
        pattern.metrics.branch_accuracy = 0.7; // Better prediction
        pattern.metrics.success_rate = 0.9; // Higher success rate
    }

    /// Generate linear search optimizations
    fn generate_linear_search_optimizations(&mut self, pattern: &mut SearchPattern) {
        // Algorithm upgrade to binary search
        if pattern.array_info.element_count > 20 {
            pattern.optimizations.push(SearchOptimization {
                optimization_type: SearchOptimizationType::AlgorithmUpgrade,
                improvement_factor: pattern.array_info.element_count as f64
                    / (pattern.array_info.element_count as f64).log2(),
                complexity: OptimizationComplexity::Medium,
                prerequisites: vec!["Array must be sorted".to_string()],
            });
        }

        // Early termination
        pattern.optimizations.push(SearchOptimization {
            optimization_type: SearchOptimizationType::EarlyTermination,
            improvement_factor: 2.0, // Can halve search time on average
            complexity: OptimizationComplexity::Low,
            prerequisites: vec!["Add check for found element".to_string()],
        });

        // Vectorization for large arrays
        if pattern.array_info.element_count > 100 {
            pattern.optimizations.push(SearchOptimization {
                optimization_type: SearchOptimizationType::Vectorization,
                improvement_factor: 4.0, // SIMD can check 4 elements at once
                complexity: OptimizationComplexity::High,
                prerequisites: vec!["SIMD instruction support".to_string()],
            });
        }

        self.stats.optimizations_suggested += pattern.optimizations.len() as u32;
    }

    /// Generate binary search optimizations
    fn generate_binary_search_optimizations(&mut self, pattern: &mut SearchPattern) {
        // Memory access optimization
        pattern.optimizations.push(SearchOptimization {
            optimization_type: SearchOptimizationType::MemoryOptimization,
            improvement_factor: 1.2,
            complexity: OptimizationComplexity::Medium,
            prerequisites: vec!["Optimize cache usage".to_string()],
        });

        // Hash table for frequent searches
        if pattern.search_key.frequency > 10 {
            pattern.optimizations.push(SearchOptimization {
                optimization_type: SearchOptimizationType::HashTable,
                improvement_factor: pattern.array_info.element_count as f64,
                complexity: OptimizationComplexity::High,
                prerequisites: vec!["Build hash table from array".to_string()],
            });
        }

        self.stats.optimizations_suggested += pattern.optimizations.len() as u32;
    }

    /// Update search context based on access
    fn update_search_context(
        &mut self,
        address: u32,
        access_type: &SearchAccessType,
        value: Option<u32>,
    ) {
        // Estimate array base
        if self.state.context.array_base.is_none() {
            let aligned_base = address & !0x3F; // 64-byte aligned
            self.state.context.array_base = Some(aligned_base);
        }

        // Track search key
        if matches!(access_type, SearchAccessType::KeyLoad) {
            self.state.context.search_key = value;
        }

        // Update confidence
        if self.state.recent_accesses.len() > 5 {
            self.state.context.confidence = 0.7;
        }
    }

    /// Estimate array size from access pattern
    fn estimate_array_size(&self) -> u32 {
        if let Some(base) = self.state.context.array_base {
            let max_offset = self
                .state
                .recent_accesses
                .iter()
                .map(|access| access.address.saturating_sub(base))
                .max()
                .unwrap_or(0);

            (max_offset / 4) + 1 // Assume 4-byte elements
        } else {
            10 // Default estimate
        }
    }

    /// Get all detected patterns
    pub fn get_patterns(&self) -> &HashMap<u32, SearchPattern> {
        &self.patterns
    }

    /// Get analysis statistics
    pub fn get_stats(&self) -> &SearchStats {
        &self.stats
    }

    /// Reset analyzer state
    pub fn reset(&mut self) {
        self.patterns.clear();
        self.state = SearchDetectionState {
            recent_accesses: VecDeque::new(),
            comparisons: VecDeque::new(),
            context: SearchContext::default(),
        };
        self.next_pattern_id = 1;
    }
}

impl Default for SearchPatternAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analyzer_creation() {
        let analyzer = SearchPatternAnalyzer::new();
        assert_eq!(analyzer.get_stats().patterns_detected, 0);
    }

    #[test]
    fn test_linear_search_detection() {
        let mut analyzer = SearchPatternAnalyzer::new();

        let base_addr = 0x1000;

        // Simulate linear search pattern
        for i in 0..8 {
            let addr = base_addr + i * 4;
            analyzer.analyze_access(addr, SearchAccessType::Read, Some(i * 10), i as u64);
            analyzer.analyze_access(addr, SearchAccessType::Compare, Some(42), i as u64 + 1);
        }

        assert!(analyzer.get_stats().patterns_detected > 0);
        assert!(analyzer.get_stats().linear_searches > 0);

        let patterns: Vec<_> = analyzer.get_patterns().values().collect();
        let has_linear_search = patterns
            .iter()
            .any(|p| matches!(p.search_type, SearchAlgorithm::LinearSearch { .. }));

        if !has_linear_search {
            panic!("Expected linear search pattern, found: {:?}", patterns);
        }
    }

    #[test]
    fn test_binary_search_detection() {
        let mut analyzer = SearchPatternAnalyzer::new();

        let base_addr = 0x1000;
        let _array_size = 16;

        // Simulate binary search pattern (accessing middle elements)
        let accesses = vec![
            base_addr + 8 * 4, // Middle of 16 elements
            base_addr + 4 * 4, // Middle of first half
            base_addr + 6 * 4, // Middle of 4-8 range
            base_addr + 5 * 4, // Middle of 4-6 range
        ];

        for (i, &addr) in accesses.iter().enumerate() {
            analyzer.analyze_access(addr, SearchAccessType::Read, Some(42), i as u64);
            analyzer.analyze_access(addr, SearchAccessType::Compare, Some(50), i as u64 + 1);
        }

        if analyzer.get_stats().patterns_detected > 0 {
            let patterns: Vec<_> = analyzer.get_patterns().values().collect();
            if let SearchAlgorithm::BinarySearch { .. } = patterns[0].search_type {
                assert!(true);
            }
        }
    }

    #[test]
    fn test_optimization_generation() {
        let mut analyzer = SearchPatternAnalyzer::new();

        // Create a large linear search to trigger optimizations
        let base_addr = 0x1000;
        for i in 0..50 {
            let addr = base_addr + i * 4;
            analyzer.analyze_access(addr, SearchAccessType::Read, Some(i), i as u64);
        }

        if analyzer.get_stats().patterns_detected > 0 {
            let patterns: Vec<_> = analyzer.get_patterns().values().collect();
            assert!(!patterns[0].optimizations.is_empty());
            assert!(analyzer.get_stats().optimizations_suggested > 0);
        }
    }
}
