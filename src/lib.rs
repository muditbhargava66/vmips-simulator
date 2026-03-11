// lib.rs
//
// This file is the main library file for the vmips-rust project.
// It re-exports the functional_simulator, timing_simulator, utils, and
// assembler modules.

pub mod assembler;
#[cfg(feature = "debugger")]
pub mod debugger;
pub mod elf_loader;
pub mod errors;
pub mod functional_simulator;
#[cfg(feature = "multicore")]
pub mod multicore;
pub mod timing_simulator;
pub mod utils;
#[cfg(feature = "visualization")]
pub mod visualization;
#[cfg(feature = "web")]
pub mod web;

// Re-export important types for easier access
pub use crate::assembler::Assembler;
pub use functional_simulator::simulator::Simulator as FunctionalSimulator;
pub use timing_simulator::simulator::Simulator as TimingSimulator;

#[cfg(feature = "debugger")]
pub use debugger::{BreakpointManager, InteractiveDebugger, StateInspector, StepController};

#[cfg(feature = "multicore")]
pub use multicore::{MultiCoreConfig, MultiCoreManager};

#[cfg(feature = "visualization")]
pub use visualization::VisualizationEngine;

#[cfg(feature = "web")]
pub use web::{AppState, WebServer, WebServerConfig};
