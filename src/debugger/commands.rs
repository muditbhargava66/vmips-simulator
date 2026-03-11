// # Debug Commands
//
// This module defines the command interface for the interactive debugger,
// including command parsing, validation, and result handling.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Debug command enumeration representing all available debugger commands
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DebugCommand {
    /// Set a breakpoint at the specified address
    SetBreakpoint { address: u32 },

    /// Remove a breakpoint from the specified address
    RemoveBreakpoint { address: u32 },

    /// List all active breakpoints
    ListBreakpoints,

    /// Set a conditional breakpoint
    SetConditionalBreakpoint {
        condition: String,
        address: Option<u32>,
    },

    /// Set a watchpoint on memory or register
    SetWatchpoint {
        target: String,
        condition: WatchCondition,
    },

    /// Single step execution (optionally specify step count)
    Step { count: Option<u32> },

    /// Step over function calls
    StepOver,

    /// Step into function calls
    StepInto,

    /// Step out of current function
    StepOut,

    /// Continue execution until next breakpoint
    Continue,

    /// Continue execution for a specific number of instructions
    ContinueFor { instruction_count: u32 },

    /// Inspect register contents
    InspectRegisters,

    /// Inspect specific register
    InspectRegister { register: String },

    /// Inspect memory at specified address
    InspectMemory { address: u32, length: Option<u32> },

    /// Inspect pipeline state
    InspectPipeline,

    /// Inspect cache state
    InspectCache,

    /// Show call stack/backtrace
    ShowBacktrace,

    /// Show performance statistics
    ShowStats,

    /// Reset performance counters
    ResetStats,

    /// Enable/disable automatic stepping
    SetAutoStep {
        enabled: bool,
        interval_ms: Option<u64>,
    },

    /// Show help information
    ShowHelp,

    /// Quit the debugger
    Quit,
}

/// Watch condition for watchpoints
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WatchCondition {
    /// Watch for any change
    Changed,
    /// Watch for value equals
    Equals(u32),
    /// Watch for value greater than
    GreaterThan(u32),
    /// Watch for value less than
    LessThan(u32),
    /// Watch for value in range
    InRange(u32, u32),
}

/// Result of executing a debug command
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CommandResult {
    /// Command executed successfully with optional message
    Success(String),

    /// Command failed with error message
    Error(String),

    /// Command requires additional input
    NeedsInput(String),

    /// Command resulted in debugger state change
    StateChanged { message: String, new_state: String },

    /// Command produced data output
    DataOutput { data_type: String, content: String },
}

impl fmt::Display for CommandResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandResult::Success(msg) => write!(f, "✓ {}", msg),
            CommandResult::Error(msg) => write!(f, "✗ Error: {}", msg),
            CommandResult::NeedsInput(msg) => write!(f, "? {}", msg),
            CommandResult::StateChanged { message, new_state } => {
                write!(f, "→ {} (state: {})", message, new_state)
            },
            CommandResult::DataOutput { data_type, content } => {
                write!(f, "[{}]\n{}", data_type, content)
            },
        }
    }
}

/// Command parser for converting string input to debug commands
pub struct CommandParser;

impl CommandParser {
    /// Parse a command string into a DebugCommand
    pub fn parse(input: &str) -> Result<DebugCommand, String> {
        let input = input.trim();
        if input.is_empty() {
            return Err("Empty command".to_string());
        }

        let parts: Vec<&str> = input.split_whitespace().collect();
        let command = parts[0].to_lowercase();

        match command.as_str() {
            "break" | "b" => {
                if parts.len() < 2 {
                    return Err("break command requires an address".to_string());
                }
                let address = Self::parse_address(parts[1])?;
                Ok(DebugCommand::SetBreakpoint { address })
            },

            "delete" | "del" | "d" => {
                if parts.len() < 2 {
                    return Err("delete command requires an address".to_string());
                }
                let address = Self::parse_address(parts[1])?;
                Ok(DebugCommand::RemoveBreakpoint { address })
            },

            "list" | "info" => {
                if parts.len() < 2 {
                    return Ok(DebugCommand::ListBreakpoints);
                }
                match parts[1] {
                    "breakpoints" | "break" => Ok(DebugCommand::ListBreakpoints),
                    "registers" | "reg" => Ok(DebugCommand::InspectRegisters),
                    "memory" | "mem" => {
                        if parts.len() < 3 {
                            return Err("info memory requires an address".to_string());
                        }
                        let address = Self::parse_address(parts[2])?;
                        let length = if parts.len() > 3 {
                            Some(Self::parse_number(parts[3])?)
                        } else {
                            None
                        };
                        Ok(DebugCommand::InspectMemory { address, length })
                    },
                    "pipeline" | "pipe" => Ok(DebugCommand::InspectPipeline),
                    "cache" => Ok(DebugCommand::InspectCache),
                    _ => Err(format!("Unknown info target: {}", parts[1])),
                }
            },

            "step" | "s" => {
                let count = if parts.len() > 1 {
                    Some(Self::parse_number(parts[1])?)
                } else {
                    None
                };
                Ok(DebugCommand::Step { count })
            },

            "next" | "n" => Ok(DebugCommand::StepOver),

            "stepi" | "si" => Ok(DebugCommand::StepInto),

            "finish" | "fin" => Ok(DebugCommand::StepOut),

            "continue" | "c" => {
                if parts.len() > 1 {
                    let count = Self::parse_number(parts[1])?;
                    Ok(DebugCommand::ContinueFor {
                        instruction_count: count,
                    })
                } else {
                    Ok(DebugCommand::Continue)
                }
            },

            "register" | "reg" => {
                if parts.len() < 2 {
                    return Ok(DebugCommand::InspectRegisters);
                }
                Ok(DebugCommand::InspectRegister {
                    register: parts[1].to_string(),
                })
            },

            "memory" | "mem" | "x" => {
                if parts.len() < 2 {
                    return Err("memory command requires an address".to_string());
                }
                let address = Self::parse_address(parts[1])?;
                let length = if parts.len() > 2 {
                    Some(Self::parse_number(parts[2])?)
                } else {
                    None
                };
                Ok(DebugCommand::InspectMemory { address, length })
            },

            "backtrace" | "bt" | "where" => Ok(DebugCommand::ShowBacktrace),

            "stats" => Ok(DebugCommand::ShowStats),

            "reset" => {
                if parts.len() > 1 && parts[1] == "stats" {
                    Ok(DebugCommand::ResetStats)
                } else {
                    Err("reset command requires 'stats' parameter".to_string())
                }
            },

            "auto" => {
                if parts.len() < 2 {
                    return Err("auto command requires 'on' or 'off'".to_string());
                }
                let enabled = match parts[1] {
                    "on" | "true" | "1" => true,
                    "off" | "false" | "0" => false,
                    _ => return Err("auto command requires 'on' or 'off'".to_string()),
                };
                let interval_ms = if parts.len() > 2 {
                    Some(Self::parse_number(parts[2])? as u64)
                } else {
                    None
                };
                Ok(DebugCommand::SetAutoStep {
                    enabled,
                    interval_ms,
                })
            },

            "watch" | "w" => {
                if parts.len() < 2 {
                    return Err("watch command requires a target".to_string());
                }
                let target = parts[1].to_string();
                let condition = if parts.len() > 3 {
                    match parts[2] {
                        "==" => WatchCondition::Equals(Self::parse_number(parts[3])?),
                        ">" => WatchCondition::GreaterThan(Self::parse_number(parts[3])?),
                        "<" => WatchCondition::LessThan(Self::parse_number(parts[3])?),
                        _ => WatchCondition::Changed,
                    }
                } else {
                    WatchCondition::Changed
                };
                Ok(DebugCommand::SetWatchpoint { target, condition })
            },

            "help" | "h" | "?" => Ok(DebugCommand::ShowHelp),

            "quit" | "q" | "exit" => Ok(DebugCommand::Quit),

            _ => Err(format!("Unknown command: {}", command)),
        }
    }

    /// Parse an address from a string (supports hex with 0x prefix)
    fn parse_address(addr_str: &str) -> Result<u32, String> {
        if addr_str.starts_with("0x") || addr_str.starts_with("0X") {
            u32::from_str_radix(&addr_str[2..], 16)
                .map_err(|_| format!("Invalid hex address: {}", addr_str))
        } else {
            addr_str
                .parse::<u32>()
                .map_err(|_| format!("Invalid address: {}", addr_str))
        }
    }

    /// Parse a number from a string
    fn parse_number(num_str: &str) -> Result<u32, String> {
        if num_str.starts_with("0x") || num_str.starts_with("0X") {
            u32::from_str_radix(&num_str[2..], 16)
                .map_err(|_| format!("Invalid hex number: {}", num_str))
        } else {
            num_str
                .parse::<u32>()
                .map_err(|_| format!("Invalid number: {}", num_str))
        }
    }
}

/// Command history manager
#[derive(Debug, Clone)]
pub struct CommandHistory {
    commands: Vec<DebugCommand>,
    max_size: usize,
    current_index: Option<usize>,
}

impl CommandHistory {
    /// Create a new command history with specified maximum size
    pub fn new(max_size: usize) -> Self {
        Self {
            commands: Vec::new(),
            max_size,
            current_index: None,
        }
    }

    /// Add a command to history
    pub fn add_command(&mut self, command: DebugCommand) {
        // Don't add duplicate commands
        if let Some(last) = self.commands.last() {
            if *last == command {
                return;
            }
        }

        self.commands.push(command);

        // Trim history if it exceeds max size
        if self.commands.len() > self.max_size {
            self.commands.remove(0);
        }

        self.current_index = None;
    }

    /// Get previous command in history
    pub fn previous(&mut self) -> Option<&DebugCommand> {
        if self.commands.is_empty() {
            return None;
        }

        match self.current_index {
            None => {
                self.current_index = Some(self.commands.len() - 1);
                self.commands.last()
            },
            Some(0) => self.commands.first(),
            Some(index) => {
                self.current_index = Some(index - 1);
                self.commands.get(index - 1)
            },
        }
    }

    /// Get next command in history
    pub fn next(&mut self) -> Option<&DebugCommand> {
        match self.current_index {
            None => None,
            Some(index) if index >= self.commands.len() - 1 => {
                self.current_index = None;
                None
            },
            Some(index) => {
                self.current_index = Some(index + 1);
                self.commands.get(index + 1)
            },
        }
    }

    /// Clear command history
    pub fn clear(&mut self) {
        self.commands.clear();
        self.current_index = None;
    }

    /// Get all commands in history
    pub fn get_commands(&self) -> &[DebugCommand] {
        &self.commands
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_parsing() {
        assert_eq!(
            CommandParser::parse("break 0x1000").unwrap(),
            DebugCommand::SetBreakpoint { address: 0x1000 }
        );

        assert_eq!(
            CommandParser::parse("step 5").unwrap(),
            DebugCommand::Step { count: Some(5) }
        );

        assert_eq!(
            CommandParser::parse("continue").unwrap(),
            DebugCommand::Continue
        );

        assert_eq!(
            CommandParser::parse("info registers").unwrap(),
            DebugCommand::InspectRegisters
        );
    }

    #[test]
    fn test_address_parsing() {
        assert_eq!(CommandParser::parse_address("0x1000").unwrap(), 0x1000);
        assert_eq!(CommandParser::parse_address("1000").unwrap(), 1000);
        assert!(CommandParser::parse_address("invalid").is_err());
    }

    #[test]
    fn test_command_history() {
        let mut history = CommandHistory::new(3);

        let cmd1 = DebugCommand::Step { count: None };
        let cmd2 = DebugCommand::Continue;
        let cmd3 = DebugCommand::ShowHelp;

        history.add_command(cmd1.clone());
        history.add_command(cmd2.clone());
        history.add_command(cmd3.clone());

        assert_eq!(history.previous(), Some(&cmd3));
        assert_eq!(history.previous(), Some(&cmd2));
        assert_eq!(history.previous(), Some(&cmd1));

        assert_eq!(history.next(), Some(&cmd2));
        assert_eq!(history.next(), Some(&cmd3));
        assert_eq!(history.next(), None);
    }

    #[test]
    fn test_command_result_display() {
        let success = CommandResult::Success("Test success".to_string());
        assert_eq!(format!("{}", success), "✓ Test success");

        let error = CommandResult::Error("Test error".to_string());
        assert_eq!(format!("{}", error), "✗ Error: Test error");
    }
}
