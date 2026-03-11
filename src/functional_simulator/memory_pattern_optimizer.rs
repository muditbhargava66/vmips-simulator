// Memory Pattern Optimizer for Advanced Memory Management (v0.3.0)
//
// This module provides optimization for memory access patterns including
// stride patterns and cache efficiency improvements.

use crate::errors::SimulatorError;
use std::collections::{HashMap, VecDeque};

/// Cache line size in bytes
pub const CACHE_LINE_SIZE: u32 = 64;

/// Maximum number of access patterns to track
pub const MAX_TRACKED_PATTERNS: usize = 128;

/// Memory access pattern information
#[derive(Debug, Clone)]
pub struct AccessPattern {
    /// Pattern identifier
    pub id: u32,
    /// Base address of the pattern
    pub base_address: u32,
    /// Type of access pattern
    pub pattern_type: PatternType,
    /// Frequency of this pattern
    pub frequency: u32,
    /// Cache efficiency metrics
    pub cache_metrics: CacheMetrics,
    /// Optimization opportunities
    pub optimizations: Vec<OptimizationOpportunity>,
}

/// Types of memory access patterns
#[derive(Debug, Clone)]
pub enum PatternType {
    /// Sequential access pattern
    Sequential { stride: i32 },
    /// Strided access pattern
    Strided { stride: i32, count: u32 },
    /// Random access pattern
    Random,
    /// Blocked access pattern (for matrices)
    Blocked { block_size: u32 },
    /// Gather/scatter pattern
    GatherScatter { indices: Vec<u32> },
}

/// Cache efficiency metrics
#[derive(Debug, Clone, Default)]
pub struct CacheMetrics {
    /// Cache hits for this pattern
    pub cache_hits: u32,
    /// Cache misses for this pattern
    pub cache_misses: u32,
    /// Cache line utilization percentage
    pub line_utilization: f64,
    /// Temporal locality score
    pub temporal_locality: f64,
    /// Spatial locality score
    pub spatial_locality: f64,
}

/// Optimization opportunities
#[derive(Debug, Clone)]
pub struct OptimizationOpportunity {
    /// Type of optimization
    pub optimization_type: OptimizationType,
    /// Expected performance improvement
    pub expected_improvement: f64,
    /// Implementation complexity
    pub complexity: OptimizationComplexity,
    /// Applicable conditions
    pub conditions: Vec<String>,
}

/// Types of memory optimizations
#[derive(Debug, Clone)]
pub enum OptimizationType {
    /// Prefetch data before access
    Prefetch { distance: u32 },
    /// Block/tile memory accesses
    Blocking { block_size: u32 },
    /// Reorder memory accesses
    Reordering,
    /// Use vectorized operations
    Vectorization,
    /// Memory coalescing
    Coalescing,
    /// Cache-aware tiling
    CacheAwareTiling { tile_size: u32 },
}

/// Complexity of optimization implementation
#[derive(Debug, Clone)]
pub enum OptimizationComplexity {
    Low,
    Medium,
    High,
    VeryHigh,
}

/// Memory pattern optimizer
pub struct MemoryPatternOptimizer {
    /// Tracked access patterns
    patterns: HashMap<u32, AccessPattern>,
    /// Recent memory accesses
    access_history: VecDeque<MemoryAccess>,
    /// Pattern detection state
    detection_state: PatternDetectionState,
    /// Optimization statistics
    stats: OptimizationStats,
    /// Next pattern ID
    next_pattern_id: u32,
}

/// Information about a memory access
#[derive(Debug, Clone)]
pub struct MemoryAccess {
    /// Address accessed
    pub address: u32,
    /// Access type (read/write)
    pub access_type: AccessType,
    /// Timestamp of access
    pub timestamp: u64,
    /// Size of access in bytes
    pub size: u32,
    /// Cache line accessed
    pub cache_line: u32,
}

/// Types of memory access
#[derive(Debug, Clone)]
pub enum AccessType {
    Read,
    Write,
    ReadWrite,
}

/// State for pattern detection
#[derive(Debug)]
pub struct PatternDetectionState {
    /// Current stride being analyzed
    current_stride: Option<i32>,
    /// Consecutive accesses with same stride
    stride_count: u32,
    /// Base address for current pattern
    pattern_base: Option<u32>,
    /// Last analyzed address
    last_address: Option<u32>,
}

/// Statistics for optimization
#[derive(Debug, Default)]
pub struct OptimizationStats {
    /// Total patterns detected
    pub patterns_detected: u32,
    /// Optimizations applied
    pub optimizations_applied: u32,
    /// Performance improvement achieved
    pub performance_improvement: f64,
    /// Cache miss reduction
    pub cache_miss_reduction: f64,
}

impl MemoryPatternOptimizer {
    /// Create new memory pattern optimizer
    pub fn new() -> Self {
        Self {
            patterns: HashMap::new(),
            access_history: VecDeque::new(),
            detection_state: PatternDetectionState {
                current_stride: None,
                stride_count: 0,
                pattern_base: None,
                last_address: None,
            },
            stats: OptimizationStats::default(),
            next_pattern_id: 1,
        }
    }

    /// Record memory access and detect patterns
    pub fn record_access(
        &mut self,
        address: u32,
        access_type: AccessType,
        size: u32,
        timestamp: u64,
    ) -> Option<AccessPattern> {
        let access = MemoryAccess {
            address,
            access_type,
            timestamp,
            size,
            cache_line: address / CACHE_LINE_SIZE,
        };

        // Add to history
        self.access_history.push_back(access);
        if self.access_history.len() > 100 {
            self.access_history.pop_front();
        }

        // Detect patterns
        self.detect_patterns(address)
    }

    /// Detect memory access patterns
    fn detect_patterns(&mut self, address: u32) -> Option<AccessPattern> {
        if let Some(last_addr) = self.detection_state.last_address {
            let stride = address as i32 - last_addr as i32;

            match self.detection_state.current_stride {
                Some(current_stride) if stride == current_stride => {
                    // Continue existing pattern
                    self.detection_state.stride_count += 1;

                    // If we have enough evidence of a pattern, create it
                    if self.detection_state.stride_count >= 3 {
                        return self.create_pattern(address, stride);
                    }
                },
                _ => {
                    // New potential pattern
                    self.detection_state.current_stride = Some(stride);
                    self.detection_state.stride_count = 1;
                    self.detection_state.pattern_base = Some(last_addr);
                },
            }
        }

        self.detection_state.last_address = Some(address);
        None
    }

    /// Create new access pattern
    fn create_pattern(&mut self, address: u32, stride: i32) -> Option<AccessPattern> {
        let pattern_id = self.next_pattern_id;
        self.next_pattern_id += 1;

        let pattern_type = if stride == 1 || stride == 4 || stride == 8 {
            PatternType::Sequential { stride }
        } else {
            PatternType::Strided {
                stride,
                count: self.detection_state.stride_count,
            }
        };

        let base_addr = self.detection_state.pattern_base.unwrap_or(address);

        let mut pattern = AccessPattern {
            id: pattern_id,
            base_address: base_addr,
            pattern_type,
            frequency: 1,
            cache_metrics: CacheMetrics::default(),
            optimizations: Vec::new(),
        };

        // Analyze cache efficiency
        self.analyze_cache_efficiency(&mut pattern);

        // Generate optimization opportunities
        self.generate_optimizations(&mut pattern);

        // Store pattern
        self.patterns.insert(pattern_id, pattern.clone());
        self.stats.patterns_detected += 1;

        log::info!(
            "Detected memory pattern {}: stride={}, base=0x{:08X}",
            pattern_id,
            stride,
            base_addr
        );

        Some(pattern)
    }

    /// Analyze cache efficiency for pattern
    fn analyze_cache_efficiency(&mut self, pattern: &mut AccessPattern) {
        let mut cache_lines_accessed = std::collections::HashSet::new();
        let mut total_accesses = 0;

        // Analyze recent accesses for this pattern
        for access in &self.access_history {
            if self.matches_pattern(access, pattern) {
                cache_lines_accessed.insert(access.cache_line);
                total_accesses += 1;
            }
        }

        // Calculate cache line utilization
        if !cache_lines_accessed.is_empty() {
            pattern.cache_metrics.line_utilization = total_accesses as f64
                / (cache_lines_accessed.len() as f64 * (CACHE_LINE_SIZE / 4) as f64);
        }

        // Calculate locality scores
        pattern.cache_metrics.spatial_locality = self.calculate_spatial_locality(pattern);
        pattern.cache_metrics.temporal_locality = self.calculate_temporal_locality(pattern);
    }

    /// Check if access matches pattern
    fn matches_pattern(&self, access: &MemoryAccess, pattern: &AccessPattern) -> bool {
        match &pattern.pattern_type {
            PatternType::Sequential { stride } | PatternType::Strided { stride, .. } => {
                let expected_offset = (*stride as u32).wrapping_mul(
                    (access.address.wrapping_sub(pattern.base_address)) / stride.unsigned_abs(),
                );
                access.address == pattern.base_address.wrapping_add(expected_offset)
            },
            _ => false,
        }
    }

    /// Calculate spatial locality score
    fn calculate_spatial_locality(&self, pattern: &AccessPattern) -> f64 {
        match &pattern.pattern_type {
            PatternType::Sequential { stride } => {
                if stride.abs() <= 16 {
                    0.9
                } else {
                    0.5
                }
            },
            PatternType::Strided { stride, .. } => {
                if stride.abs() <= CACHE_LINE_SIZE as i32 {
                    0.7
                } else {
                    0.3
                }
            },
            PatternType::Random => 0.1,
            _ => 0.5,
        }
    }

    /// Calculate temporal locality score
    fn calculate_temporal_locality(&self, _pattern: &AccessPattern) -> f64 {
        // Simplified calculation based on access frequency
        if self.access_history.len() > 10 {
            0.6
        } else {
            0.3
        }
    }

    /// Generate optimization opportunities
    fn generate_optimizations(&self, pattern: &mut AccessPattern) {
        match &pattern.pattern_type {
            PatternType::Sequential { stride } => {
                // Prefetching for sequential access
                pattern.optimizations.push(OptimizationOpportunity {
                    optimization_type: OptimizationType::Prefetch {
                        distance: (CACHE_LINE_SIZE / stride.unsigned_abs()).max(1),
                    },
                    expected_improvement: 25.0,
                    complexity: OptimizationComplexity::Low,
                    conditions: vec!["Sequential access detected".to_string()],
                });

                // Vectorization for unit strides
                if stride.abs() == 4 {
                    pattern.optimizations.push(OptimizationOpportunity {
                        optimization_type: OptimizationType::Vectorization,
                        expected_improvement: 40.0,
                        complexity: OptimizationComplexity::Medium,
                        conditions: vec!["Unit stride access".to_string()],
                    });
                }
            },
            PatternType::Strided { stride, count } => {
                // Blocking for strided access
                if stride.abs() > CACHE_LINE_SIZE as i32 {
                    pattern.optimizations.push(OptimizationOpportunity {
                        optimization_type: OptimizationType::Blocking {
                            block_size: (*count).min(8),
                        },
                        expected_improvement: 30.0,
                        complexity: OptimizationComplexity::Medium,
                        conditions: vec!["Large stride detected".to_string()],
                    });
                }
            },
            PatternType::Random => {
                // Cache-aware tiling for random access
                pattern.optimizations.push(OptimizationOpportunity {
                    optimization_type: OptimizationType::CacheAwareTiling {
                        tile_size: CACHE_LINE_SIZE,
                    },
                    expected_improvement: 15.0,
                    complexity: OptimizationComplexity::High,
                    conditions: vec!["Random access pattern".to_string()],
                });
            },
            _ => {},
        }
    }

    /// Apply optimization to pattern
    pub fn apply_optimization(
        &mut self,
        pattern_id: u32,
        optimization_type: &OptimizationType,
    ) -> Result<f64, SimulatorError> {
        if !self.patterns.contains_key(&pattern_id) {
            return Err(SimulatorError::InvalidOperation {
                reason: format!("Pattern {} not found", pattern_id),
            });
        }

        let improvement = match optimization_type {
            OptimizationType::Prefetch { .. } => self.apply_prefetch_optimization_internal(),
            OptimizationType::Blocking { .. } => self.apply_blocking_optimization_internal(),
            OptimizationType::Vectorization => self.apply_vectorization_optimization_internal(),
            _ => 0.0,
        };

        self.stats.optimizations_applied += 1;
        self.stats.performance_improvement += improvement;

        log::info!(
            "Applied optimization {:?} to pattern {}, improvement: {:.1}%",
            optimization_type,
            pattern_id,
            improvement
        );

        Ok(improvement)
    }

    /// Apply prefetch optimization
    fn apply_prefetch_optimization_internal(&mut self) -> f64 {
        // Simulate prefetch optimization
        20.0 // 20% improvement
    }

    /// Apply blocking optimization
    fn apply_blocking_optimization_internal(&mut self) -> f64 {
        // Simulate blocking optimization
        25.0 // 25% improvement
    }

    /// Apply vectorization optimization
    fn apply_vectorization_optimization_internal(&mut self) -> f64 {
        // Simulate vectorization optimization
        35.0 // 35% improvement
    }

    /// Apply prefetch optimization (legacy)
    #[allow(dead_code)]
    fn apply_prefetch_optimization(&mut self, _pattern: &mut AccessPattern) -> f64 {
        // Implementation placeholder
        15.0
    }

    /// Apply blocking optimization (legacy)
    #[allow(dead_code)]
    fn apply_blocking_optimization(&mut self, _pattern: &mut AccessPattern) -> f64 {
        // Implementation placeholder
        20.0
    }

    /// Apply vectorization optimization (legacy)
    #[allow(dead_code)]
    fn apply_vectorization_optimization(&mut self, _pattern: &mut AccessPattern) -> f64 {
        self.apply_vectorization_optimization_internal()
    }

    /// Get all detected patterns
    pub fn get_patterns(&self) -> &HashMap<u32, AccessPattern> {
        &self.patterns
    }

    /// Get optimization statistics
    pub fn get_stats(&self) -> &OptimizationStats {
        &self.stats
    }

    /// Clear all patterns and reset state
    pub fn reset(&mut self) {
        self.patterns.clear();
        self.access_history.clear();
        self.detection_state = PatternDetectionState {
            current_stride: None,
            stride_count: 0,
            pattern_base: None,
            last_address: None,
        };
        self.next_pattern_id = 1;
    }
}

impl Default for MemoryPatternOptimizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pattern_optimizer_creation() {
        let optimizer = MemoryPatternOptimizer::new();
        assert_eq!(optimizer.get_stats().patterns_detected, 0);
    }

    #[test]
    fn test_sequential_pattern_detection() {
        let mut optimizer = MemoryPatternOptimizer::new();

        // Create sequential access pattern
        for i in 0..5 {
            let address = 0x1000 + i * 4;
            optimizer.record_access(address, AccessType::Read, 4, i as u64);
        }

        assert!(optimizer.get_stats().patterns_detected > 0);
        assert!(!optimizer.get_patterns().is_empty());
    }

    #[test]
    fn test_strided_pattern_detection() {
        let mut optimizer = MemoryPatternOptimizer::new();

        // Create strided access pattern
        for i in 0..4 {
            let address = 0x1000 + i * 16; // Stride of 16
            optimizer.record_access(address, AccessType::Read, 4, i as u64);
        }

        assert!(optimizer.get_stats().patterns_detected > 0);

        // Check that strided pattern was detected
        let patterns: Vec<_> = optimizer.get_patterns().values().collect();
        assert!(!patterns.is_empty());

        if let PatternType::Strided { stride, .. } = &patterns[0].pattern_type {
            assert_eq!(*stride, 16);
        }
    }

    #[test]
    fn test_optimization_generation() {
        let mut optimizer = MemoryPatternOptimizer::new();

        // Create pattern that should generate optimizations
        for i in 0..4 {
            let address = 0x1000 + i * 4; // Sequential access
            optimizer.record_access(address, AccessType::Read, 4, i as u64);
        }

        let patterns: Vec<_> = optimizer.get_patterns().values().collect();
        if !patterns.is_empty() {
            assert!(!patterns[0].optimizations.is_empty());
        }
    }

    #[test]
    fn test_cache_efficiency_analysis() {
        let mut optimizer = MemoryPatternOptimizer::new();

        // Create accesses within same cache line
        for i in 0..4 {
            let address = 0x1000 + i * 4; // Same cache line
            optimizer.record_access(address, AccessType::Read, 4, i as u64);
        }

        let patterns: Vec<_> = optimizer.get_patterns().values().collect();
        if !patterns.is_empty() {
            assert!(patterns[0].cache_metrics.spatial_locality > 0.5);
        }
    }

    #[test]
    fn test_optimization_application() {
        let mut optimizer = MemoryPatternOptimizer::new();

        // Create pattern
        for i in 0..4 {
            let address = 0x1000 + i * 4;
            optimizer.record_access(address, AccessType::Read, 4, i as u64);
        }

        // Get pattern info first to avoid borrow conflicts
        let pattern_info = optimizer
            .get_patterns()
            .iter()
            .next()
            .map(|(&id, pattern)| (id, pattern.optimizations.first().cloned()));

        if let Some((pattern_id, Some(optimization))) = pattern_info {
            let result = optimizer.apply_optimization(pattern_id, &optimization.optimization_type);
            assert!(result.is_ok());
            assert!(result.unwrap() > 0.0);
            assert_eq!(optimizer.get_stats().optimizations_applied, 1);
        }
    }
}
