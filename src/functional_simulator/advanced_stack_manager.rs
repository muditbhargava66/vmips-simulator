// Advanced Stack Manager for Enhanced Memory Management (v0.3.0)
//
// This module provides automatic stack allocation and advanced frame management
// with optimization and safety features.

use crate::errors::SimulatorError;
use std::collections::{HashMap, VecDeque};

/// Default stack size in bytes
pub const DEFAULT_STACK_SIZE: u32 = 0x100000; // 1MB

/// Stack frame alignment
pub const STACK_ALIGNMENT: u32 = 16;

/// Advanced stack frame information
#[derive(Debug, Clone)]
pub struct StackFrame {
    /// Frame ID
    pub id: u32,
    /// Start address of frame
    pub start_address: u32,
    /// End address of frame
    pub end_address: u32,
    /// Frame size in bytes
    pub size: u32,
    /// Function address this frame belongs to
    pub function_address: Option<u32>,
    /// Local variables in this frame
    pub local_variables: HashMap<String, LocalVariable>,
    /// Saved registers
    pub saved_registers: HashMap<u32, u32>,
    /// Frame type
    pub frame_type: FrameType,
    /// Allocation timestamp
    pub allocation_time: u64,
    /// Usage statistics
    pub usage_stats: FrameUsageStats,
}

/// Types of stack frames
#[derive(Debug, Clone)]
pub enum FrameType {
    /// Function call frame
    Function,
    /// Exception handler frame
    Exception,
    /// Interrupt handler frame
    Interrupt,
    /// Temporary allocation frame
    Temporary,
    /// Custom frame type
    Custom(String),
}

/// Local variable information
#[derive(Debug, Clone)]
pub struct LocalVariable {
    /// Variable name
    pub name: String,
    /// Offset from frame pointer
    pub offset: i32,
    /// Variable size in bytes
    pub size: u32,
    /// Variable type
    pub var_type: VariableType,
    /// Access count
    pub access_count: u32,
}

/// Variable types
#[derive(Debug, Clone)]
pub enum VariableType {
    Integer(u32), // size in bytes
    Float(u32),   // size in bytes
    Pointer,
    Array { element_size: u32, count: u32 },
    Struct { size: u32 },
}

/// Frame usage statistics
#[derive(Debug, Clone, Default)]
pub struct FrameUsageStats {
    /// Peak memory usage
    pub peak_usage: u32,
    /// Current usage
    pub current_usage: u32,
    /// Number of variable allocations
    pub variable_allocations: u32,
    /// Fragmentation level
    pub fragmentation: f64,
}

/// Stack growth direction
#[derive(Debug, Clone)]
pub enum StackGrowth {
    Down, // Stack grows towards lower addresses
    Up,   // Stack grows towards higher addresses
}

/// Stack allocation policy
#[derive(Debug, Clone)]
pub struct StackPolicy {
    /// Growth direction
    pub growth_direction: StackGrowth,
    /// Auto-expand when full
    pub auto_expand: bool,
    /// Maximum stack size
    pub max_size: u32,
    /// Guard page size
    pub guard_page_size: u32,
    /// Enable stack canaries
    pub stack_canaries: bool,
}

/// Stack management statistics
#[derive(Debug, Default)]
pub struct StackStats {
    /// Total frames allocated
    pub frames_allocated: u32,
    /// Total frames deallocated
    pub frames_deallocated: u32,
    /// Peak stack usage
    pub peak_stack_usage: u32,
    /// Current stack usage
    pub current_stack_usage: u32,
    /// Stack overflows prevented
    pub overflows_prevented: u32,
    /// Frame optimizations applied
    pub optimizations_applied: u32,
}

/// Advanced stack manager
pub struct AdvancedStackManager {
    /// Stack base address
    stack_base: u32,
    /// Current stack pointer
    stack_pointer: u32,
    /// Current frame pointer
    frame_pointer: u32,
    /// Stack size
    stack_size: u32,
    /// Active stack frames
    frames: HashMap<u32, StackFrame>,
    /// Frame allocation history
    allocation_history: VecDeque<u32>,
    /// Stack policy
    policy: StackPolicy,
    /// Statistics
    stats: StackStats,
    /// Next frame ID
    next_frame_id: u32,
    /// Free frame list for reuse
    free_frames: Vec<StackFrame>,
}

impl AdvancedStackManager {
    /// Create new advanced stack manager
    pub fn new(stack_base: u32, stack_size: u32) -> Self {
        let stack_pointer = match StackGrowth::Down {
            StackGrowth::Down => stack_base + stack_size,
            StackGrowth::Up => stack_base,
        };

        Self {
            stack_base,
            stack_pointer,
            frame_pointer: stack_pointer,
            stack_size,
            frames: HashMap::new(),
            allocation_history: VecDeque::new(),
            policy: StackPolicy {
                growth_direction: StackGrowth::Down,
                auto_expand: true,
                max_size: stack_size * 4,
                guard_page_size: 4096,
                stack_canaries: true,
            },
            stats: StackStats::default(),
            next_frame_id: 1,
            free_frames: Vec::new(),
        }
    }

    /// Allocate new stack frame
    pub fn allocate_frame(
        &mut self,
        size: u32,
        frame_type: FrameType,
        function_address: Option<u32>,
    ) -> Result<u32, SimulatorError> {
        let aligned_size = self.align_size(size);

        // Check if we have space
        if !self.has_space(aligned_size) {
            if self.policy.auto_expand && self.can_expand(aligned_size) {
                self.expand_stack(aligned_size)?;
            } else {
                self.stats.overflows_prevented += 1;
                return Err(SimulatorError::StackOverflow {
                    depth: self.frames.len(),
                    max_depth: (self.stack_size / 64) as usize, // Estimate
                });
            }
        }

        let frame_id = self.next_frame_id;
        self.next_frame_id += 1;

        // Calculate frame addresses
        let (start_addr, end_addr) = self.calculate_frame_addresses(aligned_size);

        // Create frame
        let frame = StackFrame {
            id: frame_id,
            start_address: start_addr,
            end_address: end_addr,
            size: aligned_size,
            function_address,
            local_variables: HashMap::new(),
            saved_registers: HashMap::new(),
            frame_type,
            allocation_time: self.get_current_time(),
            usage_stats: FrameUsageStats::default(),
        };

        // Update stack pointers
        self.update_stack_pointers(aligned_size);

        // Store frame
        self.frames.insert(frame_id, frame);
        self.allocation_history.push_back(frame_id);

        // Update statistics
        self.stats.frames_allocated += 1;
        self.stats.current_stack_usage += aligned_size;
        self.stats.peak_stack_usage = self
            .stats
            .peak_stack_usage
            .max(self.stats.current_stack_usage);

        log::info!(
            "Allocated stack frame {}: size={}, addr=0x{:08X}-0x{:08X}",
            frame_id,
            aligned_size,
            start_addr,
            end_addr
        );

        Ok(frame_id)
    }

    /// Deallocate stack frame
    pub fn deallocate_frame(&mut self, frame_id: u32) -> Result<(), SimulatorError> {
        let frame =
            self.frames
                .remove(&frame_id)
                .ok_or_else(|| SimulatorError::InvalidOperation {
                    reason: format!("Frame {} not found", frame_id),
                })?;

        // Update stack pointers if this is the top frame
        if Some(frame_id) == self.allocation_history.back().copied() {
            self.restore_stack_pointers(&frame);
            self.allocation_history.pop_back();
        }

        // Update statistics
        self.stats.frames_deallocated += 1;
        self.stats.current_stack_usage = self.stats.current_stack_usage.saturating_sub(frame.size);

        // Add to free frames for potential reuse
        if self.free_frames.len() < 10 {
            self.free_frames.push(frame);
        }

        log::info!("Deallocated stack frame {}", frame_id);
        Ok(())
    }

    /// Allocate local variable in frame
    pub fn allocate_variable(
        &mut self,
        frame_id: u32,
        name: String,
        size: u32,
        var_type: VariableType,
    ) -> Result<i32, SimulatorError> {
        let aligned_size = self.align_size(size);

        let frame =
            self.frames
                .get_mut(&frame_id)
                .ok_or_else(|| SimulatorError::InvalidOperation {
                    reason: format!("Frame {} not found", frame_id),
                })?;

        // Calculate offset (negative from frame pointer)
        let offset = -(frame.local_variables.len() as i32 * 4 + aligned_size as i32);

        // Check if we have space in the frame
        if (-offset) as u32 > frame.size {
            return Err(SimulatorError::InvalidOperation {
                reason: "Not enough space in frame for variable".to_string(),
            });
        }

        // Create variable
        let variable = LocalVariable {
            name: name.clone(),
            offset,
            size: aligned_size,
            var_type,
            access_count: 0,
        };

        // Add to frame
        frame.local_variables.insert(name, variable);
        frame.usage_stats.variable_allocations += 1;
        frame.usage_stats.current_usage += aligned_size;
        frame.usage_stats.peak_usage = frame
            .usage_stats
            .peak_usage
            .max(frame.usage_stats.current_usage);

        log::debug!(
            "Allocated variable in frame {}: offset={}, size={}",
            frame_id,
            offset,
            aligned_size
        );
        Ok(offset)
    }

    /// Save register in current frame
    pub fn save_register(
        &mut self,
        frame_id: u32,
        register: u32,
        value: u32,
    ) -> Result<(), SimulatorError> {
        let frame =
            self.frames
                .get_mut(&frame_id)
                .ok_or_else(|| SimulatorError::InvalidOperation {
                    reason: format!("Frame {} not found", frame_id),
                })?;

        frame.saved_registers.insert(register, value);
        log::debug!(
            "Saved register ${} = 0x{:08X} in frame {}",
            register,
            value,
            frame_id
        );
        Ok(())
    }

    /// Restore register from frame
    pub fn restore_register(&self, frame_id: u32, register: u32) -> Result<u32, SimulatorError> {
        let frame = self
            .frames
            .get(&frame_id)
            .ok_or_else(|| SimulatorError::InvalidOperation {
                reason: format!("Frame {} not found", frame_id),
            })?;

        frame
            .saved_registers
            .get(&register)
            .copied()
            .ok_or_else(|| SimulatorError::InvalidOperation {
                reason: format!("Register ${} not saved in frame {}", register, frame_id),
            })
    }

    /// Optimize stack layout
    pub fn optimize_stack(&mut self) -> Result<u32, SimulatorError> {
        let mut optimizations_applied = 0;

        // Compact fragmented frames
        optimizations_applied += self.compact_frames()?;

        // Reorder variables for better alignment
        optimizations_applied += self.optimize_variable_layout()?;

        // Merge adjacent free spaces
        optimizations_applied += self.merge_free_spaces()?;

        self.stats.optimizations_applied += optimizations_applied;

        log::info!("Applied {} stack optimizations", optimizations_applied);
        Ok(optimizations_applied)
    }

    /// Get current stack usage
    pub fn get_stack_usage(&self) -> (u32, u32) {
        (self.stats.current_stack_usage, self.stack_size)
    }

    /// Get frame information
    pub fn get_frame_info(&self, frame_id: u32) -> Option<&StackFrame> {
        self.frames.get(&frame_id)
    }

    /// Get statistics
    pub fn get_stats(&self) -> &StackStats {
        &self.stats
    }

    // Private helper methods

    fn align_size(&self, size: u32) -> u32 {
        (size + STACK_ALIGNMENT - 1) & !(STACK_ALIGNMENT - 1)
    }

    fn has_space(&self, size: u32) -> bool {
        match self.policy.growth_direction {
            StackGrowth::Down => self.stack_pointer >= self.stack_base + size,
            StackGrowth::Up => self.stack_pointer + size <= self.stack_base + self.stack_size,
        }
    }

    fn can_expand(&self, additional_size: u32) -> bool {
        self.stats.current_stack_usage + additional_size <= self.policy.max_size
    }

    fn expand_stack(&mut self, additional_size: u32) -> Result<(), SimulatorError> {
        let new_size = (self.stack_size + additional_size).min(self.policy.max_size);

        if new_size <= self.stack_size {
            return Err(SimulatorError::InvalidOperation {
                reason: "Cannot expand stack beyond maximum size".to_string(),
            });
        }

        self.stack_size = new_size;
        log::info!("Expanded stack to {} bytes", new_size);
        Ok(())
    }

    fn calculate_frame_addresses(&self, size: u32) -> (u32, u32) {
        match self.policy.growth_direction {
            StackGrowth::Down => {
                let end_addr = self.stack_pointer;
                let start_addr = end_addr - size;
                (start_addr, end_addr)
            },
            StackGrowth::Up => {
                let start_addr = self.stack_pointer;
                let end_addr = start_addr + size;
                (start_addr, end_addr)
            },
        }
    }

    fn update_stack_pointers(&mut self, size: u32) {
        match self.policy.growth_direction {
            StackGrowth::Down => {
                self.stack_pointer -= size;
                self.frame_pointer = self.stack_pointer;
            },
            StackGrowth::Up => {
                self.stack_pointer += size;
                self.frame_pointer = self.stack_pointer - size;
            },
        }
    }

    fn restore_stack_pointers(&mut self, frame: &StackFrame) {
        match self.policy.growth_direction {
            StackGrowth::Down => {
                self.stack_pointer = frame.end_address;
            },
            StackGrowth::Up => {
                self.stack_pointer = frame.start_address;
            },
        }

        // Update frame pointer to previous frame if available
        if let Some(&prev_frame_id) = self.allocation_history.iter().rev().nth(1) {
            if let Some(prev_frame) = self.frames.get(&prev_frame_id) {
                self.frame_pointer = prev_frame.start_address;
            }
        }
    }

    fn compact_frames(&mut self) -> Result<u32, SimulatorError> {
        // Simplified compaction - in real implementation would be more complex
        Ok(0)
    }

    fn optimize_variable_layout(&mut self) -> Result<u32, SimulatorError> {
        // Simplified optimization - in real implementation would reorder variables
        Ok(0)
    }

    fn merge_free_spaces(&mut self) -> Result<u32, SimulatorError> {
        // Simplified merging - in real implementation would consolidate free space
        Ok(0)
    }

    fn get_current_time(&self) -> u64 {
        // Placeholder - would use actual instruction counter
        0
    }
}

impl Default for AdvancedStackManager {
    fn default() -> Self {
        Self::new(0x7FFF0000, DEFAULT_STACK_SIZE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stack_manager_creation() {
        let manager = AdvancedStackManager::new(0x7FFF0000, 0x10000);
        assert_eq!(manager.stack_base, 0x7FFF0000);
        assert_eq!(manager.stack_size, 0x10000);
        assert_eq!(manager.get_stats().frames_allocated, 0);
    }

    #[test]
    fn test_frame_allocation() {
        let mut manager = AdvancedStackManager::new(0x7FFF0000, 0x10000);

        let frame_id = manager.allocate_frame(64, FrameType::Function, Some(0x1000));
        assert!(frame_id.is_ok());

        let id = frame_id.unwrap();
        assert_eq!(id, 1);
        assert_eq!(manager.get_stats().frames_allocated, 1);

        let frame_info = manager.get_frame_info(id);
        assert!(frame_info.is_some());
        assert_eq!(frame_info.unwrap().size, 64);
    }

    #[test]
    fn test_variable_allocation() {
        let mut manager = AdvancedStackManager::new(0x7FFF0000, 0x10000);

        let frame_id = manager
            .allocate_frame(256, FrameType::Function, None)
            .unwrap();

        let offset = manager.allocate_variable(
            frame_id,
            "test_var".to_string(),
            4,
            VariableType::Integer(4),
        );

        assert!(offset.is_ok());
        assert!(offset.unwrap() < 0); // Negative offset from frame pointer

        let frame = manager.get_frame_info(frame_id).unwrap();
        assert!(frame.local_variables.contains_key("test_var"));
    }

    #[test]
    fn test_register_save_restore() {
        let mut manager = AdvancedStackManager::new(0x7FFF0000, 0x10000);

        let frame_id = manager
            .allocate_frame(64, FrameType::Function, None)
            .unwrap();

        // Save register
        let save_result = manager.save_register(frame_id, 10, 0x12345678);
        assert!(save_result.is_ok());

        // Restore register
        let restore_result = manager.restore_register(frame_id, 10);
        assert!(restore_result.is_ok());
        assert_eq!(restore_result.unwrap(), 0x12345678);
    }

    #[test]
    fn test_frame_deallocation() {
        let mut manager = AdvancedStackManager::new(0x7FFF0000, 0x10000);

        let frame_id = manager
            .allocate_frame(64, FrameType::Function, None)
            .unwrap();
        assert_eq!(manager.get_stats().frames_allocated, 1);

        let dealloc_result = manager.deallocate_frame(frame_id);
        assert!(dealloc_result.is_ok());
        assert_eq!(manager.get_stats().frames_deallocated, 1);
        assert!(manager.get_frame_info(frame_id).is_none());
    }

    #[test]
    fn test_stack_usage_tracking() {
        let mut manager = AdvancedStackManager::new(0x7FFF0000, 0x10000);

        manager
            .allocate_frame(64, FrameType::Function, None)
            .unwrap();
        manager
            .allocate_frame(128, FrameType::Function, None)
            .unwrap();

        let (current, total) = manager.get_stack_usage();
        assert!(current > 0);
        assert_eq!(total, 0x10000);
        assert!(manager.get_stats().peak_stack_usage >= current);
    }
}
