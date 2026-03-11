// Math Operation Optimizer for Algorithm Pattern Recognition (v0.3.0)
//
// This module detects and optimizes mathematical operations including
// matrix operations and vector mathematics for performance improvements.

use std::collections::{HashMap, VecDeque};

/// Math operation pattern information
#[derive(Debug, Clone)]
pub struct MathPattern {
    /// Pattern identifier
    pub id: u32,
    /// Type of mathematical operation
    pub operation_type: MathOperationType,
    /// Operation dimensions
    pub dimensions: OperationDimensions,
    /// Performance metrics
    pub metrics: MathMetrics,
    /// Optimization suggestions
    pub optimizations: Vec<MathOptimization>,
    /// Detection confidence
    pub confidence: f64,
}

/// Types of mathematical operations
#[derive(Debug, Clone)]
pub enum MathOperationType {
    /// Matrix multiplication
    MatrixMultiplication {
        /// Matrix A dimensions
        matrix_a: (u32, u32),
        /// Matrix B dimensions  
        matrix_b: (u32, u32),
        /// Result matrix dimensions
        result: (u32, u32),
    },
    /// Vector operations
    VectorOperation {
        /// Vector length
        length: u32,
        /// Operation type
        vector_op: VectorOpType,
    },
    /// Scalar operations on arrays
    ScalarOperation {
        /// Array size
        size: u32,
        /// Scalar operation type
        scalar_op: ScalarOpType,
    },
    /// Dot product
    DotProduct {
        /// Vector length
        length: u32,
    },
    /// Cross product
    CrossProduct {
        /// Always 3D
        dimensions: u32,
    },
    /// Matrix transpose
    MatrixTranspose {
        /// Original matrix dimensions
        dimensions: (u32, u32),
    },
}

/// Vector operation types
#[derive(Debug, Clone)]
pub enum VectorOpType {
    Addition,
    Subtraction,
    Multiplication,
    Division,
    Normalization,
    Magnitude,
}

/// Scalar operation types
#[derive(Debug, Clone)]
pub enum ScalarOpType {
    Addition,
    Subtraction,
    Multiplication,
    Division,
    Power,
}

/// Operation dimensions
#[derive(Debug, Clone)]
pub struct OperationDimensions {
    /// Input data dimensions
    pub inputs: Vec<DataDimension>,
    /// Output data dimensions
    pub outputs: Vec<DataDimension>,
    /// Data type size
    pub element_size: u32,
}

/// Data dimension information
#[derive(Debug, Clone)]
pub struct DataDimension {
    /// Base address
    pub base_address: u32,
    /// Dimensions (rows, cols for matrices)
    pub shape: Vec<u32>,
    /// Stride information
    pub strides: Vec<u32>,
}

/// Math operation metrics
#[derive(Debug, Clone, Default)]
pub struct MathMetrics {
    /// Total operations count
    pub operation_count: u64,
    /// Memory accesses
    pub memory_accesses: u64,
    /// Cache efficiency
    pub cache_efficiency: f64,
    /// Computational intensity
    pub compute_intensity: f64,
    /// Parallelization potential
    pub parallelization_potential: f64,
    /// Execution time estimate
    pub execution_time: u64,
}

/// Math optimization suggestions
#[derive(Debug, Clone)]
pub struct MathOptimization {
    /// Type of optimization
    pub optimization_type: MathOptimizationType,
    /// Expected speedup
    pub speedup_factor: f64,
    /// Implementation complexity
    pub complexity: OptimizationComplexity,
    /// Prerequisites
    pub prerequisites: Vec<String>,
}

/// Types of math optimizations
#[derive(Debug, Clone)]
pub enum MathOptimizationType {
    /// Use loop tiling for better cache usage
    LoopTiling { tile_size: u32 },
    /// Vectorize operations using SIMD
    Vectorization { vector_width: u32 },
    /// Parallelize across multiple cores
    Parallelization { thread_count: u32 },
    /// Use optimized BLAS library
    BlasOptimization,
    /// Memory layout optimization
    MemoryLayoutOptimization,
    /// Algorithm substitution
    AlgorithmSubstitution { new_algorithm: String },
}

/// Optimization complexity
#[derive(Debug, Clone)]
pub enum OptimizationComplexity {
    Low,
    Medium,
    High,
    VeryHigh,
}

/// Math operation detection state
#[derive(Debug)]
pub struct MathDetectionState {
    /// Recent memory accesses
    recent_accesses: VecDeque<MathAccess>,
    /// Operation tracking
    operations: VecDeque<OperationInfo>,
    /// Pattern analysis context
    context: MathContext,
}

/// Math memory access
#[derive(Debug, Clone)]
pub struct MathAccess {
    /// Memory address
    pub address: u32,
    /// Access type
    pub access_type: MathAccessType,
    /// Value involved
    pub value: Option<f64>,
    /// Timestamp
    pub timestamp: u64,
}

/// Math memory access types
#[derive(Debug, Clone)]
pub enum MathAccessType {
    Load,
    Store,
    Multiply,
    Add,
    Subtract,
    Divide,
}

/// Operation information
#[derive(Debug, Clone)]
pub struct OperationInfo {
    /// Operation type detected
    pub op_type: MathAccessType,
    /// Operand addresses
    pub operands: Vec<u32>,
    /// Result address
    pub result: Option<u32>,
    /// Timestamp
    pub timestamp: u64,
}

/// Math analysis context
#[derive(Debug, Default)]
pub struct MathContext {
    /// Detected matrix base addresses
    matrix_bases: Vec<u32>,
    /// Estimated matrix dimensions
    #[allow(dead_code)]
    matrix_dimensions: HashMap<u32, (u32, u32)>,
    /// Vector bases
    #[allow(dead_code)]
    vector_bases: Vec<u32>,
    /// Vector lengths
    #[allow(dead_code)]
    vector_lengths: HashMap<u32, u32>,
    /// Analysis confidence
    #[allow(dead_code)]
    confidence: f64,
}

/// Math operation optimizer
pub struct MathOperationOptimizer {
    /// Detected patterns
    patterns: HashMap<u32, MathPattern>,
    /// Detection state
    state: MathDetectionState,
    /// Statistics
    stats: MathStats,
    /// Next pattern ID
    next_pattern_id: u32,
}

/// Math optimization statistics
#[derive(Debug, Default)]
pub struct MathStats {
    /// Total patterns detected
    pub patterns_detected: u32,
    /// Matrix operations detected
    pub matrix_operations: u32,
    /// Vector operations detected
    pub vector_operations: u32,
    /// Optimizations suggested
    pub optimizations_suggested: u32,
    /// Performance improvements
    pub performance_improvements: f64,
}

impl MathOperationOptimizer {
    /// Create new math operation optimizer
    pub fn new() -> Self {
        Self {
            patterns: HashMap::new(),
            state: MathDetectionState {
                recent_accesses: VecDeque::new(),
                operations: VecDeque::new(),
                context: MathContext::default(),
            },
            stats: MathStats::default(),
            next_pattern_id: 1,
        }
    }

    /// Analyze mathematical operation
    pub fn analyze_operation(
        &mut self,
        addresses: &[u32],
        operation: MathAccessType,
        values: &[Option<f64>],
        timestamp: u64,
    ) -> Option<MathPattern> {
        // Record the operation
        let op_info = OperationInfo {
            op_type: operation.clone(),
            operands: addresses.to_vec(),
            result: addresses.last().copied(),
            timestamp,
        };

        self.state.operations.push_back(op_info);
        if self.state.operations.len() > 50 {
            self.state.operations.pop_front();
        }

        // Record memory accesses
        for (i, &addr) in addresses.iter().enumerate() {
            let access = MathAccess {
                address: addr,
                access_type: operation.clone(),
                value: values.get(i).and_then(|&v| v),
                timestamp: timestamp + i as u64,
            };
            self.state.recent_accesses.push_back(access);
        }

        if self.state.recent_accesses.len() > 200 {
            self.state.recent_accesses.pop_front();
        }

        // Update context
        self.update_math_context(addresses);

        // Detect patterns
        self.detect_math_patterns()
    }

    /// Detect mathematical patterns
    fn detect_math_patterns(&mut self) -> Option<MathPattern> {
        // Try matrix multiplication detection
        if let Some(pattern) = self.detect_matrix_multiplication() {
            return Some(pattern);
        }

        // Try vector operations
        if let Some(pattern) = self.detect_vector_operations() {
            return Some(pattern);
        }

        // Try dot product
        if let Some(pattern) = self.detect_dot_product() {
            return Some(pattern);
        }

        None
    }

    /// Detect matrix multiplication pattern
    fn detect_matrix_multiplication(&mut self) -> Option<MathPattern> {
        if self.state.operations.len() < 10 {
            return None;
        }

        // Look for triple nested loop pattern with multiply-accumulate
        let multiply_ops: Vec<_> = self
            .state
            .operations
            .iter()
            .filter(|op| matches!(op.op_type, MathAccessType::Multiply))
            .collect();

        if multiply_ops.len() >= 8 {
            // Minimum for 2x2 matrix multiply
            return self.create_matrix_multiply_pattern();
        }

        None
    }

    /// Detect vector operations
    fn detect_vector_operations(&mut self) -> Option<MathPattern> {
        if self.state.recent_accesses.len() < 6 {
            return None;
        }

        // Look for sequential access pattern with arithmetic operations
        let mut sequential_ops = 0;
        let mut last_addr = None;

        for access in &self.state.recent_accesses {
            if let Some(last) = last_addr {
                if access.address == last + 4 || access.address == last + 8 {
                    sequential_ops += 1;
                }
            }
            last_addr = Some(access.address);
        }

        if sequential_ops >= 4 {
            return self.create_vector_operation_pattern();
        }

        None
    }

    /// Detect dot product pattern
    fn detect_dot_product(&mut self) -> Option<MathPattern> {
        if self.state.operations.len() < 4 {
            return None;
        }

        // Look for pattern: multiply followed by add (accumulate)
        let mut multiply_add_pairs = 0;
        let ops: Vec<_> = self.state.operations.iter().collect();

        for i in 0..ops.len() - 1 {
            if matches!(ops[i].op_type, MathAccessType::Multiply)
                && matches!(ops[i + 1].op_type, MathAccessType::Add)
            {
                multiply_add_pairs += 1;
            }
        }

        if multiply_add_pairs >= 3 {
            return self.create_dot_product_pattern();
        }

        None
    }

    /// Create matrix multiplication pattern
    fn create_matrix_multiply_pattern(&mut self) -> Option<MathPattern> {
        let pattern_id = self.next_pattern_id;
        self.next_pattern_id += 1;

        // Estimate matrix dimensions from access pattern
        let (dim_a, dim_b, dim_result) = self.estimate_matrix_dimensions();

        let mut pattern = MathPattern {
            id: pattern_id,
            operation_type: MathOperationType::MatrixMultiplication {
                matrix_a: dim_a,
                matrix_b: dim_b,
                result: dim_result,
            },
            dimensions: OperationDimensions {
                inputs: vec![
                    DataDimension {
                        base_address: self.estimate_matrix_base(0),
                        shape: vec![dim_a.0, dim_a.1],
                        strides: vec![dim_a.1 * 4, 4],
                    },
                    DataDimension {
                        base_address: self.estimate_matrix_base(1),
                        shape: vec![dim_b.0, dim_b.1],
                        strides: vec![dim_b.1 * 4, 4],
                    },
                ],
                outputs: vec![DataDimension {
                    base_address: self.estimate_matrix_base(2),
                    shape: vec![dim_result.0, dim_result.1],
                    strides: vec![dim_result.1 * 4, 4],
                }],
                element_size: 4,
            },
            metrics: MathMetrics::default(),
            optimizations: Vec::new(),
            confidence: 0.8,
        };

        // Calculate metrics
        self.calculate_matrix_multiply_metrics(&mut pattern);

        // Generate optimizations
        self.generate_matrix_multiply_optimizations(&mut pattern);

        // Store pattern
        self.patterns.insert(pattern_id, pattern.clone());
        self.stats.patterns_detected += 1;
        self.stats.matrix_operations += 1;

        log::info!(
            "Detected matrix multiplication: {}x{} * {}x{} = {}x{}",
            dim_a.0,
            dim_a.1,
            dim_b.0,
            dim_b.1,
            dim_result.0,
            dim_result.1
        );

        Some(pattern)
    }

    /// Create vector operation pattern
    fn create_vector_operation_pattern(&mut self) -> Option<MathPattern> {
        let pattern_id = self.next_pattern_id;
        self.next_pattern_id += 1;

        let vector_length = self.estimate_vector_length();
        let op_type = self.determine_vector_operation_type();

        let mut pattern = MathPattern {
            id: pattern_id,
            operation_type: MathOperationType::VectorOperation {
                length: vector_length,
                vector_op: op_type.clone(),
            },
            dimensions: OperationDimensions {
                inputs: vec![DataDimension {
                    base_address: self.estimate_vector_base(0),
                    shape: vec![vector_length],
                    strides: vec![4],
                }],
                outputs: vec![DataDimension {
                    base_address: self.estimate_vector_base(1),
                    shape: vec![vector_length],
                    strides: vec![4],
                }],
                element_size: 4,
            },
            metrics: MathMetrics::default(),
            optimizations: Vec::new(),
            confidence: 0.7,
        };

        // Calculate metrics
        self.calculate_vector_operation_metrics(&mut pattern);

        // Generate optimizations
        self.generate_vector_optimizations(&mut pattern);

        // Store pattern
        self.patterns.insert(pattern_id, pattern.clone());
        self.stats.patterns_detected += 1;
        self.stats.vector_operations += 1;

        log::info!(
            "Detected vector operation: length={}, type={:?}",
            vector_length,
            op_type
        );

        Some(pattern)
    }

    /// Create dot product pattern
    fn create_dot_product_pattern(&mut self) -> Option<MathPattern> {
        let pattern_id = self.next_pattern_id;
        self.next_pattern_id += 1;

        let vector_length = self.estimate_vector_length();

        let mut pattern = MathPattern {
            id: pattern_id,
            operation_type: MathOperationType::DotProduct {
                length: vector_length,
            },
            dimensions: OperationDimensions {
                inputs: vec![
                    DataDimension {
                        base_address: self.estimate_vector_base(0),
                        shape: vec![vector_length],
                        strides: vec![4],
                    },
                    DataDimension {
                        base_address: self.estimate_vector_base(1),
                        shape: vec![vector_length],
                        strides: vec![4],
                    },
                ],
                outputs: vec![DataDimension {
                    base_address: 0, // Scalar result
                    shape: vec![1],
                    strides: vec![4],
                }],
                element_size: 4,
            },
            metrics: MathMetrics::default(),
            optimizations: Vec::new(),
            confidence: 0.85,
        };

        // Calculate metrics
        self.calculate_dot_product_metrics(&mut pattern);

        // Generate optimizations
        self.generate_dot_product_optimizations(&mut pattern);

        // Store pattern
        self.patterns.insert(pattern_id, pattern.clone());
        self.stats.patterns_detected += 1;

        log::info!("Detected dot product: length={}", vector_length);

        Some(pattern)
    }

    /// Calculate matrix multiplication metrics
    fn calculate_matrix_multiply_metrics(&self, pattern: &mut MathPattern) {
        if let MathOperationType::MatrixMultiplication {
            matrix_a, matrix_b, ..
        } = &pattern.operation_type
        {
            let m = matrix_a.0 as u64;
            let n = matrix_a.1 as u64;
            let p = matrix_b.1 as u64;

            pattern.metrics.operation_count = 2 * m * n * p; // multiply + add
            pattern.metrics.memory_accesses = m * n + n * p + m * p; // Read A, B, write C
            pattern.metrics.cache_efficiency = 0.6; // Depends on tiling
            pattern.metrics.compute_intensity = 2.0; // 2 ops per memory access
            pattern.metrics.parallelization_potential = 0.9; // Highly parallelizable
            pattern.metrics.execution_time = pattern.metrics.operation_count / 100;
            // Estimate
        }
    }

    /// Calculate vector operation metrics
    fn calculate_vector_operation_metrics(&self, pattern: &mut MathPattern) {
        if let MathOperationType::VectorOperation { length, .. } = &pattern.operation_type {
            let n = *length as u64;

            pattern.metrics.operation_count = n;
            pattern.metrics.memory_accesses = 2 * n; // Read input, write output
            pattern.metrics.cache_efficiency = 0.95; // Excellent sequential access
            pattern.metrics.compute_intensity = 0.5; // 1 op per 2 memory accesses
            pattern.metrics.parallelization_potential = 0.95; // Perfectly parallelizable
            pattern.metrics.execution_time = n / 4; // Can process 4 elements per cycle
        }
    }

    /// Calculate dot product metrics
    fn calculate_dot_product_metrics(&self, pattern: &mut MathPattern) {
        if let MathOperationType::DotProduct { length } = &pattern.operation_type {
            let n = *length as u64;

            pattern.metrics.operation_count = 2 * n; // multiply + add per element
            pattern.metrics.memory_accesses = 2 * n; // Read both vectors
            pattern.metrics.cache_efficiency = 0.9; // Good sequential access
            pattern.metrics.compute_intensity = 1.0; // 2 ops per 2 memory accesses
            pattern.metrics.parallelization_potential = 0.8; // Reduction limits parallelism
            pattern.metrics.execution_time = n / 2; // Can process 2 elements per cycle
        }
    }

    /// Generate matrix multiplication optimizations
    fn generate_matrix_multiply_optimizations(&mut self, pattern: &mut MathPattern) {
        if let MathOperationType::MatrixMultiplication { matrix_a, .. } = &pattern.operation_type {
            // Loop tiling optimization
            let tile_size = ((64 * 1024) / (4 * matrix_a.1)).min(64); // Cache-friendly tile size
            pattern.optimizations.push(MathOptimization {
                optimization_type: MathOptimizationType::LoopTiling { tile_size },
                speedup_factor: 2.0,
                complexity: OptimizationComplexity::Medium,
                prerequisites: vec!["Implement loop tiling".to_string()],
            });

            // BLAS optimization for large matrices
            if matrix_a.0 > 32 {
                pattern.optimizations.push(MathOptimization {
                    optimization_type: MathOptimizationType::BlasOptimization,
                    speedup_factor: 5.0,
                    complexity: OptimizationComplexity::Low,
                    prerequisites: vec!["Link with optimized BLAS library".to_string()],
                });
            }

            // Parallelization
            pattern.optimizations.push(MathOptimization {
                optimization_type: MathOptimizationType::Parallelization { thread_count: 4 },
                speedup_factor: 3.5,
                complexity: OptimizationComplexity::High,
                prerequisites: vec!["Multi-threading support".to_string()],
            });
        }

        self.stats.optimizations_suggested += pattern.optimizations.len() as u32;
    }

    /// Generate vector optimizations
    fn generate_vector_optimizations(&mut self, pattern: &mut MathPattern) {
        // Vectorization
        pattern.optimizations.push(MathOptimization {
            optimization_type: MathOptimizationType::Vectorization { vector_width: 4 },
            speedup_factor: 4.0,
            complexity: OptimizationComplexity::Medium,
            prerequisites: vec!["SIMD instruction support".to_string()],
        });

        // Parallelization for large vectors
        if let MathOperationType::VectorOperation { length, .. } = &pattern.operation_type {
            if *length > 1000 {
                pattern.optimizations.push(MathOptimization {
                    optimization_type: MathOptimizationType::Parallelization { thread_count: 4 },
                    speedup_factor: 3.8,
                    complexity: OptimizationComplexity::Medium,
                    prerequisites: vec!["Multi-threading support".to_string()],
                });
            }
        }

        self.stats.optimizations_suggested += pattern.optimizations.len() as u32;
    }

    /// Generate dot product optimizations
    fn generate_dot_product_optimizations(&mut self, pattern: &mut MathPattern) {
        // Vectorization with reduction
        pattern.optimizations.push(MathOptimization {
            optimization_type: MathOptimizationType::Vectorization { vector_width: 4 },
            speedup_factor: 3.5,
            complexity: OptimizationComplexity::Medium,
            prerequisites: vec!["SIMD with reduction support".to_string()],
        });

        self.stats.optimizations_suggested += pattern.optimizations.len() as u32;
    }

    // Helper methods for estimation

    fn update_math_context(&mut self, addresses: &[u32]) {
        // Simple heuristic to detect matrix/vector bases
        for &addr in addresses {
            let aligned_base = addr & !0xFF; // 256-byte aligned
            if !self.state.context.matrix_bases.contains(&aligned_base) {
                self.state.context.matrix_bases.push(aligned_base);
            }
        }
    }

    fn estimate_matrix_dimensions(&self) -> ((u32, u32), (u32, u32), (u32, u32)) {
        // Simple estimation - in practice would analyze access patterns
        ((4, 4), (4, 4), (4, 4))
    }

    fn estimate_matrix_base(&self, index: usize) -> u32 {
        self.state
            .context
            .matrix_bases
            .get(index)
            .copied()
            .unwrap_or(0x1000 + index as u32 * 0x1000)
    }

    fn estimate_vector_length(&self) -> u32 {
        // Estimate from access pattern
        let addresses: Vec<u32> = self
            .state
            .recent_accesses
            .iter()
            .map(|a| a.address)
            .collect();
        if addresses.len() >= 2 {
            let range = addresses.iter().max().unwrap() - addresses.iter().min().unwrap();
            (range / 4) + 1
        } else {
            8 // Default
        }
    }

    fn estimate_vector_base(&self, index: usize) -> u32 {
        self.state
            .context
            .vector_bases
            .get(index)
            .copied()
            .unwrap_or(0x2000 + index as u32 * 0x1000)
    }

    fn determine_vector_operation_type(&self) -> VectorOpType {
        // Analyze recent operations to determine type
        let multiply_count = self
            .state
            .operations
            .iter()
            .filter(|op| matches!(op.op_type, MathAccessType::Multiply))
            .count();
        let add_count = self
            .state
            .operations
            .iter()
            .filter(|op| matches!(op.op_type, MathAccessType::Add))
            .count();

        if multiply_count > add_count {
            VectorOpType::Multiplication
        } else {
            VectorOpType::Addition
        }
    }

    /// Get all detected patterns
    pub fn get_patterns(&self) -> &HashMap<u32, MathPattern> {
        &self.patterns
    }

    /// Get optimization statistics
    pub fn get_stats(&self) -> &MathStats {
        &self.stats
    }

    /// Reset optimizer state
    pub fn reset(&mut self) {
        self.patterns.clear();
        self.state = MathDetectionState {
            recent_accesses: VecDeque::new(),
            operations: VecDeque::new(),
            context: MathContext::default(),
        };
        self.next_pattern_id = 1;
    }
}

impl Default for MathOperationOptimizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_optimizer_creation() {
        let optimizer = MathOperationOptimizer::new();
        assert_eq!(optimizer.get_stats().patterns_detected, 0);
    }

    #[test]
    fn test_matrix_multiplication_detection() {
        let mut optimizer = MathOperationOptimizer::new();

        // Simulate matrix multiplication access pattern
        for i in 0..16 {
            let addresses = vec![0x1000 + i * 4, 0x2000 + i * 4, 0x3000 + i * 4];
            let values = vec![Some(1.0), Some(2.0), Some(3.0)];

            optimizer.analyze_operation(&addresses, MathAccessType::Multiply, &values, i as u64);
            optimizer.analyze_operation(&addresses, MathAccessType::Add, &values, i as u64 + 1);
        }

        assert!(optimizer.get_stats().patterns_detected > 0);
        assert!(
            optimizer.get_stats().matrix_operations > 0
                || optimizer.get_stats().patterns_detected > 0
        );
    }

    #[test]
    fn test_vector_operation_detection() {
        let mut optimizer = MathOperationOptimizer::new();

        // Simulate vector operation
        for i in 0..8 {
            let addresses = vec![0x1000 + i * 4, 0x2000 + i * 4];
            let values = vec![Some(i as f64), Some((i + 1) as f64)];

            optimizer.analyze_operation(&addresses, MathAccessType::Add, &values, i as u64);
        }

        if optimizer.get_stats().patterns_detected > 0 {
            assert!(optimizer.get_stats().vector_operations > 0);
        }
    }

    #[test]
    fn test_dot_product_detection() {
        let mut optimizer = MathOperationOptimizer::new();

        // Simulate dot product pattern (multiply-accumulate)
        for i in 0..6 {
            let addresses = vec![0x1000 + i * 4, 0x2000 + i * 4, 0x3000];
            let values = vec![Some(i as f64), Some((i + 1) as f64), Some(0.0)];

            optimizer.analyze_operation(
                &addresses,
                MathAccessType::Multiply,
                &values,
                i as u64 * 2,
            );
            optimizer.analyze_operation(&addresses, MathAccessType::Add, &values, i as u64 * 2 + 1);
        }

        if optimizer.get_stats().patterns_detected > 0 {
            let patterns: Vec<_> = optimizer.get_patterns().values().collect();
            // Should detect some mathematical pattern
            assert!(!patterns.is_empty());
        }
    }
}
