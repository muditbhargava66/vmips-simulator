// Dynamic Array Manager for Advanced Memory Management (v0.3.0)
//
// This module provides support for dynamic arrays with runtime size determination
// and comprehensive bounds checking.

use crate::errors::SimulatorError;
use std::collections::HashMap;

/// Maximum number of dynamic arrays to track
pub const MAX_DYNAMIC_ARRAYS: usize = 256;

/// Default alignment for dynamic array allocations
pub const DEFAULT_ALIGNMENT: usize = 4;

/// Information about a dynamic array
#[derive(Debug, Clone)]
pub struct DynamicArray {
    /// Unique identifier for the array
    pub id: u32,
    /// Base address of the array
    pub base_address: u32,
    /// Size of each element in bytes
    pub element_size: u32,
    /// Current number of elements
    pub element_count: u32,
    /// Maximum capacity allocated
    pub capacity: u32,
    /// Array data type
    pub data_type: ArrayDataType,
    /// Array allocation information
    pub allocation_info: AllocationInfo,
    /// Access pattern tracking
    pub access_pattern: AccessPattern,
    /// Bounds checking configuration
    pub bounds_checking: BoundsCheckingConfig,
    /// Performance metrics
    pub performance_metrics: ArrayPerformanceMetrics,
}

/// Types of data that can be stored in dynamic arrays
#[derive(Debug, Clone)]
pub enum ArrayDataType {
    /// 8-bit signed integer
    Int8,
    /// 8-bit unsigned integer
    UInt8,
    /// 16-bit signed integer
    Int16,
    /// 16-bit unsigned integer
    UInt16,
    /// 32-bit signed integer
    Int32,
    /// 32-bit unsigned integer
    UInt32,
    /// 32-bit floating point
    Float32,
    /// Pointer to another memory location
    Pointer,
    /// Custom struct with specified size
    Struct { size: u32 },
    /// Unknown or mixed types
    Unknown,
}

/// Information about array allocation
#[derive(Debug, Clone)]
pub struct AllocationInfo {
    /// Address of the allocation call
    pub allocation_site: u32,
    /// Timestamp when allocated
    pub allocation_time: u64,
    /// Stack frame where allocation occurred
    pub stack_frame: Option<u32>,
    /// Growth strategy for the array
    pub growth_strategy: GrowthStrategy,
    /// Whether the array is managed automatically
    pub auto_managed: bool,
}

/// Strategies for array growth when capacity is exceeded
#[derive(Debug, Clone)]
pub enum GrowthStrategy {
    /// Double the capacity when full
    Exponential { factor: f64 },
    /// Add fixed number of elements
    Linear { increment: u32 },
    /// Custom growth pattern
    Custom { pattern: Vec<u32> },
    /// No automatic growth
    Fixed,
}

/// Pattern of array access for optimization
#[derive(Debug, Clone, Default)]
pub struct AccessPattern {
    /// Sequential access count
    pub sequential_accesses: u32,
    /// Random access count
    pub random_accesses: u32,
    /// Stride access patterns
    pub stride_patterns: HashMap<i32, u32>,
    /// Hot indices (frequently accessed)
    pub hot_indices: Vec<u32>,
    /// Cache line utilization
    pub cache_line_utilization: f64,
    /// Last accessed index
    pub last_accessed_index: Option<u32>,
}

/// Configuration for bounds checking
#[derive(Debug, Clone)]
pub struct BoundsCheckingConfig {
    /// Enable bounds checking
    pub enabled: bool,
    /// Action to take on bounds violation
    pub violation_action: BoundsViolationAction,
    /// Check for null pointer access
    pub check_null_access: bool,
    /// Check for alignment violations
    pub check_alignment: bool,
    /// Buffer for guard pages
    pub guard_pages: bool,
}

/// Actions to take when bounds violation is detected
#[derive(Debug, Clone)]
pub enum BoundsViolationAction {
    /// Throw an error immediately
    Error,
    /// Log warning and continue
    Warning,
    /// Return default value
    DefaultValue,
    /// Resize array automatically
    AutoResize,
    /// Call custom handler
    CustomHandler(String),
}

/// Performance metrics for array operations
#[derive(Debug, Default, Clone)]
pub struct ArrayPerformanceMetrics {
    /// Total number of reads
    pub read_count: u64,
    /// Total number of writes
    pub write_count: u64,
    /// Number of bounds violations
    pub bounds_violations: u32,
    /// Number of resize operations
    pub resize_operations: u32,
    /// Average access time (in cycles)
    pub avg_access_time: f64,
    /// Cache miss count
    pub cache_misses: u32,
    /// Memory fragmentation caused
    pub fragmentation_bytes: u32,
}

/// Statistics for the dynamic array manager
#[derive(Debug, Default)]
pub struct DynamicArrayStats {
    /// Total arrays allocated
    pub arrays_allocated: u32,
    /// Total arrays deallocated
    pub arrays_deallocated: u32,
    /// Peak memory usage
    pub peak_memory_usage: u64,
    /// Current memory usage
    pub current_memory_usage: u64,
    /// Total bounds violations detected
    pub total_bounds_violations: u32,
    /// Average array utilization
    pub avg_array_utilization: f64,
}

/// Manager for dynamic arrays
pub struct DynamicArrayManager {
    /// Active dynamic arrays
    arrays: HashMap<u32, DynamicArray>,
    /// Next array ID to assign
    next_array_id: u32,
    /// Address to array ID mapping
    address_to_array: HashMap<u32, u32>,
    /// Memory allocations tracking
    memory_allocations: HashMap<u32, AllocationBlock>,
    /// Performance statistics
    stats: DynamicArrayStats,
    /// Global bounds checking configuration
    global_bounds_config: BoundsCheckingConfig,
    /// Memory allocator interface
    memory_allocator: Box<dyn MemoryAllocator>,
}

/// Information about memory allocation blocks
#[derive(Debug, Clone)]
pub struct AllocationBlock {
    /// Start address of the block
    pub start_address: u32,
    /// Size of the block in bytes
    pub size: u32,
    /// Whether the block is currently in use
    pub in_use: bool,
    /// Array ID that owns this block
    pub array_id: Option<u32>,
}

/// Trait for memory allocation interface
pub trait MemoryAllocator {
    /// Allocate memory block
    fn allocate(&mut self, size: u32, alignment: usize) -> Result<u32, SimulatorError>;
    /// Deallocate memory block
    fn deallocate(&mut self, address: u32) -> Result<(), SimulatorError>;
    /// Reallocate memory block with new size
    fn reallocate(&mut self, address: u32, new_size: u32) -> Result<u32, SimulatorError>;
    /// Get total allocated memory
    fn get_allocated_memory(&self) -> u64;
}

/// Simple memory allocator implementation
pub struct SimpleMemoryAllocator {
    /// Next available address
    next_address: u32,
    /// Base address for allocations
    #[allow(dead_code)]
    base_address: u32,
    /// Total allocated memory
    allocated_memory: u64,
    /// Free blocks for reuse
    free_blocks: Vec<AllocationBlock>,
}

impl DynamicArrayManager {
    /// Create a new dynamic array manager
    pub fn new() -> Self {
        Self::with_allocator(Box::new(SimpleMemoryAllocator::new(0x10000000)))
    }

    /// Create manager with custom allocator
    pub fn with_allocator(allocator: Box<dyn MemoryAllocator>) -> Self {
        Self {
            arrays: HashMap::new(),
            next_array_id: 1,
            address_to_array: HashMap::new(),
            memory_allocations: HashMap::new(),
            stats: DynamicArrayStats::default(),
            global_bounds_config: BoundsCheckingConfig {
                enabled: true,
                violation_action: BoundsViolationAction::Error,
                check_null_access: true,
                check_alignment: true,
                guard_pages: false,
            },
            memory_allocator: allocator,
        }
    }

    /// Allocate a new dynamic array
    pub fn allocate_array(
        &mut self,
        element_size: u32,
        initial_capacity: u32,
        data_type: ArrayDataType,
        allocation_site: u32,
    ) -> Result<u32, SimulatorError> {
        if self.arrays.len() >= MAX_DYNAMIC_ARRAYS {
            return Err(SimulatorError::InvalidOperation {
                reason: format!(
                    "Maximum number of dynamic arrays ({}) exceeded",
                    MAX_DYNAMIC_ARRAYS
                ),
            });
        }

        let array_id = self.next_array_id;
        self.next_array_id += 1;

        // Calculate total size needed
        let total_size = element_size * initial_capacity;
        let alignment = self.calculate_alignment(&data_type);

        // Allocate memory
        let base_address = self.memory_allocator.allocate(total_size, alignment)?;

        // Create array info
        let array = DynamicArray {
            id: array_id,
            base_address,
            element_size,
            element_count: 0,
            capacity: initial_capacity,
            data_type,
            allocation_info: AllocationInfo {
                allocation_site,
                allocation_time: self.get_current_time(),
                stack_frame: None, // Would be filled by caller
                growth_strategy: GrowthStrategy::Exponential { factor: 2.0 },
                auto_managed: true,
            },
            access_pattern: AccessPattern::default(),
            bounds_checking: self.global_bounds_config.clone(),
            performance_metrics: ArrayPerformanceMetrics::default(),
        };

        // Track allocation
        let allocation_block = AllocationBlock {
            start_address: base_address,
            size: total_size,
            in_use: true,
            array_id: Some(array_id),
        };

        self.arrays.insert(array_id, array);
        self.address_to_array.insert(base_address, array_id);
        self.memory_allocations
            .insert(base_address, allocation_block);

        // Update statistics
        self.stats.arrays_allocated += 1;
        self.stats.current_memory_usage += total_size as u64;
        self.stats.peak_memory_usage = self
            .stats
            .peak_memory_usage
            .max(self.stats.current_memory_usage);

        log::info!(
            "Allocated dynamic array {} at 0x{:08X}, capacity: {}, element_size: {}",
            array_id,
            base_address,
            initial_capacity,
            element_size
        );

        Ok(array_id)
    }

    /// Read from dynamic array with bounds checking
    pub fn read_element(
        &mut self,
        array_id: u32,
        index: u32,
        memory: &dyn MemoryInterface,
    ) -> Result<u32, SimulatorError> {
        // Check if we need to resize first
        let needs_resize = {
            let array =
                self.arrays
                    .get(&array_id)
                    .ok_or_else(|| SimulatorError::InvalidOperation {
                        reason: format!("Array {} not found", array_id),
                    })?;

            array.bounds_checking.enabled
                && index >= array.element_count
                && matches!(
                    array.bounds_checking.violation_action,
                    BoundsViolationAction::AutoResize
                )
        };

        if needs_resize {
            self.resize_array(array_id, index + 1)?;
        }

        let array =
            self.arrays
                .get_mut(&array_id)
                .ok_or_else(|| SimulatorError::InvalidOperation {
                    reason: format!("Array {} not found", array_id),
                })?;

        // Bounds checking
        if array.bounds_checking.enabled && index >= array.element_count {
            array.performance_metrics.bounds_violations += 1;
            self.stats.total_bounds_violations += 1;

            match array.bounds_checking.violation_action {
                BoundsViolationAction::Error => {
                    return Err(SimulatorError::MemoryOutOfBounds(
                        array.base_address + index * array.element_size,
                    ));
                },
                BoundsViolationAction::Warning => {
                    log::warn!("Bounds violation in array {}, index {}", array_id, index);
                },
                BoundsViolationAction::DefaultValue => {
                    return Ok(0); // Return default value
                },
                BoundsViolationAction::AutoResize => {
                    // Already handled above
                },
                BoundsViolationAction::CustomHandler(_) => {
                    // Would call custom handler
                    log::warn!("Custom bounds violation handler not implemented");
                },
            }
        }

        // Calculate address and read from memory
        let address = array.base_address + index * array.element_size;
        let value = memory.read_word(address)?;

        // Update metrics
        array.performance_metrics.read_count += 1;

        // Drop the mutable borrow before calling update_access_pattern
        let array_id_copy = array_id;
        let index_copy = index;
        let _ = array;

        // Update access pattern separately to avoid borrow conflicts
        self.update_access_pattern_by_id(array_id_copy, index_copy, false)?;

        Ok(value)
    }

    /// Write to dynamic array with bounds checking
    pub fn write_element(
        &mut self,
        array_id: u32,
        index: u32,
        value: u32,
        memory: &mut dyn MemoryInterface,
    ) -> Result<(), SimulatorError> {
        // Check if we need to resize first
        let needs_resize = {
            let array =
                self.arrays
                    .get(&array_id)
                    .ok_or_else(|| SimulatorError::InvalidOperation {
                        reason: format!("Array {} not found", array_id),
                    })?;

            array.bounds_checking.enabled
                && index >= array.capacity
                && matches!(
                    array.bounds_checking.violation_action,
                    BoundsViolationAction::AutoResize
                )
        };

        if needs_resize {
            self.resize_array(array_id, index + 1)?;
        }

        let array =
            self.arrays
                .get_mut(&array_id)
                .ok_or_else(|| SimulatorError::InvalidOperation {
                    reason: format!("Array {} not found", array_id),
                })?;

        // Bounds checking
        if array.bounds_checking.enabled && index >= array.capacity {
            match array.bounds_checking.violation_action {
                BoundsViolationAction::Error => {
                    return Err(SimulatorError::MemoryOutOfBounds(
                        array.base_address + index * array.element_size,
                    ));
                },
                BoundsViolationAction::AutoResize => {
                    // Already handled above
                },
                _ => {
                    log::warn!(
                        "Write bounds violation in array {}, index {}",
                        array_id,
                        index
                    );
                },
            }
        }

        // Calculate address and write to memory
        let address = array.base_address + index * array.element_size;
        memory.write_word(address, value)?;

        // Update element count if necessary
        if index >= array.element_count {
            array.element_count = index + 1;
        }

        // Update metrics
        array.performance_metrics.write_count += 1;

        // Drop the mutable borrow before calling update_access_pattern
        let array_id_copy = array_id;
        let index_copy = index;
        let _ = array;

        // Update access pattern separately to avoid borrow conflicts
        self.update_access_pattern_by_id(array_id_copy, index_copy, true)?;

        Ok(())
    }

    /// Resize dynamic array
    pub fn resize_array(&mut self, array_id: u32, new_capacity: u32) -> Result<(), SimulatorError> {
        let array =
            self.arrays
                .get_mut(&array_id)
                .ok_or_else(|| SimulatorError::InvalidOperation {
                    reason: format!("Array {} not found", array_id),
                })?;

        if new_capacity == array.capacity {
            // No need to resize
            return Ok(());
        }

        let old_size = array.capacity * array.element_size;
        let new_size = new_capacity * array.element_size;

        // Reallocate memory
        let new_address = self
            .memory_allocator
            .reallocate(array.base_address, new_size)?;

        // Update array info
        if new_address != array.base_address {
            // Address changed, update mappings
            self.address_to_array.remove(&array.base_address);
            self.address_to_array.insert(new_address, array_id);
            array.base_address = new_address;
        }

        array.capacity = new_capacity;
        if array.element_count > new_capacity {
            array.element_count = new_capacity;
        }
        array.performance_metrics.resize_operations += 1;

        // Update allocation tracking
        if let Some(allocation) = self.memory_allocations.get_mut(&array.base_address) {
            allocation.size = new_size;
        }

        // Update statistics
        self.stats.current_memory_usage = self
            .stats
            .current_memory_usage
            .saturating_sub(old_size as u64)
            + new_size as u64;
        self.stats.peak_memory_usage = self
            .stats
            .peak_memory_usage
            .max(self.stats.current_memory_usage);

        log::info!(
            "Resized array {} from {} to {} elements",
            array_id,
            array.capacity,
            new_capacity
        );

        Ok(())
    }

    /// Deallocate dynamic array
    pub fn deallocate_array(&mut self, array_id: u32) -> Result<(), SimulatorError> {
        let array =
            self.arrays
                .remove(&array_id)
                .ok_or_else(|| SimulatorError::InvalidOperation {
                    reason: format!("Array {} not found", array_id),
                })?;

        // Deallocate memory
        self.memory_allocator.deallocate(array.base_address)?;

        // Update mappings
        self.address_to_array.remove(&array.base_address);
        self.memory_allocations.remove(&array.base_address);

        // Update statistics
        self.stats.arrays_deallocated += 1;
        let array_size = array.capacity * array.element_size;
        self.stats.current_memory_usage = self
            .stats
            .current_memory_usage
            .saturating_sub(array_size as u64);

        log::info!(
            "Deallocated array {} at 0x{:08X}",
            array_id,
            array.base_address
        );

        Ok(())
    }

    /// Get array information
    pub fn get_array_info(&self, array_id: u32) -> Option<&DynamicArray> {
        self.arrays.get(&array_id)
    }

    /// Find array by address
    pub fn find_array_by_address(&self, address: u32) -> Option<&DynamicArray> {
        self.address_to_array
            .get(&address)
            .and_then(|&array_id| self.arrays.get(&array_id))
    }

    /// Get statistics
    pub fn get_stats(&self) -> &DynamicArrayStats {
        &self.stats
    }

    /// Set global bounds checking configuration
    pub fn set_bounds_checking_config(&mut self, config: BoundsCheckingConfig) {
        self.global_bounds_config = config;
    }

    // Private helper methods

    fn calculate_alignment(&self, data_type: &ArrayDataType) -> usize {
        match data_type {
            ArrayDataType::Int8 | ArrayDataType::UInt8 => 1,
            ArrayDataType::Int16 | ArrayDataType::UInt16 => 2,
            ArrayDataType::Int32
            | ArrayDataType::UInt32
            | ArrayDataType::Float32
            | ArrayDataType::Pointer => 4,
            ArrayDataType::Struct { size } => (*size as usize).min(8),
            ArrayDataType::Unknown => DEFAULT_ALIGNMENT,
        }
    }

    #[allow(dead_code)]
    fn update_access_pattern(&mut self, array: &mut DynamicArray, index: u32, _is_write: bool) {
        let pattern = &mut array.access_pattern;

        // Check for sequential access
        if let Some(last_index) = pattern.last_accessed_index {
            if index == last_index + 1 || index == last_index.saturating_sub(1) {
                pattern.sequential_accesses += 1;
            } else {
                pattern.random_accesses += 1;

                // Track stride pattern
                let stride = index as i32 - last_index as i32;
                *pattern.stride_patterns.entry(stride).or_insert(0) += 1;
            }
        }

        pattern.last_accessed_index = Some(index);

        // Update hot indices
        if !pattern.hot_indices.contains(&index)
            && (pattern.sequential_accesses + pattern.random_accesses) % 10 == 0
        {
            pattern.hot_indices.push(index);
            if pattern.hot_indices.len() > 16 {
                pattern.hot_indices.remove(0);
            }
        }
    }

    fn update_access_pattern_by_id(
        &mut self,
        array_id: u32,
        index: u32,
        _is_write: bool,
    ) -> Result<(), SimulatorError> {
        // Get the array data we need for pattern update
        let (sequential_check, hot_indices_update) = {
            if let Some(array) = self.arrays.get(&array_id) {
                let pattern = &array.access_pattern;
                let sequential_check = if let Some(last_index) = pattern.last_accessed_index {
                    if index == last_index + 1 || index == last_index.saturating_sub(1) {
                        Some(true) // sequential
                    } else {
                        Some(false) // random
                    }
                } else {
                    None
                };

                let hot_indices_update = !pattern.hot_indices.contains(&index)
                    && (pattern.sequential_accesses + pattern.random_accesses) % 10 == 0;

                (sequential_check, hot_indices_update)
            } else {
                return Ok(()); // Array not found
            }
        };

        // Now update the pattern with a fresh mutable borrow
        if let Some(array) = self.arrays.get_mut(&array_id) {
            let pattern = &mut array.access_pattern;

            if let Some(is_sequential) = sequential_check {
                if is_sequential {
                    pattern.sequential_accesses += 1;
                } else {
                    pattern.random_accesses += 1;

                    // Track stride pattern
                    if let Some(last_index) = pattern.last_accessed_index {
                        let stride = index as i32 - last_index as i32;
                        *pattern.stride_patterns.entry(stride).or_insert(0) += 1;
                    }
                }
            }

            pattern.last_accessed_index = Some(index);

            // Update hot indices
            if hot_indices_update {
                pattern.hot_indices.push(index);
                if pattern.hot_indices.len() > 16 {
                    pattern.hot_indices.remove(0);
                }
            }
        }
        Ok(())
    }

    fn get_current_time(&self) -> u64 {
        // Placeholder - would use actual instruction counter
        0
    }
}

/// Trait for memory interface
pub trait MemoryInterface {
    fn read_word(&self, address: u32) -> Result<u32, SimulatorError>;
    fn write_word(&mut self, address: u32, value: u32) -> Result<(), SimulatorError>;
}

impl SimpleMemoryAllocator {
    pub fn new(base_address: u32) -> Self {
        Self {
            next_address: base_address,
            base_address,
            allocated_memory: 0,
            free_blocks: Vec::new(),
        }
    }
}

impl MemoryAllocator for SimpleMemoryAllocator {
    fn allocate(&mut self, size: u32, alignment: usize) -> Result<u32, SimulatorError> {
        // Check for reusable free blocks first
        for (i, block) in self.free_blocks.iter().enumerate() {
            if block.size >= size {
                let address = block.start_address;
                self.free_blocks.remove(i);
                self.allocated_memory += size as u64;
                return Ok(address);
            }
        }

        // Align address
        let aligned_address =
            ((self.next_address + alignment as u32 - 1) / alignment as u32) * alignment as u32;
        self.next_address = aligned_address + size;
        self.allocated_memory += size as u64;

        Ok(aligned_address)
    }

    fn deallocate(&mut self, address: u32) -> Result<(), SimulatorError> {
        // Add to free blocks for potential reuse
        // In a real implementation, we'd track block sizes
        let block = AllocationBlock {
            start_address: address,
            size: 0, // Would need to track this
            in_use: false,
            array_id: None,
        };
        self.free_blocks.push(block);
        Ok(())
    }

    fn reallocate(&mut self, address: u32, new_size: u32) -> Result<u32, SimulatorError> {
        // Simple implementation - allocate new block
        // Real implementation would try to extend in place
        let new_address = self.allocate(new_size, DEFAULT_ALIGNMENT)?;
        self.deallocate(address)?;
        Ok(new_address)
    }

    fn get_allocated_memory(&self) -> u64 {
        self.allocated_memory
    }
}

impl Default for DynamicArrayManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            Ok(self.memory.get(&address).copied().unwrap_or(0))
        }

        fn write_word(&mut self, address: u32, value: u32) -> Result<(), SimulatorError> {
            self.memory.insert(address, value);
            Ok(())
        }
    }

    #[test]
    fn test_dynamic_array_manager_creation() {
        let manager = DynamicArrayManager::new();
        assert_eq!(manager.get_stats().arrays_allocated, 0);
        assert_eq!(manager.get_stats().current_memory_usage, 0);
    }

    #[test]
    fn test_array_allocation() {
        let mut manager = DynamicArrayManager::new();

        let array_id = manager.allocate_array(
            4,  // 4 bytes per element
            10, // initial capacity
            ArrayDataType::Int32,
            0x1000, // allocation site
        );

        assert!(array_id.is_ok());
        let id = array_id.unwrap();
        assert_eq!(id, 1);
        assert_eq!(manager.get_stats().arrays_allocated, 1);
        assert!(manager.get_stats().current_memory_usage > 0);

        let array_info = manager.get_array_info(id);
        assert!(array_info.is_some());
        let array = array_info.unwrap();
        assert_eq!(array.element_size, 4);
        assert_eq!(array.capacity, 10);
        assert_eq!(array.element_count, 0);
    }

    #[test]
    fn test_array_read_write() {
        let mut manager = DynamicArrayManager::new();
        let mut memory = MockMemory::new();

        let array_id = manager
            .allocate_array(4, 10, ArrayDataType::Int32, 0x1000)
            .unwrap();

        // Write to array
        let write_result = manager.write_element(array_id, 0, 42, &mut memory);
        assert!(write_result.is_ok());

        // Read from array
        let read_result = manager.read_element(array_id, 0, &memory);
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap(), 42);

        // Check array info updated
        let array = manager.get_array_info(array_id).unwrap();
        assert_eq!(array.element_count, 1);
        assert_eq!(array.performance_metrics.write_count, 1);
        assert_eq!(array.performance_metrics.read_count, 1);
    }

    #[test]
    fn test_bounds_checking() {
        let mut manager = DynamicArrayManager::new();
        let memory = MockMemory::new();

        let array_id = manager
            .allocate_array(4, 5, ArrayDataType::Int32, 0x1000)
            .unwrap();

        // Try to read beyond bounds
        let read_result = manager.read_element(array_id, 10, &memory);
        assert!(read_result.is_err());

        // Check bounds violation was recorded
        let array = manager.get_array_info(array_id).unwrap();
        assert_eq!(array.performance_metrics.bounds_violations, 1);
        assert_eq!(manager.get_stats().total_bounds_violations, 1);
    }

    #[test]
    fn test_array_resize() {
        let mut manager = DynamicArrayManager::new();

        let array_id = manager
            .allocate_array(4, 5, ArrayDataType::Int32, 0x1000)
            .unwrap();

        // Resize array
        let resize_result = manager.resize_array(array_id, 20);
        assert!(resize_result.is_ok());

        // Check new capacity
        let array = manager.get_array_info(array_id).unwrap();
        assert_eq!(array.capacity, 20);
        assert_eq!(array.performance_metrics.resize_operations, 1);
    }

    #[test]
    fn test_array_deallocation() {
        let mut manager = DynamicArrayManager::new();

        let array_id = manager
            .allocate_array(4, 10, ArrayDataType::Int32, 0x1000)
            .unwrap();

        // Deallocate array
        let dealloc_result = manager.deallocate_array(array_id);
        assert!(dealloc_result.is_ok());

        // Check array is gone
        assert!(manager.get_array_info(array_id).is_none());
        assert_eq!(manager.get_stats().arrays_deallocated, 1);
        assert_eq!(manager.get_stats().current_memory_usage, 0);
    }

    #[test]
    fn test_access_pattern_tracking() {
        let mut manager = DynamicArrayManager::new();
        let mut memory = MockMemory::new();

        let array_id = manager
            .allocate_array(4, 10, ArrayDataType::Int32, 0x1000)
            .unwrap();

        // Sequential access pattern
        for i in 0..5 {
            manager
                .write_element(array_id, i, i * 10, &mut memory)
                .unwrap();
        }

        let array = manager.get_array_info(array_id).unwrap();
        assert!(array.access_pattern.sequential_accesses > 0);

        // Random access
        manager.write_element(array_id, 8, 80, &mut memory).unwrap();

        let array = manager.get_array_info(array_id).unwrap();
        assert!(array.access_pattern.random_accesses > 0);
    }
}
