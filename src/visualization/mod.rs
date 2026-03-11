// # Enhanced Visualization Engine
//
// This module provides a comprehensive visualization system for the VMIPS simulator,
// supporting multiple rendering modes, real-time updates, and interactive features.

pub mod cache_viewer;
pub mod performance_viewer;
pub mod pipeline_viewer;
pub mod renderers;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub use cache_viewer::CacheViewer;
pub use performance_viewer::PerformanceViewer;
pub use pipeline_viewer::PipelineViewer;
pub use renderers::*;

/// Visualization update frequency
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UpdateFrequency {
    /// Update every N cycles
    EveryNCycles(u32),
    /// Update at fixed time intervals
    TimeInterval(Duration),
    /// Update immediately on state change
    Immediate,
    /// Manual update only
    Manual,
    /// Update when specific events occur
    EventDriven(Vec<VisualizationEvent>),
}

/// Events that can trigger visualization updates
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VisualizationEvent {
    /// Instruction executed
    InstructionExecuted,
    /// Pipeline stage changed
    PipelineStageChanged,
    /// Cache access occurred
    CacheAccess,
    /// Branch taken/not taken
    BranchEvent,
    /// Memory access
    MemoryAccess,
    /// Register modified
    RegisterModified,
    /// Breakpoint hit
    BreakpointHit,
}

/// Available visualization views
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VisualizationView {
    /// Pipeline stage visualization
    Pipeline {
        mode: PipelineViewMode,
        show_hazards: bool,
        show_forwarding: bool,
    },
    /// Cache hierarchy visualization
    Cache {
        cache_type: CacheVisualizationType,
        mode: CacheViewMode,
    },
    /// Performance metrics dashboard
    Performance {
        metrics: Vec<PerformanceMetric>,
        time_window: Duration,
    },
    /// Register file state
    Registers {
        highlight_changes: bool,
        group_by_type: bool,
    },
    /// Memory layout view
    Memory {
        start_address: u32,
        length: u32,
        format: MemoryDisplayFormat,
    },
    /// Instruction trace
    InstructionTrace {
        max_instructions: usize,
        show_disassembly: bool,
    },
}

/// Pipeline visualization modes
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PipelineViewMode {
    /// Traditional horizontal pipeline view
    Horizontal,
    /// Vertical pipeline layout
    Vertical,
    /// Datapath diagram
    Datapath,
    /// Timeline view showing instruction overlap
    Timeline,
    /// Compact view for small screens
    Compact,
}

/// Cache visualization types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CacheVisualizationType {
    L1Instruction,
    L1Data,
    L2Unified,
    AllLevels,
}

/// Cache visualization modes
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CacheViewMode {
    /// 2D grid view
    Grid,
    /// 3D visualization
    ThreeDimensional,
    /// Statistics only
    Statistics,
    /// Heat map showing access patterns
    HeatMap,
}

/// Performance metrics that can be visualized
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PerformanceMetric {
    InstructionsPerCycle,
    CacheHitRate,
    BranchPredictionAccuracy,
    PipelineUtilization,
    MemoryBandwidth,
    ExecutionTime,
    StallCycles,
    ThroughputGraph,
}

/// Memory display formats
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MemoryDisplayFormat {
    Hexdump,
    Disassembly,
    DataStructure,
    Graph,
}

/// Output formats for visualization export
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ExportFormat {
    SVG,
    PNG,
    HTML,
    JSON,
    CSV,
    PDF,
}

/// Visualization configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualizationConfig {
    /// Update frequency
    pub update_frequency: UpdateFrequency,
    /// Active views
    pub active_views: Vec<VisualizationView>,
    /// Color scheme
    pub color_scheme: ColorScheme,
    /// Animation settings
    pub animation: AnimationConfig,
    /// Layout preferences
    pub layout: LayoutConfig,
    /// Export settings
    pub export: ExportConfig,
}

/// Color schemes for visualization
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ColorScheme {
    Default,
    HighContrast,
    ColorBlind,
    Dark,
    Light,
    Custom(HashMap<String, String>),
}

/// Animation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationConfig {
    /// Whether animations are enabled
    pub enabled: bool,
    /// Animation duration
    pub duration: Duration,
    /// Animation easing function
    pub easing: EasingFunction,
    /// Frame rate for smooth animations
    pub frame_rate: u32,
}

/// Easing functions for animations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EasingFunction {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Bounce,
    Elastic,
}

/// Layout configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutConfig {
    /// Grid layout parameters
    pub grid_rows: u32,
    pub grid_cols: u32,
    /// Margins and padding
    pub margin: u32,
    pub padding: u32,
    /// Font settings
    pub font_family: String,
    pub font_size: u32,
    /// Responsive design
    pub responsive: bool,
}

/// Export configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportConfig {
    /// Default export format
    pub default_format: ExportFormat,
    /// Image resolution for raster exports
    pub resolution: (u32, u32),
    /// Quality settings
    pub quality: u32,
    /// Include metadata
    pub include_metadata: bool,
}

/// Render output containing visualization data
#[derive(Debug, Clone)]
pub struct RenderOutput {
    /// Content type (SVG, HTML, etc.)
    pub content_type: String,
    /// Rendered content
    pub content: Vec<u8>,
    /// Metadata about the render
    pub metadata: RenderMetadata,
    /// Timestamp when rendered
    pub timestamp: Instant,
}

/// Metadata for rendered output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderMetadata {
    /// View type that was rendered
    pub view_type: String,
    /// Dimensions
    pub width: u32,
    pub height: u32,
    /// Render time in milliseconds
    pub render_time_ms: u64,
    /// Data version/hash
    pub data_version: u64,
}

/// Main visualization engine
pub struct VisualizationEngine {
    /// Registered renderers
    renderers: HashMap<String, Box<dyn Renderer + Send + Sync>>,
    /// Current configuration
    config: VisualizationConfig,
    /// Active visualization views
    active_views: HashMap<String, VisualizationView>,
    /// Update frequency tracking
    last_update: Instant,
    /// Cached render outputs
    render_cache: HashMap<String, RenderOutput>,
    /// Event subscribers
    event_subscribers: Vec<Box<dyn VisualizationEventHandler + Send + Sync>>,
    /// Performance metrics
    metrics: VisualizationMetrics,
}

/// Trait for visualization event handlers
pub trait VisualizationEventHandler {
    fn handle_event(&mut self, event: VisualizationEvent, data: &dyn std::any::Any);
}

/// Performance metrics for the visualization engine
#[derive(Debug, Default)]
pub struct VisualizationMetrics {
    pub total_renders: u64,
    pub total_render_time: Duration,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub events_processed: u64,
}

impl VisualizationEngine {
    /// Create a new visualization engine
    pub fn new() -> Self {
        let mut engine = Self {
            renderers: HashMap::new(),
            config: VisualizationConfig::default(),
            active_views: HashMap::new(),
            last_update: Instant::now(),
            render_cache: HashMap::new(),
            event_subscribers: Vec::new(),
            metrics: VisualizationMetrics::default(),
        };

        // Register default renderers
        engine.register_default_renderers();
        engine
    }

    /// Register a renderer for a specific view type
    pub fn register_renderer<R>(&mut self, name: String, renderer: R)
    where
        R: Renderer + Send + Sync + 'static,
    {
        self.renderers.insert(name, Box::new(renderer));
    }

    /// Update visualization with new simulator state
    pub fn update_visualization<T>(&mut self, state: &T) -> Result<(), String>
    where
        T: std::any::Any,
    {
        // Check if update is needed based on frequency
        if !self.should_update() {
            return Ok(());
        }

        // Update all active views
        for (view_id, view) in &self.active_views {
            if let Some(renderer) = self.get_renderer_for_view(view) {
                let start_time = Instant::now();

                match renderer.render(state) {
                    Ok(output) => {
                        let render_time = start_time.elapsed();
                        self.metrics.total_renders += 1;
                        self.metrics.total_render_time += render_time;

                        // Cache the result
                        self.render_cache.insert(view_id.clone(), output);
                    },
                    Err(e) => {
                        log::error!("Failed to render view {}: {}", view_id, e);
                    },
                }
            }
        }

        self.last_update = Instant::now();
        Ok(())
    }

    /// Add a new visualization view
    pub fn add_view(&mut self, view_id: String, view: VisualizationView) {
        self.active_views.insert(view_id, view);
    }

    /// Remove a visualization view
    pub fn remove_view(&mut self, view_id: &str) -> bool {
        self.active_views.remove(view_id).is_some()
    }

    /// Get rendered output for a view
    pub fn get_render_output(&mut self, view_id: &str) -> Option<&RenderOutput> {
        if let Some(output) = self.render_cache.get(view_id) {
            self.metrics.cache_hits += 1;
            Some(output)
        } else {
            self.metrics.cache_misses += 1;
            None
        }
    }

    /// Export visualization to specified format
    pub fn export_visualization(
        &self,
        view_id: &str,
        format: ExportFormat,
    ) -> Result<Vec<u8>, String> {
        if let Some(output) = self.render_cache.get(view_id) {
            match format {
                ExportFormat::SVG | ExportFormat::HTML => Ok(output.content.clone()),
                ExportFormat::PNG => {
                    // Would need image conversion library
                    Err("PNG export not implemented".to_string())
                },
                ExportFormat::JSON => {
                    // Serialize metadata as JSON
                    Ok(serde_json::to_vec(&output.metadata)
                        .map_err(|e| format!("JSON serialization failed: {}", e))?)
                },
                _ => Err(format!("Export format {:?} not supported", format)),
            }
        } else {
            Err(format!("No render output found for view {}", view_id))
        }
    }

    /// Subscribe to visualization events
    pub fn subscribe_to_events<H>(&mut self, handler: H)
    where
        H: VisualizationEventHandler + Send + Sync + 'static,
    {
        self.event_subscribers.push(Box::new(handler));
    }

    /// Process a visualization event
    pub fn process_event(&mut self, event: VisualizationEvent, data: &dyn std::any::Any) {
        self.metrics.events_processed += 1;

        // Notify all subscribers
        for handler in &mut self.event_subscribers {
            handler.handle_event(event.clone(), data);
        }

        // Check if this event should trigger an update
        if self.should_update_on_event(&event) {
            // Force update on next call to update_visualization
            self.last_update = Instant::now() - Duration::from_secs(1);
        }
    }

    /// Set visualization configuration
    pub fn set_config(&mut self, config: VisualizationConfig) {
        self.config = config;
    }

    /// Get current configuration
    pub fn get_config(&self) -> &VisualizationConfig {
        &self.config
    }

    /// Get visualization metrics
    pub fn get_metrics(&self) -> &VisualizationMetrics {
        &self.metrics
    }

    /// Clear render cache
    pub fn clear_cache(&mut self) {
        self.render_cache.clear();
    }

    /// Check if visualization should update based on frequency settings
    fn should_update(&self) -> bool {
        match &self.config.update_frequency {
            UpdateFrequency::TimeInterval(interval) => self.last_update.elapsed() >= *interval,
            UpdateFrequency::Immediate => true,
            UpdateFrequency::Manual => false,
            UpdateFrequency::EveryNCycles(_) => {
                // Would need cycle count from simulator
                true // Simplified
            },
            UpdateFrequency::EventDriven(_) => false, // Only update on specific events
        }
    }

    /// Check if specific event should trigger update
    fn should_update_on_event(&self, event: &VisualizationEvent) -> bool {
        if let UpdateFrequency::EventDriven(events) = &self.config.update_frequency {
            events.contains(event)
        } else if matches!(self.config.update_frequency, UpdateFrequency::Immediate) {
            true
        } else {
            false
        }
    }

    /// Get appropriate renderer for a view
    fn get_renderer_for_view(
        &self,
        view: &VisualizationView,
    ) -> Option<&Box<dyn Renderer + Send + Sync>> {
        let renderer_name = match view {
            VisualizationView::Pipeline { .. } => "pipeline",
            VisualizationView::Cache { .. } => "cache",
            VisualizationView::Performance { .. } => "performance",
            VisualizationView::Registers { .. } => "registers",
            VisualizationView::Memory { .. } => "memory",
            VisualizationView::InstructionTrace { .. } => "instruction_trace",
        };

        self.renderers.get(renderer_name)
    }

    /// Register default renderers
    fn register_default_renderers(&mut self) {
        self.register_renderer("pipeline".to_string(), PipelineRenderer::new());
        self.register_renderer("cache".to_string(), CacheRenderer::new());
        self.register_renderer("performance".to_string(), PerformanceRenderer::new());
        self.register_renderer("registers".to_string(), RegisterRenderer::new());
        self.register_renderer("memory".to_string(), MemoryRenderer::new());
        self.register_renderer(
            "instruction_trace".to_string(),
            InstructionTraceRenderer::new(),
        );
    }
}

impl Default for VisualizationEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for VisualizationConfig {
    fn default() -> Self {
        Self {
            update_frequency: UpdateFrequency::TimeInterval(Duration::from_millis(100)),
            active_views: Vec::new(),
            color_scheme: ColorScheme::Default,
            animation: AnimationConfig {
                enabled: true,
                duration: Duration::from_millis(300),
                easing: EasingFunction::EaseInOut,
                frame_rate: 60,
            },
            layout: LayoutConfig {
                grid_rows: 2,
                grid_cols: 2,
                margin: 10,
                padding: 5,
                font_family: "Arial".to_string(),
                font_size: 12,
                responsive: true,
            },
            export: ExportConfig {
                default_format: ExportFormat::SVG,
                resolution: (1920, 1080),
                quality: 95,
                include_metadata: true,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_visualization_engine_creation() {
        let engine = VisualizationEngine::new();
        assert!(engine.renderers.len() > 0);
        assert_eq!(engine.active_views.len(), 0);
    }

    #[test]
    fn test_add_remove_views() {
        let mut engine = VisualizationEngine::new();

        let view = VisualizationView::Pipeline {
            mode: PipelineViewMode::Horizontal,
            show_hazards: true,
            show_forwarding: false,
        };

        engine.add_view("test_pipeline".to_string(), view);
        assert_eq!(engine.active_views.len(), 1);

        assert!(engine.remove_view("test_pipeline"));
        assert_eq!(engine.active_views.len(), 0);
    }

    #[test]
    fn test_config_management() {
        let mut engine = VisualizationEngine::new();
        let config = VisualizationConfig::default();

        engine.set_config(config.clone());
        assert_eq!(
            engine.get_config().update_frequency,
            config.update_frequency
        );
    }

    #[test]
    fn test_event_processing() {
        let mut engine = VisualizationEngine::new();
        let initial_events = engine.get_metrics().events_processed;

        engine.process_event(VisualizationEvent::InstructionExecuted, &());
        assert_eq!(engine.get_metrics().events_processed, initial_events + 1);
    }
}
