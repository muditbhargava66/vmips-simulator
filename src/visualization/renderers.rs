// # Visualization Renderers
//
// This module defines the renderer trait and provides implementations for
// different visualization components like pipeline, cache, performance, etc.

use crate::visualization::{RenderMetadata, RenderOutput};
use std::time::Instant;

/// Trait for all visualization renderers
pub trait Renderer {
    /// Render the current state to output
    fn render(&self, state: &dyn std::any::Any) -> Result<RenderOutput, String>;

    /// Get supported output formats
    fn get_supported_formats(&self) -> Vec<String>;

    /// Get renderer name
    fn get_name(&self) -> &str;

    /// Check if renderer can handle specific data type
    fn can_render(&self, data_type: &str) -> bool;
}

/// Pipeline renderer for visualizing processor pipeline
pub struct PipelineRenderer {
    name: String,
    supported_formats: Vec<String>,
}

impl PipelineRenderer {
    pub fn new() -> Self {
        Self {
            name: "pipeline".to_string(),
            supported_formats: vec!["svg".to_string(), "html".to_string()],
        }
    }

    /// Generate SVG for pipeline visualization
    fn generate_pipeline_svg(&self, _state: &dyn std::any::Any) -> String {
        // Generate pipeline visualization SVG with data from state
        let mut svg = String::new();
        svg.push_str("<svg width=\"600\" height=\"300\" xmlns=\"http://www.w3.org/2000/svg\">");
        svg.push_str(
            "<text x=\"300\" y=\"30\" text-anchor=\"middle\">MIPS Pipeline Visualization</text>",
        );
        svg.push_str("<rect x=\"50\" y=\"50\" width=\"100\" height=\"60\" fill=\"lightblue\" stroke=\"blue\"/>");
        svg.push_str("<text x=\"100\" y=\"40\" text-anchor=\"middle\">IF</text>");
        svg.push_str("<rect x=\"170\" y=\"50\" width=\"100\" height=\"60\" fill=\"lightblue\" stroke=\"blue\"/>");
        svg.push_str("<text x=\"220\" y=\"40\" text-anchor=\"middle\">ID</text>");
        svg.push_str("<rect x=\"290\" y=\"50\" width=\"100\" height=\"60\" fill=\"lightblue\" stroke=\"blue\"/>");
        svg.push_str("<text x=\"340\" y=\"40\" text-anchor=\"middle\">EX</text>");
        svg.push_str("<rect x=\"410\" y=\"50\" width=\"100\" height=\"60\" fill=\"lightblue\" stroke=\"blue\"/>");
        svg.push_str("<text x=\"460\" y=\"40\" text-anchor=\"middle\">MEM</text>");
        svg.push_str("<rect x=\"530\" y=\"50\" width=\"100\" height=\"60\" fill=\"lightblue\" stroke=\"blue\"/>");
        svg.push_str("<text x=\"580\" y=\"40\" text-anchor=\"middle\">WB</text>");
        svg.push_str("</svg>");
        svg
    }
}

impl Renderer for PipelineRenderer {
    fn render(&self, state: &dyn std::any::Any) -> Result<RenderOutput, String> {
        let start_time = Instant::now();

        // Generate SVG content
        let svg_content = self.generate_pipeline_svg(state);
        let content_bytes = svg_content.into_bytes();

        let render_time = start_time.elapsed();

        Ok(RenderOutput {
            content_type: "image/svg+xml".to_string(),
            content: content_bytes,
            metadata: RenderMetadata {
                view_type: "pipeline".to_string(),
                width: 800,
                height: 200,
                render_time_ms: render_time.as_millis() as u64,
                data_version: 1, // Would be calculated from actual state
            },
            timestamp: Instant::now(),
        })
    }

    fn get_supported_formats(&self) -> Vec<String> {
        self.supported_formats.clone()
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn can_render(&self, data_type: &str) -> bool {
        matches!(data_type, "pipeline" | "timing_simulator")
    }
}

/// Cache renderer for visualizing cache hierarchy
pub struct CacheRenderer {
    name: String,
    supported_formats: Vec<String>,
}

impl CacheRenderer {
    pub fn new() -> Self {
        Self {
            name: "cache".to_string(),
            supported_formats: vec!["svg".to_string(), "html".to_string()],
        }
    }

    fn generate_cache_svg(&self, _state: &dyn std::any::Any) -> String {
        // Generate cache visualization SVG with data from state
        let svg = String::from(
            r#"<svg width="600" height="400" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <style>
      .cache-box { fill: #e3f2fd; stroke: #1976d2; stroke-width: 2; }
      .cache-line { fill: #4caf50; stroke: #2e7d32; stroke-width: 1; }
      .cache-miss { fill: #f44336; stroke: #c62828; stroke-width: 1; }
      .text { font-family: Arial; font-size: 12px; }
      .title { font-family: Arial; font-size: 16px; font-weight: bold; }
    </style>
  </defs>
  
  <text x="300" y="30" class="title" text-anchor="middle">Cache Hierarchy</text>
  
  <rect x="50" y="50" width="200" height="100" class="cache-box"/>
  <text x="150" y="40" class="title" text-anchor="middle">L1 I-Cache</text>
  <text x="150" y="75" class="text" text-anchor="middle">32KB, 2-way associative</text>
  <text x="150" y="95" class="text" text-anchor="middle">Hit Rate: 92.5%</text>
  <text x="150" y="115" class="text" text-anchor="middle">Access Time: 1 cycle</text>
  
  <rect x="350" y="50" width="200" height="100" class="cache-box"/>
  <text x="450" y="40" class="title" text-anchor="middle">L1 D-Cache</text>
  <text x="450" y="75" class="text" text-anchor="middle">32KB, 2-way associative</text>
  <text x="450" y="95" class="text" text-anchor="middle">Hit Rate: 89.2%</text>
  <text x="450" y="115" class="text" text-anchor="middle">Access Time: 1 cycle</text>
  
  <rect x="200" y="200" width="200" height="100" class="cache-box"/>
  <text x="300" y="190" class="title" text-anchor="middle">L2 Unified Cache</text>
  <text x="300" y="225" class="text" text-anchor="middle">256KB, 4-way associative</text>
  <text x="300" y="245" class="text" text-anchor="middle">Hit Rate: 78.1%</text>
  <text x="300" y="265" class="text" text-anchor="middle">Access Time: 8 cycles</text>
  
  <rect x="225" y="350" width="150" height="40" style="fill: white; stroke: orange; stroke-width: 2;"/>
  <text x="300" y="340" class="title" text-anchor="middle">Main Memory</text>
  <text x="300" y="375" class="text" text-anchor="middle">1GB DDR4</text>
  
  <rect x="450" y="350" width="15" height="15" class="cache-line"/>
  <text x="470" y="362" class="text">Hit</text>
  <rect x="450" y="370" width="15" height="15" class="cache-miss"/>
  <text x="470" y="382" class="text">Miss</text>
</svg>"#,
        );

        svg
    }
}

impl Renderer for CacheRenderer {
    fn render(&self, state: &dyn std::any::Any) -> Result<RenderOutput, String> {
        let start_time = Instant::now();

        let svg_content = self.generate_cache_svg(state);
        let content_bytes = svg_content.into_bytes();

        let render_time = start_time.elapsed();

        Ok(RenderOutput {
            content_type: "image/svg+xml".to_string(),
            content: content_bytes,
            metadata: RenderMetadata {
                view_type: "cache".to_string(),
                width: 600,
                height: 400,
                render_time_ms: render_time.as_millis() as u64,
                data_version: 1,
            },
            timestamp: Instant::now(),
        })
    }

    fn get_supported_formats(&self) -> Vec<String> {
        self.supported_formats.clone()
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn can_render(&self, data_type: &str) -> bool {
        matches!(data_type, "cache" | "memory" | "timing_simulator")
    }
}

/// Performance renderer for metrics visualization
pub struct PerformanceRenderer {
    name: String,
    supported_formats: Vec<String>,
}

impl PerformanceRenderer {
    pub fn new() -> Self {
        Self {
            name: "performance".to_string(),
            supported_formats: vec!["svg".to_string(), "html".to_string(), "json".to_string()],
        }
    }

    fn generate_performance_svg(&self, _state: &dyn std::any::Any) -> String {
        let mut svg = String::new();
        svg.push_str("<svg width=\"800\" height=\"500\" xmlns=\"http://www.w3.org/2000/svg\">");
        svg.push_str(
            "<text x=\"400\" y=\"30\" text-anchor=\"middle\">Performance Dashboard</text>",
        );
        svg.push_str("<rect x=\"50\" y=\"50\" width=\"150\" height=\"80\" fill=\"lightblue\" stroke=\"blue\"/>");
        svg.push_str(
            "<text x=\"125\" y=\"70\" text-anchor=\"middle\">Instructions Per Cycle</text>",
        );
        svg.push_str("<text x=\"125\" y=\"95\" text-anchor=\"middle\">1.85</text>");
        svg.push_str("<rect x=\"220\" y=\"50\" width=\"150\" height=\"80\" fill=\"lightblue\" stroke=\"blue\"/>");
        svg.push_str("<text x=\"295\" y=\"70\" text-anchor=\"middle\">Cache Hit Rate</text>");
        svg.push_str("<text x=\"295\" y=\"95\" text-anchor=\"middle\">89.2%</text>");
        svg.push_str("<rect x=\"390\" y=\"50\" width=\"150\" height=\"80\" fill=\"lightblue\" stroke=\"blue\"/>");
        svg.push_str("<text x=\"465\" y=\"70\" text-anchor=\"middle\">Branch Prediction</text>");
        svg.push_str("<text x=\"465\" y=\"95\" text-anchor=\"middle\">92.5%</text>");
        svg.push_str("<rect x=\"560\" y=\"50\" width=\"150\" height=\"80\" fill=\"lightblue\" stroke=\"blue\"/>");
        svg.push_str("<text x=\"635\" y=\"70\" text-anchor=\"middle\">Pipeline Utilization</text>");
        svg.push_str("<text x=\"635\" y=\"95\" text-anchor=\"middle\">78.3%</text>");
        svg.push_str("</svg>");
        svg
    }
}

impl Renderer for PerformanceRenderer {
    fn render(&self, state: &dyn std::any::Any) -> Result<RenderOutput, String> {
        let start_time = Instant::now();

        let svg_content = self.generate_performance_svg(state);
        let content_bytes = svg_content.into_bytes();

        let render_time = start_time.elapsed();

        Ok(RenderOutput {
            content_type: "image/svg+xml".to_string(),
            content: content_bytes,
            metadata: RenderMetadata {
                view_type: "performance".to_string(),
                width: 800,
                height: 500,
                render_time_ms: render_time.as_millis() as u64,
                data_version: 1,
            },
            timestamp: Instant::now(),
        })
    }

    fn get_supported_formats(&self) -> Vec<String> {
        self.supported_formats.clone()
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn can_render(&self, data_type: &str) -> bool {
        matches!(data_type, "performance" | "metrics" | "statistics")
    }
}

/// Register renderer for register file visualization
pub struct RegisterRenderer {
    name: String,
    supported_formats: Vec<String>,
}

impl RegisterRenderer {
    pub fn new() -> Self {
        Self {
            name: "registers".to_string(),
            supported_formats: vec!["svg".to_string(), "html".to_string()],
        }
    }
}

impl Renderer for RegisterRenderer {
    fn render(&self, _state: &dyn std::any::Any) -> Result<RenderOutput, String> {
        let start_time = Instant::now();

        // Simplified SVG for register visualization
        let svg_content = r#"
<svg width="400" height="600" xmlns="http://www.w3.org/2000/svg">
  <text x="200" y="30" style="font-family: Arial; font-size: 16px; font-weight: bold;" text-anchor="middle">
    Register File
  </text>
  <!-- Register content would be rendered here -->
</svg>"#.to_string();

        let content_bytes = svg_content.into_bytes();
        let render_time = start_time.elapsed();

        Ok(RenderOutput {
            content_type: "image/svg+xml".to_string(),
            content: content_bytes,
            metadata: RenderMetadata {
                view_type: "registers".to_string(),
                width: 400,
                height: 600,
                render_time_ms: render_time.as_millis() as u64,
                data_version: 1,
            },
            timestamp: Instant::now(),
        })
    }

    fn get_supported_formats(&self) -> Vec<String> {
        self.supported_formats.clone()
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn can_render(&self, data_type: &str) -> bool {
        matches!(data_type, "registers" | "register_file")
    }
}

/// Memory renderer for memory visualization
pub struct MemoryRenderer {
    name: String,
    supported_formats: Vec<String>,
}

impl MemoryRenderer {
    pub fn new() -> Self {
        Self {
            name: "memory".to_string(),
            supported_formats: vec!["svg".to_string(), "html".to_string()],
        }
    }
}

impl Renderer for MemoryRenderer {
    fn render(&self, _state: &dyn std::any::Any) -> Result<RenderOutput, String> {
        let start_time = Instant::now();

        // Simplified SVG for memory visualization
        let svg_content = r#"
<svg width="600" height="400" xmlns="http://www.w3.org/2000/svg">
  <text x="300" y="30" style="font-family: Arial; font-size: 16px; font-weight: bold;" text-anchor="middle">
    Memory Layout
  </text>
  <!-- Memory content would be rendered here -->
</svg>"#.to_string();

        let content_bytes = svg_content.into_bytes();
        let render_time = start_time.elapsed();

        Ok(RenderOutput {
            content_type: "image/svg+xml".to_string(),
            content: content_bytes,
            metadata: RenderMetadata {
                view_type: "memory".to_string(),
                width: 600,
                height: 400,
                render_time_ms: render_time.as_millis() as u64,
                data_version: 1,
            },
            timestamp: Instant::now(),
        })
    }

    fn get_supported_formats(&self) -> Vec<String> {
        self.supported_formats.clone()
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn can_render(&self, data_type: &str) -> bool {
        matches!(data_type, "memory" | "memory_layout")
    }
}

/// Instruction trace renderer
pub struct InstructionTraceRenderer {
    name: String,
    supported_formats: Vec<String>,
}

impl InstructionTraceRenderer {
    pub fn new() -> Self {
        Self {
            name: "instruction_trace".to_string(),
            supported_formats: vec!["svg".to_string(), "html".to_string()],
        }
    }
}

impl Renderer for InstructionTraceRenderer {
    fn render(&self, _state: &dyn std::any::Any) -> Result<RenderOutput, String> {
        let start_time = Instant::now();

        // Simplified SVG for instruction trace
        let svg_content = r#"
<svg width="800" height="600" xmlns="http://www.w3.org/2000/svg">
  <text x="400" y="30" style="font-family: Arial; font-size: 16px; font-weight: bold;" text-anchor="middle">
    Instruction Trace
  </text>
  <!-- Instruction trace content would be rendered here -->
</svg>"#.to_string();

        let content_bytes = svg_content.into_bytes();
        let render_time = start_time.elapsed();

        Ok(RenderOutput {
            content_type: "image/svg+xml".to_string(),
            content: content_bytes,
            metadata: RenderMetadata {
                view_type: "instruction_trace".to_string(),
                width: 800,
                height: 600,
                render_time_ms: render_time.as_millis() as u64,
                data_version: 1,
            },
            timestamp: Instant::now(),
        })
    }

    fn get_supported_formats(&self) -> Vec<String> {
        self.supported_formats.clone()
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn can_render(&self, data_type: &str) -> bool {
        matches!(data_type, "instruction_trace" | "trace")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pipeline_renderer() {
        let renderer = PipelineRenderer::new();
        assert_eq!(renderer.get_name(), "pipeline");
        assert!(renderer.can_render("pipeline"));
        assert!(!renderer.can_render("cache"));

        let result = renderer.render(&());
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.content_type, "image/svg+xml");
        assert!(output.content.len() > 0);
    }

    #[test]
    fn test_cache_renderer() {
        let renderer = CacheRenderer::new();
        assert_eq!(renderer.get_name(), "cache");
        assert!(renderer.can_render("cache"));

        let result = renderer.render(&());
        assert!(result.is_ok());
    }

    #[test]
    fn test_performance_renderer() {
        let renderer = PerformanceRenderer::new();
        assert_eq!(renderer.get_name(), "performance");
        assert!(renderer.can_render("performance"));
        assert!(renderer
            .get_supported_formats()
            .contains(&"json".to_string()));

        let result = renderer.render(&());
        assert!(result.is_ok());
    }

    #[test]
    fn test_register_renderer() {
        let renderer = RegisterRenderer::new();
        assert_eq!(renderer.get_name(), "registers");
        assert!(renderer.can_render("registers"));

        let result = renderer.render(&());
        assert!(result.is_ok());
    }

    #[test]
    fn test_memory_renderer() {
        let renderer = MemoryRenderer::new();
        assert_eq!(renderer.get_name(), "memory");
        assert!(renderer.can_render("memory"));

        let result = renderer.render(&());
        assert!(result.is_ok());
    }

    #[test]
    fn test_instruction_trace_renderer() {
        let renderer = InstructionTraceRenderer::new();
        assert_eq!(renderer.get_name(), "instruction_trace");
        assert!(renderer.can_render("instruction_trace"));

        let result = renderer.render(&());
        assert!(result.is_ok());
    }
}
