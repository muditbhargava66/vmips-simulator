// # Inter-Core Interconnect Infrastructure
//
// This module implements interconnect networks for multi-core communication,
// supporting various topologies and message routing protocols.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::time::Instant;

/// Inter-core message types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MessageType {
    /// Cache coherence message
    Coherence,
    /// Synchronization message
    Synchronization,
    /// Data transfer
    DataTransfer,
    /// Interrupt signal
    Interrupt,
    /// Control message
    Control,
    /// Debug message
    Debug,
}

/// Inter-core message
#[derive(Debug, Clone)]
pub struct InterCoreMessage {
    /// Source core ID
    pub source: usize,
    /// Destination core ID
    pub destination: usize,
    /// Message type
    pub message_type: MessageType,
    /// Message payload
    pub data: Vec<u8>,
    /// Message priority
    pub priority: u8,
    /// Timestamp when message was created
    pub timestamp: Instant,
    /// Unique message ID
    pub id: u64,
}

/// Network topology configurations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NetworkTopology {
    Bus,
    Ring,
    Mesh { width: usize, height: usize },
    Crossbar,
    Tree { levels: usize },
}

/// Routing algorithms
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RoutingAlgorithm {
    Static,
    Dynamic,
    Adaptive,
    Deterministic,
}

/// Network router
#[derive(Debug)]
pub struct NetworkRouter {
    /// Router ID
    pub id: usize,
    /// Input buffers
    pub input_buffers: Vec<VecDeque<InterCoreMessage>>,
    /// Output buffers
    pub output_buffers: Vec<VecDeque<InterCoreMessage>>,
    /// Routing table
    pub routing_table: HashMap<usize, usize>,
    /// Connected neighbors
    pub neighbors: Vec<usize>,
}

/// Main interconnect network
pub struct Interconnect {
    /// Network topology
    topology: NetworkTopology,
    /// Routing algorithm
    #[allow(dead_code)]
    routing: RoutingAlgorithm,
    /// Network routers
    routers: Vec<NetworkRouter>,
    /// Message ID counter
    next_message_id: u64,
    /// Network statistics
    stats: NetworkStats,
    /// Bandwidth per link (bytes per cycle)
    #[allow(dead_code)]
    link_bandwidth: u32,
    /// Latency per hop (cycles)
    #[allow(dead_code)]
    hop_latency: u32,
}

/// Network performance statistics
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct NetworkStats {
    /// Total messages sent
    pub messages_sent: u64,
    /// Total messages delivered
    pub messages_delivered: u64,
    /// Average message latency
    pub avg_latency: f64,
    /// Network utilization percentage
    pub utilization: f64,
    /// Congestion events
    pub congestion_events: u64,
}

impl NetworkRouter {
    /// Create a new network router
    pub fn new(id: usize, num_ports: usize) -> Self {
        let mut input_buffers = Vec::new();
        let mut output_buffers = Vec::new();

        for _ in 0..num_ports {
            input_buffers.push(VecDeque::new());
            output_buffers.push(VecDeque::new());
        }

        Self {
            id,
            input_buffers,
            output_buffers,
            routing_table: HashMap::new(),
            neighbors: Vec::new(),
        }
    }

    /// Add a message to input buffer
    pub fn receive_message(&mut self, port: usize, message: InterCoreMessage) -> bool {
        if port < self.input_buffers.len() {
            self.input_buffers[port].push_back(message);
            true
        } else {
            false
        }
    }

    /// Route messages from input to output buffers
    pub fn route_messages(&mut self) {
        for port in 0..self.input_buffers.len() {
            while let Some(message) = self.input_buffers[port].pop_front() {
                if let Some(&output_port) = self.routing_table.get(&message.destination) {
                    if output_port < self.output_buffers.len() {
                        self.output_buffers[output_port].push_back(message);
                    }
                }
            }
        }
    }
}

impl Interconnect {
    /// Create a new interconnect network
    pub fn new(
        topology: NetworkTopology,
        routing: RoutingAlgorithm,
        num_cores: usize,
        link_bandwidth: u32,
        hop_latency: u32,
    ) -> Self {
        let num_routers = match topology {
            NetworkTopology::Bus => 1,
            NetworkTopology::Ring => num_cores,
            NetworkTopology::Mesh { width, height } => width * height,
            NetworkTopology::Crossbar => 1,
            NetworkTopology::Tree { levels } => (1 << levels) - 1,
        };

        let mut routers = Vec::new();
        for i in 0..num_routers {
            let num_ports = match topology {
                NetworkTopology::Bus => num_cores,
                NetworkTopology::Ring => 2,
                NetworkTopology::Mesh { .. } => 4,
                NetworkTopology::Crossbar => num_cores,
                NetworkTopology::Tree { .. } => 3,
            };
            routers.push(NetworkRouter::new(i, num_ports));
        }

        let mut interconnect = Self {
            topology,
            routing,
            routers,
            next_message_id: 1,
            stats: NetworkStats::default(),
            link_bandwidth,
            hop_latency,
        };

        interconnect.configure_topology();
        interconnect
    }

    /// Configure network topology connections
    fn configure_topology(&mut self) {
        match self.topology {
            NetworkTopology::Bus => self.configure_bus(),
            NetworkTopology::Ring => self.configure_ring(),
            NetworkTopology::Mesh { width, height } => self.configure_mesh(width, height),
            NetworkTopology::Crossbar => self.configure_crossbar(),
            NetworkTopology::Tree { levels } => self.configure_tree(levels),
        }
    }

    /// Configure bus topology
    fn configure_bus(&mut self) {
        // All cores connected to single router
        if let Some(router) = self.routers.get_mut(0) {
            for i in 0..router.input_buffers.len() {
                router.routing_table.insert(i, i);
            }
        }
    }

    /// Configure ring topology
    fn configure_ring(&mut self) {
        let num_routers = self.routers.len();
        for i in 0..num_routers {
            let next = (i + 1) % num_routers;
            let prev = (i + num_routers - 1) % num_routers;

            self.routers[i].neighbors = vec![prev, next];
            self.routers[i].routing_table.insert(next, 1);
            self.routers[i].routing_table.insert(prev, 0);
        }
    }

    /// Configure mesh topology
    fn configure_mesh(&mut self, width: usize, height: usize) {
        for y in 0..height {
            for x in 0..width {
                let router_id = y * width + x;
                let mut neighbors = Vec::new();

                // North
                if y > 0 {
                    neighbors.push((y - 1) * width + x);
                }
                // South
                if y < height - 1 {
                    neighbors.push((y + 1) * width + x);
                }
                // West
                if x > 0 {
                    neighbors.push(y * width + (x - 1));
                }
                // East
                if x < width - 1 {
                    neighbors.push(y * width + (x + 1));
                }

                if router_id < self.routers.len() {
                    self.routers[router_id].neighbors = neighbors;
                }
            }
        }
    }

    /// Configure crossbar topology
    fn configure_crossbar(&mut self) {
        // Full connectivity through single crossbar switch
        if let Some(router) = self.routers.get_mut(0) {
            for i in 0..router.input_buffers.len() {
                router.routing_table.insert(i, i);
            }
        }
    }

    /// Configure tree topology
    fn configure_tree(&mut self, _levels: usize) {
        // Simplified tree configuration
        // In practice, this would set up proper tree connections
    }

    /// Send a message between cores
    pub fn send_message(
        &mut self,
        source: usize,
        destination: usize,
        message_type: MessageType,
        data: Vec<u8>,
        priority: u8,
    ) -> u64 {
        let message_id = self.next_message_id;
        self.next_message_id += 1;

        let message = InterCoreMessage {
            source,
            destination,
            message_type,
            data,
            priority,
            timestamp: Instant::now(),
            id: message_id,
        };

        // Route message through network
        self.route_message(message);
        self.stats.messages_sent += 1;

        message_id
    }

    /// Route a message through the network
    fn route_message(&mut self, message: InterCoreMessage) {
        match self.topology {
            NetworkTopology::Bus | NetworkTopology::Crossbar => {
                // Direct delivery through central switch
                if let Some(router) = self.routers.get_mut(0) {
                    router.receive_message(message.destination, message);
                }
            },
            _ => {
                // Multi-hop routing (simplified)
                if let Some(router) = self.routers.get_mut(message.source) {
                    router.receive_message(0, message);
                }
            },
        }
    }

    /// Process network for one cycle
    pub fn process_cycle(&mut self) {
        // Route messages in all routers
        for router in &mut self.routers {
            router.route_messages();
        }

        // Update network statistics
        self.update_stats();
    }

    /// Update network statistics
    fn update_stats(&mut self) {
        // Calculate utilization and other metrics
        let total_buffers: usize = self
            .routers
            .iter()
            .map(|r| r.input_buffers.iter().map(|b| b.len()).sum::<usize>())
            .sum();

        self.stats.utilization = total_buffers as f64 / (self.routers.len() * 4) as f64;
        // Assuming 4 buffers per router
    }

    /// Get network statistics
    pub fn get_stats(&self) -> &NetworkStats {
        &self.stats
    }

    /// Reset network statistics
    pub fn reset_stats(&mut self) {
        self.stats = NetworkStats::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_router_creation() {
        let router = NetworkRouter::new(0, 4);
        assert_eq!(router.id, 0);
        assert_eq!(router.input_buffers.len(), 4);
        assert_eq!(router.output_buffers.len(), 4);
    }

    #[test]
    fn test_message_creation() {
        let message = InterCoreMessage {
            source: 0,
            destination: 1,
            message_type: MessageType::Coherence,
            data: vec![1, 2, 3],
            priority: 0,
            timestamp: Instant::now(),
            id: 1,
        };

        assert_eq!(message.source, 0);
        assert_eq!(message.destination, 1);
        assert_eq!(message.data.len(), 3);
    }

    #[test]
    fn test_interconnect_creation() {
        let interconnect =
            Interconnect::new(NetworkTopology::Bus, RoutingAlgorithm::Static, 4, 1000, 5);

        assert_eq!(interconnect.routers.len(), 1);
        assert_eq!(interconnect.link_bandwidth, 1000);
        assert_eq!(interconnect.hop_latency, 5);
    }
}
