// # Pipeline Viewer
//
// Real-time pipeline visualization with multiple viewing modes.

use crate::visualization::{PipelineViewMode, RenderMetadata, RenderOutput};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::Instant;

/// Pipeline stage state for visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStage {
    pub name: String,
    pub index: usize,
    pub instruction: Option<PipelineInstruction>,
    pub stalled: bool,
    pub stall_reason: Option<String>,
    pub utilization: f64,
}

/// Instruction currently in pipeline
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineInstruction {
    pub pc: u32,
    pub machine_code: u32,
    pub assembly: String,
    pub instruction_type: InstructionType,
    pub entry_cycle: u32,
    pub hazards: Vec<PipelineHazard>,
}

/// Types of instructions for visualization
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InstructionType {
    Arithmetic,
    Logic,
    Memory,
    Branch,
    Jump,
    System,
    FloatingPoint,
    Nop,
}

/// Pipeline hazards for visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineHazard {
    pub hazard_type: HazardType,
    pub severity: u8,
    pub description: String,
}

/// Types of pipeline hazards
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HazardType {
    DataHazardRAW,
    DataHazardWAR,
    DataHazardWAW,
    ControlHazard,
    StructuralHazard,
}

/// Pipeline statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PipelineStatistics {
    pub total_instructions: u64,
    pub total_cycles: u64,
    pub ipc: f64,
    pub stall_cycles: u64,
    pub stall_percentage: f64,
}

/// Main pipeline viewer
pub struct PipelineViewer {
    pipeline_stages: Vec<PipelineStage>,
    instruction_history: VecDeque<PipelineInstruction>,
    max_history: usize,
    view_mode: PipelineViewMode,
    statistics: PipelineStatistics,
    show_hazards: bool,
    show_forwarding: bool,
}

impl PipelineViewer {
    /// Create a new pipeline viewer
    pub fn new() -> Self {
        Self {
            pipeline_stages: Self::initialize_stages(),
            instruction_history: VecDeque::new(),
            max_history: 100,
            view_mode: PipelineViewMode::Horizontal,
            statistics: PipelineStatistics::default(),
            show_hazards: true,
            show_forwarding: true,
        }
    }

    /// Update pipeline state with new simulator data
    pub fn update_pipeline_state(&mut self, stages: Vec<PipelineStage>) {
        self.pipeline_stages = stages;
        self.update_statistics();

        // Add instructions to history
        for stage in &self.pipeline_stages {
            if let Some(ref instruction) = stage.instruction {
                if stage.name == "Fetch" && !self.instruction_exists_in_history(instruction.pc) {
                    self.instruction_history.push_back(instruction.clone());
                    if self.instruction_history.len() > self.max_history {
                        self.instruction_history.pop_front();
                    }
                }
            }
        }
    }

    /// Set viewing mode
    pub fn set_view_mode(&mut self, mode: PipelineViewMode) {
        self.view_mode = mode;
    }

    /// Render pipeline visualization
    pub fn render(&self) -> Result<RenderOutput, String> {
        let start_time = Instant::now();

        let svg_content = match self.view_mode {
            PipelineViewMode::Horizontal => self.render_horizontal_view(),
            PipelineViewMode::Vertical => self.render_vertical_view(),
            PipelineViewMode::Datapath => self.render_datapath_view(),
            PipelineViewMode::Timeline => self.render_timeline_view(),
            PipelineViewMode::Compact => self.render_compact_view(),
        };

        let content_bytes = svg_content.into_bytes();
        let render_time = start_time.elapsed();

        Ok(RenderOutput {
            content_type: "image/svg+xml".to_string(),
            content: content_bytes,
            metadata: RenderMetadata {
                view_type: format!("pipeline_{:?}", self.view_mode),
                width: self.get_view_width(),
                height: self.get_view_height(),
                render_time_ms: render_time.as_millis() as u64,
                data_version: self.calculate_data_version(),
            },
            timestamp: Instant::now(),
        })
    }

    /// Render horizontal pipeline view
    fn render_horizontal_view(&self) -> String {
        let mut svg = String::new();
        let width = 1000;
        let height = 300;

        svg.push_str(&format!(
            r#"<svg width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">
<defs>
<style>
.stage-box {{ fill: #e3f2fd; stroke: #1976d2; stroke-width: 2; }}
.stall-box {{ fill: #ffebee; stroke: #d32f2f; stroke-width: 2; }}
.stage-text {{ font-family: Arial; font-size: 12px; text-anchor: middle; }}
.title {{ font-family: Arial; font-size: 16px; font-weight: bold; text-anchor: middle; }}
</style>
</defs>"#,
            width, height
        ));

        // Title
        svg.push_str(&format!(
            r#"<text x="{}" y="25" class="title">MIPS Pipeline - Horizontal View</text>"#,
            width / 2
        ));

        // Draw pipeline stages
        let stage_width = 160;
        let stage_height = 120;
        let stage_y = 80;
        let start_x = 50;

        for (i, stage) in self.pipeline_stages.iter().enumerate() {
            let x = start_x + i * (stage_width + 20);
            let stage_class = if stage.stalled {
                "stall-box"
            } else {
                "stage-box"
            };

            // Draw stage box
            svg.push_str(&format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" class="{}"/>"#,
                x, stage_y, stage_width, stage_height, stage_class
            ));

            // Stage name
            svg.push_str(&format!(
                r#"<text x="{}" y="{}" class="stage-text" font-weight="bold">{}</text>"#,
                x + stage_width / 2,
                stage_y + 20,
                stage.name
            ));

            // Instruction details
            if let Some(ref instruction) = stage.instruction {
                svg.push_str(&format!(
                    r#"<text x="{}" y="{}" class="stage-text">{}</text>"#,
                    x + stage_width / 2,
                    stage_y + 40,
                    instruction.assembly
                ));
                svg.push_str(&format!(
                    r#"<text x="{}" y="{}" class="stage-text">PC: 0x{:08x}</text>"#,
                    x + stage_width / 2,
                    stage_y + 60,
                    instruction.pc
                ));
            } else {
                svg.push_str(&format!(
                    r#"<text x="{}" y="{}" class="stage-text">(empty)</text>"#,
                    x + stage_width / 2,
                    stage_y + 50
                ));
            }

            // Stall indicator with specific reason
            if stage.stalled {
                let stall_color = if let Some(reason) = &stage.stall_reason {
                    if reason.contains("RAW") {
                        "#ef5350"
                    }
                    // Red for Data Hazard
                    else if reason.contains("Control") {
                        "#ab47bc"
                    }
                    // Purple for Control Hazard
                    else if reason.contains("Structural") {
                        "#ff7043"
                    }
                    // Orange for Structural Hazard
                    else {
                        "#e57373"
                    } // Default red
                } else {
                    "#e57373"
                };

                svg.push_str(&format!(
                    r#"<rect x="{}" y="{}" width="{}" height="20" fill="{}" rx="4"/>"#,
                    x + 10,
                    stage_y + 80,
                    stage_width - 20,
                    stall_color
                ));

                let reason_text = stage.stall_reason.as_deref().unwrap_or("STALLED");
                svg.push_str(&format!(
                    r#"<text x="{}" y="{}" class="stage-text" fill="white" font-weight="bold">{}</text>"#,
                    x + stage_width / 2,
                    stage_y + 94,
                    reason_text
                ));
            }

            // Arrow to next stage
            if i < self.pipeline_stages.len() - 1 {
                let arrow_x = x + stage_width + 5;
                let arrow_y = stage_y + stage_height / 2;
                svg.push_str(&format!(
                    r#"<path d="M {} {} L {} {}" stroke="{}" stroke-width="2"/>"#,
                    arrow_x,
                    arrow_y,
                    arrow_x + 10,
                    arrow_y,
                    "#1976d2"
                ));
            }

            // Forwarding visualization (simulated for now based on active instructions)
            if self.show_forwarding && !stage.stalled && stage.instruction.is_some() {
                // If this stage has an instruction and previous stages have instructions that write to registers
                // we might have forwarding. This is a visual approximation.
                if i > 2 {
                    // Memory or Writeback
                    let target_x = start_x + 2 * (stage_width + 20) + stage_width / 2; // Execute stage
                    let source_x = x + stage_width / 2;
                    let arc_height = 40;

                    // Draw curved line for forwarding
                    svg.push_str(&format!(
                        r##"<path d="M {} {} Q {} {} {} {}" stroke="#4caf50" stroke-width="2" stroke-dasharray="5,5" fill="none"/>"##,
                        source_x, stage_y,
                        (source_x + target_x) / 2, stage_y - arc_height,
                        target_x, stage_y
                    ));

                    // Arrowhead
                    svg.push_str(&format!(
                        r##"<polygon points="{},{} {},{} {},{}" fill="#4caf50"/>"##,
                        target_x,
                        stage_y,
                        target_x - 5,
                        stage_y - 5,
                        target_x + 5,
                        stage_y - 5
                    ));
                }
            }
        }

        // Statistics
        svg.push_str(&format!(
            r#"<text x="50" y="{}" class="stage-text">IPC: {:.2} | Stalls: {:.1}% | Instructions: {}</text>"#,
            height - 30, self.statistics.ipc, self.statistics.stall_percentage, self.statistics.total_instructions
        ));

        svg.push_str("</svg>");
        svg
    }

    /// Other view implementations (simplified)
    fn render_vertical_view(&self) -> String {
        format!(
            r#"<svg width="400" height="800" xmlns="http://www.w3.org/2000/svg">
            <text x="200" y="25" style="font-family: Arial; font-size: 16px; font-weight: bold; text-anchor: middle;">
                MIPS Pipeline - Vertical View
            </text>
        </svg>"#
        )
    }

    fn render_datapath_view(&self) -> String {
        format!(
            r#"<svg width="1200" height="600" xmlns="http://www.w3.org/2000/svg">
            <text x="600" y="25" style="font-family: Arial; font-size: 16px; font-weight: bold; text-anchor: middle;">
                MIPS Datapath View
            </text>
        </svg>"#
        )
    }

    fn render_timeline_view(&self) -> String {
        format!(
            r#"<svg width="1000" height="400" xmlns="http://www.w3.org/2000/svg">
            <text x="500" y="25" style="font-family: Arial; font-size: 16px; font-weight: bold; text-anchor: middle;">
                Pipeline Timeline View
            </text>
        </svg>"#
        )
    }

    fn render_compact_view(&self) -> String {
        let mut svg = format!(
            r#"<svg width="600" height="150" xmlns="http://www.w3.org/2000/svg">
            <text x="300" y="25" style="font-family: Arial; font-size: 16px; font-weight: bold; text-anchor: middle;">
                Pipeline - Compact
            </text>"#
        );

        for (i, stage) in self.pipeline_stages.iter().enumerate() {
            let x = 50 + i * 100;
            let color = if stage.stalled { "#ffcdd2" } else { "#e3f2fd" };

            svg.push_str(&format!(
                r#"<circle cx="{}" cy="75" r="25" fill="{}" stroke="{}" stroke-width="1"/>"#,
                x, color, "#333"
            ));
            svg.push_str(&format!(
                r#"<text x="{}" y="80" style="font-family: Arial; font-size: 10px; text-anchor: middle;">{}</text>"#,
                x, &stage.name[0..1]
            ));
        }

        svg.push_str("</svg>");
        svg
    }

    /// Initialize default pipeline stages
    fn initialize_stages() -> Vec<PipelineStage> {
        vec![
            PipelineStage {
                name: "Fetch".to_string(),
                index: 0,
                instruction: None,
                stalled: false,
                stall_reason: None,
                utilization: 0.0,
            },
            PipelineStage {
                name: "Decode".to_string(),
                index: 1,
                instruction: None,
                stalled: false,
                stall_reason: None,
                utilization: 0.0,
            },
            PipelineStage {
                name: "Execute".to_string(),
                index: 2,
                instruction: None,
                stalled: false,
                stall_reason: None,
                utilization: 0.0,
            },
            PipelineStage {
                name: "Memory".to_string(),
                index: 3,
                instruction: None,
                stalled: false,
                stall_reason: None,
                utilization: 0.0,
            },
            PipelineStage {
                name: "Writeback".to_string(),
                index: 4,
                instruction: None,
                stalled: false,
                stall_reason: None,
                utilization: 0.0,
            },
        ]
    }

    /// Update pipeline statistics
    fn update_statistics(&mut self) {
        self.statistics.total_cycles += 1;

        let active_instructions = self
            .pipeline_stages
            .iter()
            .filter(|stage| stage.instruction.is_some())
            .count();

        if active_instructions > 0 {
            self.statistics.total_instructions += 1;
        }

        if self.statistics.total_cycles > 0 {
            self.statistics.ipc =
                self.statistics.total_instructions as f64 / self.statistics.total_cycles as f64;
        }

        let stalled_stages = self
            .pipeline_stages
            .iter()
            .filter(|stage| stage.stalled)
            .count();

        if stalled_stages > 0 {
            self.statistics.stall_cycles += 1;
        }

        if self.statistics.total_cycles > 0 {
            self.statistics.stall_percentage =
                (self.statistics.stall_cycles as f64 / self.statistics.total_cycles as f64) * 100.0;
        }
    }

    fn instruction_exists_in_history(&self, pc: u32) -> bool {
        self.instruction_history.iter().any(|inst| inst.pc == pc)
    }

    fn get_view_width(&self) -> u32 {
        match self.view_mode {
            PipelineViewMode::Horizontal => 1000,
            PipelineViewMode::Vertical => 400,
            PipelineViewMode::Datapath => 1200,
            PipelineViewMode::Timeline => 1000,
            PipelineViewMode::Compact => 600,
        }
    }

    fn get_view_height(&self) -> u32 {
        match self.view_mode {
            PipelineViewMode::Horizontal => 300,
            PipelineViewMode::Vertical => 800,
            PipelineViewMode::Datapath => 600,
            PipelineViewMode::Timeline => 400,
            PipelineViewMode::Compact => 150,
        }
    }

    fn calculate_data_version(&self) -> u64 {
        self.statistics.total_cycles + self.statistics.total_instructions
    }

    pub fn get_statistics(&self) -> &PipelineStatistics {
        &self.statistics
    }

    pub fn set_show_hazards(&mut self, show: bool) {
        self.show_hazards = show;
    }

    pub fn set_show_forwarding(&mut self, show: bool) {
        self.show_forwarding = show;
    }
}

impl Default for PipelineViewer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pipeline_viewer_creation() {
        let viewer = PipelineViewer::new();
        assert_eq!(viewer.pipeline_stages.len(), 5);
        assert_eq!(viewer.view_mode, PipelineViewMode::Horizontal);
    }

    #[test]
    fn test_render_horizontal_view() {
        let viewer = PipelineViewer::new();
        let result = viewer.render();
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.content_type, "image/svg+xml");
        assert!(output.content.len() > 0);
    }

    #[test]
    fn test_view_mode_switching() {
        let mut viewer = PipelineViewer::new();

        viewer.set_view_mode(PipelineViewMode::Compact);
        assert_eq!(viewer.view_mode, PipelineViewMode::Compact);

        let result = viewer.render();
        assert!(result.is_ok());
    }

    #[test]
    fn test_statistics_update() {
        let mut viewer = PipelineViewer::new();
        let initial_cycles = viewer.statistics.total_cycles;

        viewer.update_statistics();
        assert!(viewer.statistics.total_cycles > initial_cycles);
    }
}
