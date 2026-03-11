// # Memory Coherence Infrastructure
//
// This module implements memory coherence protocols for multi-core simulation,
// including MESI, MSI, and MOESI protocols for cache coherence management.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::time::Instant;

/// Cache coherence protocols
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CoherenceProtocol {
    /// Modified, Shared, Invalid protocol
    MSI,
    /// Modified, Exclusive, Shared, Invalid protocol
    MESI,
    /// Modified, Owned, Exclusive, Shared, Invalid protocol
    MOESI,
    /// Dragon protocol
    Dragon,
    /// Directory-based protocol
    Directory,
}

/// Cache line coherence states
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CoherenceState {
    /// Modified - cache has the only valid copy, different from memory
    Modified,
    /// Exclusive - cache has the only valid copy, same as memory
    Exclusive,
    /// Shared - cache has a valid copy, other caches may also have valid copies
    Shared,
    /// Invalid - cache line is invalid
    Invalid,
    /// Owned (MOESI only) - cache has the valid copy, other caches may have shared copies
    Owned,
}

/// Cache line state in coherence system
#[derive(Debug, Clone)]
pub struct CacheLineState {
    /// Memory address of the cache line
    pub address: u32,
    /// Current coherence state
    pub state: CoherenceState,
    /// Data in the cache line
    pub data: Vec<u8>,
    /// Which cores have copies of this line
    pub sharers: Vec<usize>,
    /// Which core owns this line (for exclusive/modified states)
    pub owner: Option<usize>,
    /// Timestamp of last access
    pub last_access: Instant,
}

/// Coherence message types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CoherenceMessage {
    /// Read request
    ReadReq { requester: usize, address: u32 },
    /// Read response
    ReadResp {
        responder: usize,
        address: u32,
        data: Vec<u8>,
    },
    /// Write request
    WriteReq {
        requester: usize,
        address: u32,
        data: Vec<u8>,
    },
    /// Write response/acknowledgment
    WriteResp { responder: usize, address: u32 },
    /// Invalidate request
    InvalidateReq { requester: usize, address: u32 },
    /// Invalidate acknowledgment
    InvalidateAck { responder: usize, address: u32 },
    /// Upgrade request (shared to exclusive)
    UpgradeReq { requester: usize, address: u32 },
    /// Upgrade response
    UpgradeResp { responder: usize, address: u32 },
    /// Write-back data
    WriteBack {
        sender: usize,
        address: u32,
        data: Vec<u8>,
    },
    /// Flush request
    FlushReq { requester: usize, address: u32 },
    /// Flush acknowledgment
    FlushAck { responder: usize, address: u32 },
}

/// Coherence transaction
#[derive(Debug, Clone)]
pub struct CoherenceTransaction {
    /// Unique transaction ID
    pub id: u64,
    /// Core that initiated the transaction
    pub initiator: usize,
    /// Memory address involved
    pub address: u32,
    /// Type of transaction
    pub transaction_type: TransactionType,
    /// Current state of transaction
    pub state: TransactionState,
    /// Messages exchanged in this transaction
    pub messages: Vec<CoherenceMessage>,
    /// Timestamp when transaction started
    pub start_time: Instant,
    /// Expected completion time
    pub expected_completion: Option<Instant>,
}

/// Types of coherence transactions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransactionType {
    Read,
    Write,
    Upgrade,
    Invalidate,
    WriteBack,
    Flush,
}

/// Transaction states
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransactionState {
    Pending,
    InProgress,
    WaitingForResponse,
    Complete,
    Aborted,
}

/// Directory entry for directory-based coherence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryEntry {
    /// Memory address
    pub address: u32,
    /// Current state
    pub state: DirectoryState,
    /// List of cores that have copies
    pub sharers: Vec<usize>,
    /// Owner core (if any)
    pub owner: Option<usize>,
}

/// Directory states
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DirectoryState {
    Uncached,
    Shared,
    Exclusive,
    Modified,
}

/// Main coherence controller
pub struct CoherenceController {
    /// Coherence protocol being used
    protocol: CoherenceProtocol,
    /// Cache line states indexed by address
    cache_lines: HashMap<u32, CacheLineState>,
    /// Directory entries for directory-based protocol
    #[allow(dead_code)]
    directory: HashMap<u32, DirectoryEntry>,
    /// Active transactions
    active_transactions: HashMap<u64, CoherenceTransaction>,
    /// Transaction ID counter
    next_transaction_id: u64,
    /// Message queue for each core
    message_queues: Vec<VecDeque<CoherenceMessage>>,
    /// Number of cores in the system
    num_cores: usize,
    /// Performance statistics
    stats: CoherenceStats,
}

/// Coherence performance statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CoherenceStats {
    /// Total coherence messages sent
    pub total_messages: u64,
    /// Messages by type
    pub message_counts: HashMap<String, u64>,
    /// Average transaction latency
    pub avg_transaction_latency: f64,
    /// Cache-to-cache transfers
    pub cache_transfers: u64,
    /// Memory accesses avoided due to cache-to-cache transfers
    pub memory_accesses_avoided: u64,
    /// Invalidations sent
    pub invalidations_sent: u64,
    /// Write-back operations
    pub writebacks: u64,
    /// Protocol efficiency metrics
    pub efficiency_metrics: EfficiencyMetrics,
}

/// Protocol efficiency metrics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EfficiencyMetrics {
    /// Ratio of cache-to-cache transfers to total data transfers
    pub cache_transfer_ratio: f64,
    /// Average number of invalidations per write
    pub invalidations_per_write: f64,
    /// Network utilization due to coherence traffic
    pub network_utilization: f64,
    /// Memory bandwidth saved by coherence
    pub memory_bandwidth_saved: f64,
}

impl CoherenceController {
    /// Create a new coherence controller
    pub fn new(protocol: CoherenceProtocol, num_cores: usize) -> Self {
        let mut message_queues = Vec::new();
        for _ in 0..num_cores {
            message_queues.push(VecDeque::new());
        }

        Self {
            protocol,
            cache_lines: HashMap::new(),
            directory: HashMap::new(),
            active_transactions: HashMap::new(),
            next_transaction_id: 1,
            message_queues,
            num_cores,
            stats: CoherenceStats::default(),
        }
    }

    /// Handle a read request from a core
    pub fn handle_read_request(&mut self, core_id: usize, address: u32) -> Result<Vec<u8>, String> {
        let transaction_id = self.next_transaction_id;
        self.next_transaction_id += 1;

        let transaction = CoherenceTransaction {
            id: transaction_id,
            initiator: core_id,
            address,
            transaction_type: TransactionType::Read,
            state: TransactionState::Pending,
            messages: Vec::new(),
            start_time: Instant::now(),
            expected_completion: None,
        };

        self.active_transactions.insert(transaction_id, transaction);

        match self.protocol {
            CoherenceProtocol::MESI => self.handle_mesi_read(core_id, address),
            CoherenceProtocol::MSI => self.handle_msi_read(core_id, address),
            CoherenceProtocol::MOESI => self.handle_moesi_read(core_id, address),
            CoherenceProtocol::Directory => self.handle_directory_read(core_id, address),
            _ => Err("Protocol not implemented".to_string()),
        }
    }

    /// Handle a write request from a core
    pub fn handle_write_request(
        &mut self,
        core_id: usize,
        address: u32,
        data: Vec<u8>,
    ) -> Result<(), String> {
        let transaction_id = self.next_transaction_id;
        self.next_transaction_id += 1;

        let transaction = CoherenceTransaction {
            id: transaction_id,
            initiator: core_id,
            address,
            transaction_type: TransactionType::Write,
            state: TransactionState::Pending,
            messages: Vec::new(),
            start_time: Instant::now(),
            expected_completion: None,
        };

        self.active_transactions.insert(transaction_id, transaction);

        match self.protocol {
            CoherenceProtocol::MESI => self.handle_mesi_write(core_id, address, data),
            CoherenceProtocol::MSI => self.handle_msi_write(core_id, address, data),
            CoherenceProtocol::MOESI => self.handle_moesi_write(core_id, address, data),
            CoherenceProtocol::Directory => self.handle_directory_write(core_id, address, data),
            _ => Err("Protocol not implemented".to_string()),
        }
    }

    /// Handle MESI protocol read
    fn handle_mesi_read(&mut self, core_id: usize, address: u32) -> Result<Vec<u8>, String> {
        if let Some(cache_line) = self.cache_lines.get_mut(&address) {
            match cache_line.state {
                CoherenceState::Invalid => {
                    // Need to fetch from another cache or memory
                    if let Some(owner) = cache_line.owner {
                        if owner != core_id {
                            // Request data from owner
                            let msg = CoherenceMessage::ReadReq {
                                requester: core_id,
                                address,
                            };
                            // Store the message to send after releasing the borrow
                            let target_core = owner;
                            cache_line.state = CoherenceState::Shared;
                            cache_line.sharers.push(core_id);
                            let data = cache_line.data.clone();
                            // Send message after releasing the mutable borrow
                            let _ = cache_line;
                            self.send_message(target_core, msg);
                            return Ok(data);
                        }
                    }
                    Ok(cache_line.data.clone())
                },
                CoherenceState::Shared | CoherenceState::Exclusive | CoherenceState::Modified => {
                    // Can satisfy read locally
                    cache_line.last_access = Instant::now();
                    Ok(cache_line.data.clone())
                },
                _ => Err("Invalid state transition".to_string()),
            }
        } else {
            // Cache line not present, need to fetch from memory
            let data = self.fetch_from_memory(address)?;
            let cache_line = CacheLineState {
                address,
                state: CoherenceState::Exclusive,
                data: data.clone(),
                sharers: vec![core_id],
                owner: Some(core_id),
                last_access: Instant::now(),
            };
            self.cache_lines.insert(address, cache_line);
            Ok(data)
        }
    }

    /// Handle MESI protocol write
    fn handle_mesi_write(
        &mut self,
        core_id: usize,
        address: u32,
        data: Vec<u8>,
    ) -> Result<(), String> {
        if let Some(cache_line) = self.cache_lines.get_mut(&address) {
            match cache_line.state {
                CoherenceState::Modified | CoherenceState::Exclusive => {
                    if cache_line.owner == Some(core_id) {
                        // Can write directly
                        cache_line.data = data;
                        cache_line.state = CoherenceState::Modified;
                        cache_line.last_access = Instant::now();
                        Ok(())
                    } else {
                        Err("Core does not own the cache line".to_string())
                    }
                },
                CoherenceState::Shared => {
                    // Need to invalidate other sharers - do this before modifying cache_line
                    let need_invalidation =
                        cache_line.sharers.iter().any(|&sharer| sharer != core_id);
                    if need_invalidation {
                        // Release the mutable borrow temporarily
                        let _ = cache_line;
                        self.invalidate_sharers(core_id, address)?;
                        // Re-acquire the mutable borrow
                        if let Some(cache_line) = self.cache_lines.get_mut(&address) {
                            cache_line.data = data;
                            cache_line.state = CoherenceState::Modified;
                            cache_line.sharers = vec![core_id];
                            cache_line.owner = Some(core_id);
                            cache_line.last_access = Instant::now();
                        }
                    } else {
                        cache_line.data = data;
                        cache_line.state = CoherenceState::Modified;
                        cache_line.sharers = vec![core_id];
                        cache_line.owner = Some(core_id);
                        cache_line.last_access = Instant::now();
                    }
                    Ok(())
                },
                CoherenceState::Invalid => {
                    // Need to acquire exclusive access
                    if let Some(owner) = cache_line.owner {
                        if owner != core_id {
                            let msg = CoherenceMessage::InvalidateReq {
                                requester: core_id,
                                address,
                            };
                            let target_owner = owner;
                            // Update cache line first
                            cache_line.data = data;
                            cache_line.state = CoherenceState::Modified;
                            cache_line.owner = Some(core_id);
                            cache_line.sharers = vec![core_id];
                            cache_line.last_access = Instant::now();
                            // Send message after releasing the borrow
                            let _ = cache_line;
                            self.send_message(target_owner, msg);
                            return Ok(());
                        }
                    }
                    cache_line.data = data;
                    cache_line.state = CoherenceState::Modified;
                    cache_line.owner = Some(core_id);
                    cache_line.sharers = vec![core_id];
                    cache_line.last_access = Instant::now();
                    Ok(())
                },
                _ => Err("Invalid state for write".to_string()),
            }
        } else {
            // Create new cache line in modified state
            let cache_line = CacheLineState {
                address,
                state: CoherenceState::Modified,
                data,
                sharers: vec![core_id],
                owner: Some(core_id),
                last_access: Instant::now(),
            };
            self.cache_lines.insert(address, cache_line);
            Ok(())
        }
    }

    /// Handle MSI protocol read
    fn handle_msi_read(&mut self, core_id: usize, address: u32) -> Result<Vec<u8>, String> {
        if let Some(cache_line) = self.cache_lines.get_mut(&address) {
            match cache_line.state {
                CoherenceState::Invalid => {
                    // Need to fetch from another cache or memory
                    // Check if any other core has Modified state
                    if let Some(owner) = cache_line.owner {
                        if owner != core_id && cache_line.state == CoherenceState::Modified {
                            // Request data from owner (Modified -> Shared)
                            let msg = CoherenceMessage::ReadReq {
                                requester: core_id,
                                address,
                            };
                            let target_core = owner;

                            // Owner downgrades to Shared
                            cache_line.state = CoherenceState::Shared;
                            cache_line.sharers.push(core_id);
                            // Owner is no longer exclusive owner in Shared state
                            cache_line.owner = None;

                            let data = cache_line.data.clone();
                            let _ = cache_line;
                            self.send_message(target_core, msg);

                            // In MSI, we also need to write back to memory when M -> S
                            // (Simulated by just updating our "memory" view if we had one,
                            // but here we just ensure coherence)

                            return Ok(data);
                        }
                    }

                    // If no owner or not Modified, fetch from memory
                    // Transition to Shared
                    cache_line.state = CoherenceState::Shared;
                    if !cache_line.sharers.contains(&core_id) {
                        cache_line.sharers.push(core_id);
                    }
                    cache_line.last_access = Instant::now();
                    Ok(cache_line.data.clone())
                },
                CoherenceState::Shared | CoherenceState::Modified => {
                    // Hit
                    cache_line.last_access = Instant::now();
                    Ok(cache_line.data.clone())
                },
                _ => Err("Invalid state for MSI protocol".to_string()),
            }
        } else {
            // Cache miss - fetch from memory
            let data = self.fetch_from_memory(address)?;
            let cache_line = CacheLineState {
                address,
                state: CoherenceState::Shared, // MSI read miss goes to Shared
                data: data.clone(),
                sharers: vec![core_id],
                owner: None,
                last_access: Instant::now(),
            };
            self.cache_lines.insert(address, cache_line);
            Ok(data)
        }
    }

    /// Handle MSI protocol write
    fn handle_msi_write(
        &mut self,
        core_id: usize,
        address: u32,
        data: Vec<u8>,
    ) -> Result<(), String> {
        if let Some(cache_line) = self.cache_lines.get_mut(&address) {
            match cache_line.state {
                CoherenceState::Modified => {
                    // Hit in Modified - update data
                    cache_line.data = data;
                    cache_line.last_access = Instant::now();
                    Ok(())
                },
                CoherenceState::Shared => {
                    // Write miss (Shared -> Modified)
                    // Invalidate all other sharers
                    let need_invalidation =
                        cache_line.sharers.iter().any(|&sharer| sharer != core_id);
                    if need_invalidation {
                        let _ = cache_line;
                        self.invalidate_sharers(core_id, address)?;
                        if let Some(line) = self.cache_lines.get_mut(&address) {
                            line.data = data;
                            line.state = CoherenceState::Modified;
                            line.sharers = vec![core_id];
                            line.owner = Some(core_id);
                            line.last_access = Instant::now();
                        }
                    } else {
                        cache_line.data = data;
                        cache_line.state = CoherenceState::Modified;
                        cache_line.sharers = vec![core_id];
                        cache_line.owner = Some(core_id);
                        cache_line.last_access = Instant::now();
                    }
                    Ok(())
                },
                CoherenceState::Invalid => {
                    // Write miss
                    // Invalidate others if necessary (though usually I means we don't know)
                    // But if we have global state, we check owner
                    if let Some(owner) = cache_line.owner {
                        if owner != core_id {
                            let msg = CoherenceMessage::InvalidateReq {
                                requester: core_id,
                                address,
                            };
                            let target = owner;

                            cache_line.data = data;
                            cache_line.state = CoherenceState::Modified;
                            cache_line.owner = Some(core_id);
                            cache_line.sharers = vec![core_id];
                            cache_line.last_access = Instant::now();

                            let _ = cache_line;
                            self.send_message(target, msg);
                            return Ok(());
                        }
                    }

                    // No owner, just take ownership
                    cache_line.data = data;
                    cache_line.state = CoherenceState::Modified;
                    cache_line.owner = Some(core_id);
                    cache_line.sharers = vec![core_id];
                    cache_line.last_access = Instant::now();
                    Ok(())
                },
                _ => Err("Invalid state for MSI protocol".to_string()),
            }
        } else {
            // Write miss - allocate new line
            let cache_line = CacheLineState {
                address,
                state: CoherenceState::Modified,
                data,
                sharers: vec![core_id],
                owner: Some(core_id),
                last_access: Instant::now(),
            };
            self.cache_lines.insert(address, cache_line);
            Ok(())
        }
    }

    /// Handle MOESI protocol read
    fn handle_moesi_read(&mut self, core_id: usize, address: u32) -> Result<Vec<u8>, String> {
        if let Some(cache_line) = self.cache_lines.get_mut(&address) {
            match cache_line.state {
                CoherenceState::Invalid => {
                    // Check if any other core has Modified or Owned state
                    if let Some(owner) = cache_line.owner {
                        if owner != core_id {
                            // Request data from owner
                            // If owner is M, it transitions to O
                            // If owner is O, it stays O
                            // If owner is E, it transitions to S
                            let msg = CoherenceMessage::ReadReq {
                                requester: core_id,
                                address,
                            };
                            let target_core = owner;

                            match cache_line.state {
                                CoherenceState::Modified => {
                                    cache_line.state = CoherenceState::Owned;
                                    cache_line.sharers.push(core_id);
                                    // Owner stays as owner
                                },
                                CoherenceState::Exclusive => {
                                    cache_line.state = CoherenceState::Shared;
                                    cache_line.sharers.push(core_id);
                                    cache_line.owner = None; // E -> S loses ownership
                                },
                                CoherenceState::Owned => {
                                    // Stays Owned
                                    cache_line.sharers.push(core_id);
                                },
                                _ => {},
                            }

                            let data = cache_line.data.clone();
                            let _ = cache_line;
                            self.send_message(target_core, msg);
                            return Ok(data);
                        }
                    }

                    // Fetch from memory
                    // Transition to Exclusive (if no sharers) or Shared
                    // For simplicity, we'll go to Exclusive if we are the first
                    if cache_line.sharers.is_empty() {
                        cache_line.state = CoherenceState::Exclusive;
                        cache_line.sharers.push(core_id);
                        cache_line.owner = Some(core_id);
                    } else {
                        cache_line.state = CoherenceState::Shared;
                        cache_line.sharers.push(core_id);
                        // No owner in Shared state
                    }
                    cache_line.last_access = Instant::now();
                    Ok(cache_line.data.clone())
                },
                CoherenceState::Shared
                | CoherenceState::Exclusive
                | CoherenceState::Modified
                | CoherenceState::Owned => {
                    // Hit
                    cache_line.last_access = Instant::now();
                    Ok(cache_line.data.clone())
                },
            }
        } else {
            // Cache miss - fetch from memory
            let data = self.fetch_from_memory(address)?;
            let cache_line = CacheLineState {
                address,
                state: CoherenceState::Exclusive, // MOESI read miss to E
                data: data.clone(),
                sharers: vec![core_id],
                owner: Some(core_id),
                last_access: Instant::now(),
            };
            self.cache_lines.insert(address, cache_line);
            Ok(data)
        }
    }

    /// Handle MOESI protocol write
    fn handle_moesi_write(
        &mut self,
        core_id: usize,
        address: u32,
        data: Vec<u8>,
    ) -> Result<(), String> {
        if let Some(cache_line) = self.cache_lines.get_mut(&address) {
            match cache_line.state {
                CoherenceState::Modified | CoherenceState::Exclusive => {
                    if cache_line.owner == Some(core_id) {
                        // Hit in M/E - update data, transition to M
                        cache_line.data = data;
                        cache_line.state = CoherenceState::Modified;
                        cache_line.last_access = Instant::now();
                        Ok(())
                    } else {
                        Err("Core does not own the cache line".to_string())
                    }
                },
                CoherenceState::Shared | CoherenceState::Owned => {
                    // Write miss (upgrade)
                    // Invalidate all other sharers
                    let need_invalidation =
                        cache_line.sharers.iter().any(|&sharer| sharer != core_id);
                    if need_invalidation {
                        let _ = cache_line;
                        self.invalidate_sharers(core_id, address)?;
                        if let Some(line) = self.cache_lines.get_mut(&address) {
                            line.data = data;
                            line.state = CoherenceState::Modified;
                            line.sharers = vec![core_id];
                            line.owner = Some(core_id);
                            line.last_access = Instant::now();
                        }
                    } else {
                        cache_line.data = data;
                        cache_line.state = CoherenceState::Modified;
                        cache_line.sharers = vec![core_id];
                        cache_line.owner = Some(core_id);
                        cache_line.last_access = Instant::now();
                    }
                    Ok(())
                },
                CoherenceState::Invalid => {
                    // Write miss
                    if let Some(owner) = cache_line.owner {
                        if owner != core_id {
                            let msg = CoherenceMessage::InvalidateReq {
                                requester: core_id,
                                address,
                            };
                            let target = owner;

                            cache_line.data = data;
                            cache_line.state = CoherenceState::Modified;
                            cache_line.owner = Some(core_id);
                            cache_line.sharers = vec![core_id];
                            cache_line.last_access = Instant::now();

                            let _ = cache_line;
                            self.send_message(target, msg);
                            return Ok(());
                        }
                    }

                    cache_line.data = data;
                    cache_line.state = CoherenceState::Modified;
                    cache_line.owner = Some(core_id);
                    cache_line.sharers = vec![core_id];
                    cache_line.last_access = Instant::now();
                    Ok(())
                },
            }
        } else {
            // Write miss - allocate new line
            let cache_line = CacheLineState {
                address,
                state: CoherenceState::Modified,
                data,
                sharers: vec![core_id],
                owner: Some(core_id),
                last_access: Instant::now(),
            };
            self.cache_lines.insert(address, cache_line);
            Ok(())
        }
    }

    /// Handle directory-based protocol read
    fn handle_directory_read(&mut self, _core_id: usize, _address: u32) -> Result<Vec<u8>, String> {
        // Simplified directory implementation
        Err("Directory protocol not fully implemented".to_string())
    }

    /// Handle directory-based protocol write
    fn handle_directory_write(
        &mut self,
        _core_id: usize,
        _address: u32,
        _data: Vec<u8>,
    ) -> Result<(), String> {
        // Simplified directory implementation
        Err("Directory protocol not fully implemented".to_string())
    }

    /// Invalidate sharers of a cache line
    fn invalidate_sharers(&mut self, requesting_core: usize, address: u32) -> Result<(), String> {
        // Collect sharers to invalidate first
        let sharers_to_invalidate: Vec<usize> =
            if let Some(cache_line) = self.cache_lines.get(&address) {
                cache_line
                    .sharers
                    .iter()
                    .filter(|&&sharer| sharer != requesting_core)
                    .cloned()
                    .collect()
            } else {
                Vec::new()
            };

        // Send invalidation messages to all sharers
        for sharer in sharers_to_invalidate {
            let msg = CoherenceMessage::InvalidateReq {
                requester: requesting_core,
                address,
            };
            self.send_message(sharer, msg);
            self.stats.invalidations_sent += 1;
        }
        Ok(())
    }

    /// Send a message to a specific core
    fn send_message(&mut self, target_core: usize, message: CoherenceMessage) {
        if target_core < self.num_cores {
            self.message_queues[target_core].push_back(message);
            self.stats.total_messages += 1;
        }
    }

    /// Process messages for a specific core
    pub fn process_messages(&mut self, core_id: usize) -> Vec<CoherenceMessage> {
        if core_id < self.num_cores {
            let mut messages = Vec::new();
            while let Some(message) = self.message_queues[core_id].pop_front() {
                messages.push(message);
            }
            messages
        } else {
            Vec::new()
        }
    }

    /// Fetch data from main memory (simulation)
    fn fetch_from_memory(&self, _address: u32) -> Result<Vec<u8>, String> {
        // Simulate memory fetch - in real implementation, this would
        // interface with the memory subsystem
        Ok(vec![0u8; 64]) // Return 64-byte cache line
    }

    /// Get coherence statistics
    pub fn get_stats(&self) -> &CoherenceStats {
        &self.stats
    }

    /// Reset statistics
    pub fn reset_stats(&mut self) {
        self.stats = CoherenceStats::default();
    }

    /// Get active transaction count
    pub fn active_transaction_count(&self) -> usize {
        self.active_transactions.len()
    }

    /// Complete a transaction
    pub fn complete_transaction(&mut self, transaction_id: u64) -> Option<CoherenceTransaction> {
        if let Some(mut transaction) = self.active_transactions.remove(&transaction_id) {
            transaction.state = TransactionState::Complete;
            Some(transaction)
        } else {
            None
        }
    }

    /// Get cache line state
    pub fn get_cache_line_state(&self, address: u32) -> Option<&CacheLineState> {
        self.cache_lines.get(&address)
    }

    /// Update efficiency metrics
    pub fn update_efficiency_metrics(&mut self) {
        let total_transfers = self.stats.cache_transfers + self.stats.memory_accesses_avoided;
        if total_transfers > 0 {
            self.stats.efficiency_metrics.cache_transfer_ratio =
                self.stats.cache_transfers as f64 / total_transfers as f64;
        }
    }
}

impl Default for CoherenceController {
    fn default() -> Self {
        Self::new(CoherenceProtocol::MESI, 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coherence_controller_creation() {
        let controller = CoherenceController::new(CoherenceProtocol::MESI, 4);
        assert_eq!(controller.num_cores, 4);
        assert_eq!(controller.message_queues.len(), 4);
        assert_eq!(controller.active_transaction_count(), 0);
    }

    #[test]
    fn test_cache_line_state() {
        let cache_line = CacheLineState {
            address: 0x1000,
            state: CoherenceState::Exclusive,
            data: vec![1, 2, 3, 4],
            sharers: vec![0],
            owner: Some(0),
            last_access: Instant::now(),
        };

        assert_eq!(cache_line.address, 0x1000);
        assert_eq!(cache_line.state, CoherenceState::Exclusive);
        assert_eq!(cache_line.sharers.len(), 1);
    }

    #[test]
    fn test_coherence_message() {
        let msg = CoherenceMessage::ReadReq {
            requester: 0,
            address: 0x1000,
        };

        match msg {
            CoherenceMessage::ReadReq { requester, address } => {
                assert_eq!(requester, 0);
                assert_eq!(address, 0x1000);
            },
            _ => panic!("Unexpected message type"),
        }
    }

    #[test]
    fn test_message_sending() {
        let mut controller = CoherenceController::new(CoherenceProtocol::MESI, 2);
        let msg = CoherenceMessage::ReadReq {
            requester: 0,
            address: 0x1000,
        };

        controller.send_message(1, msg);
        assert_eq!(controller.stats.total_messages, 1);

        let messages = controller.process_messages(1);
        assert_eq!(messages.len(), 1);
    }

    #[test]
    fn test_transaction_management() {
        let mut controller = CoherenceController::new(CoherenceProtocol::MESI, 2);

        // This would normally be called through handle_read_request
        let transaction = CoherenceTransaction {
            id: 1,
            initiator: 0,
            address: 0x1000,
            transaction_type: TransactionType::Read,
            state: TransactionState::Pending,
            messages: Vec::new(),
            start_time: Instant::now(),
            expected_completion: None,
        };

        controller.active_transactions.insert(1, transaction);
        assert_eq!(controller.active_transaction_count(), 1);

        let completed = controller.complete_transaction(1);
        assert!(completed.is_some());
        assert_eq!(controller.active_transaction_count(), 0);
    }

    #[test]
    fn test_coherence_states() {
        assert_ne!(CoherenceState::Modified, CoherenceState::Shared);
        assert_ne!(CoherenceState::Exclusive, CoherenceState::Invalid);
        assert_eq!(CoherenceState::Modified, CoherenceState::Modified);
    }

    #[test]
    fn test_protocol_types() {
        let protocols = [
            CoherenceProtocol::MSI,
            CoherenceProtocol::MESI,
            CoherenceProtocol::MOESI,
            CoherenceProtocol::Directory,
        ];

        for protocol in &protocols {
            let controller = CoherenceController::new(protocol.clone(), 2);
            assert_eq!(controller.protocol, *protocol);
        }
    }
}
