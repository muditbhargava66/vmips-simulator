# 📊 Advanced Visualization Guide

The VMIPS Simulator v0.3.0 includes a comprehensive visualization engine that provides real-time, interactive views of processor state and performance metrics. This guide covers all visualization features and how to use them effectively.

## 🚀 Quick Start

### Enable Visualization Features

```bash
# Build with visualization support
cargo build --features visualization

# Run timing simulator with visualization
cargo run --features visualization --bin vmips_rust timing --visualize

# Run with web interface for interactive visualization
cargo run --features "web,visualization" --bin vmips_rust web --port 8080
```

### Basic Usage

```bash
# Enable different visualization modes
cargo run --features visualization -- timing --visualize --pipeline --cache --performance

# Export visualizations to different formats
cargo run --features visualization -- timing --export-svg pipeline.svg
```

## 🎨 Visualization Components

### 1. Real-time Pipeline Viewer

The pipeline viewer provides multiple representations of the MIPS processor pipeline:

#### Viewing Modes

| Mode | Description | Best For |
|------|-------------|----------|
| **Horizontal** | Traditional left-to-right pipeline view | Understanding instruction flow |
| **Vertical** | Top-to-bottom pipeline representation | Compact displays |
| **Datapath** | Detailed datapath with multiplexers and ALUs | Architecture understanding |
| **Timeline** | Instruction timing diagram with overlaps | Performance analysis |
| **Compact** | Minimal space representation | Dashboard integration |

#### Features

- **Real-time Updates**: Pipeline state updates every cycle
- **Instruction Tracking**: Follow specific instructions through stages
- **Hazard Detection**: Visual indicators for pipeline hazards
- **Performance Metrics**: CPI, stall rates, and efficiency indicators
- **Interactive Controls**: Zoom, pan, and filter capabilities

#### Example Usage

```rust
use vmips_rust::visualization::{PipelineViewer, ViewingMode};

let mut viewer = PipelineViewer::new();
viewer.set_viewing_mode(ViewingMode::Horizontal);
viewer.enable_real_time_updates(true);
viewer.set_update_frequency(60); // 60 FPS

// Render pipeline state
let svg = viewer.render(&simulator_state)?;
```

### 2. 3D Cache Visualization

Advanced cache hierarchy visualization with multiple representation modes:

#### Cache Views

- **Grid View**: Traditional set/way grid representation
- **3D View**: Three-dimensional cache visualization
- **Statistics View**: Hit/miss rates and performance metrics
- **Heat Map**: Access pattern visualization with color coding

#### Supported Cache Types

- **L1 Instruction Cache**: Program memory cache visualization
- **L1 Data Cache**: Data access pattern analysis
- **L2 Unified Cache**: Combined instruction/data cache view
- **Custom Cache Configurations**: User-defined cache hierarchies

#### Interactive Features

- **Drill-down**: Click on cache sets to see detailed information
- **Time-based Analysis**: Historical access pattern visualization
- **Export Capabilities**: Save cache analysis as images or data
- **Real-time Monitoring**: Live cache performance tracking

#### Example Configuration

```rust
use vmips_rust::visualization::{CacheViewer, CacheVisualizationMode};

let mut cache_viewer = CacheViewer::new();
cache_viewer.set_visualization_mode(CacheVisualizationMode::ThreeDimensional);
cache_viewer.enable_heat_map(true);
cache_viewer.set_cache_type(CacheType::L1Data);

// Configure 3D rendering parameters
cache_viewer.set_3d_options(CacheViewer3DOptions {
    rotation_x: 45.0,
    rotation_y: 30.0,
    zoom_level: 1.2,
    show_labels: true,
});
```

### 3. Performance Analytics Dashboard

Comprehensive real-time performance monitoring with interactive charts:

#### Available Metrics

| Metric | Description | Chart Type |
|--------|-------------|------------|
| **Instructions Per Cycle (IPC)** | Execution efficiency | Line Chart |
| **Cache Hit Rates** | Memory hierarchy performance | Bar Chart + Heat Map |
| **Branch Prediction Accuracy** | Branch predictor effectiveness | Gauge + History |
| **Pipeline Utilization** | Stage occupancy rates | Stacked Area Chart |
| **Memory Bandwidth** | Data transfer rates | Real-time Graph |
| **Execution Time** | Instruction timing analysis | Timeline |
| **Stall Cycles** | Pipeline stall analysis | Histogram |

#### Dashboard Features

- **Customizable Layout**: Drag-and-drop widget arrangement
- **Real-time Updates**: Live metric streaming
- **Historical Data**: Time-series analysis with zoom/pan
- **Alert System**: Configurable performance thresholds
- **Export Options**: Data export in multiple formats

#### Example Dashboard Setup

```rust
use vmips_rust::visualization::{PerformanceViewer, PerformanceMetric};

let mut dashboard = PerformanceViewer::new();

// Add performance metrics
dashboard.add_metric(PerformanceMetric::InstructionsPerCycle);
dashboard.add_metric(PerformanceMetric::CacheHitRate);
dashboard.add_metric(PerformanceMetric::BranchPredictionAccuracy);

// Configure real-time updates
dashboard.set_update_frequency(UpdateFrequency::HighFrequency); // 30 FPS
dashboard.enable_historical_data(Duration::from_secs(300)); // 5 minutes

// Set up alerts
dashboard.add_alert(PerformanceMetric::CacheHitRate, 
                   AlertThreshold::Below(0.8)); // Alert if hit rate < 80%
```

## 🎛️ Configuration Options

### Visualization Engine Configuration

```rust
use vmips_rust::visualization::{VisualizationConfig, ColorScheme, AnimationConfig};

let config = VisualizationConfig {
    update_frequency: UpdateFrequency::HighFrequency,
    color_scheme: ColorScheme::Dark,
    animation: AnimationConfig {
        enabled: true,
        duration: Duration::from_millis(250),
        easing: EasingFunction::EaseInOut,
        frame_rate: 60,
    },
    export: ExportConfig {
        default_format: ExportFormat::SVG,
        resolution: (1920, 1080),
        quality: 95,
        include_metadata: true,
    },
};
```

### Color Schemes and Themes

- **Default**: Standard blue/green color palette
- **High Contrast**: Black/white with high contrast ratios
- **Color Blind**: Color-blind friendly palette
- **Dark**: Dark theme for low-light environments
- **Light**: Light theme for bright environments
- **Custom**: User-defined color mappings

### Animation Settings

- **Linear**: Constant speed transitions
- **Ease In/Out**: Smooth acceleration/deceleration
- **Bounce**: Elastic bounce effects
- **Elastic**: Spring-like animations

## 📤 Export and Integration

### Supported Export Formats

| Format | Use Case | Features |
|--------|----------|----------|
| **SVG** | Vector graphics, web integration | Scalable, interactive |
| **PNG** | Raster images, presentations | High quality, widely supported |
| **HTML** | Interactive web pages | Embedded controls, responsive |
| **JSON** | Data analysis, custom processing | Raw data, programmatic access |
| **CSV** | Spreadsheet analysis | Tabular data, statistical analysis |
| **PDF** | Reports, documentation | Print-ready, professional |

### Export Examples

```bash
# Export pipeline visualization as SVG
cargo run --features visualization -- timing --export-svg pipeline.svg

# Export performance data as JSON
cargo run --features visualization -- timing --export-json performance.json

# Export cache analysis as HTML with interactivity
cargo run --features visualization -- timing --export-html cache_analysis.html
```

### Programmatic Export

```rust
use vmips_rust::visualization::{VisualizationEngine, ExportFormat};

let engine = VisualizationEngine::new();

// Export specific views
let svg_data = engine.export_visualization("pipeline", ExportFormat::SVG)?;
let json_data = engine.export_visualization("performance", ExportFormat::JSON)?;

// Batch export all active views
let exports = engine.export_all_views(ExportFormat::PNG)?;
```

## 🌐 Web Interface Integration

### Real-time Web Visualization

When running with the web interface, all visualizations are available through the browser:

```bash
# Start web server with visualization
cargo run --features "web,visualization" --bin vmips_rust web --port 8080

# Access visualizations at:
# http://localhost:8080/visualization/pipeline
# http://localhost:8080/visualization/cache
# http://localhost:8080/visualization/performance
```

### WebSocket Updates

Real-time visualization updates are pushed via WebSocket connections:

```javascript
// Connect to visualization WebSocket
const ws = new WebSocket('ws://localhost:8080/ws/visualization');

ws.onmessage = function(event) {
    const update = JSON.parse(event.data);
    
    switch(update.type) {
        case 'pipeline_update':
            updatePipelineVisualization(update.data);
            break;
        case 'cache_update':
            updateCacheVisualization(update.data);
            break;
        case 'performance_update':
            updatePerformanceDashboard(update.data);
            break;
    }
};
```

### REST API for Visualization Control

```bash
# Get available visualizations
curl http://localhost:8080/api/v1/visualization/views

# Configure visualization settings
curl -X POST http://localhost:8080/api/v1/visualization/config \
  -H "Content-Type: application/json" \
  -d '{"color_scheme": "Dark", "update_frequency": "HighFrequency"}'

# Export visualization
curl http://localhost:8080/api/v1/visualization/export/pipeline/svg > pipeline.svg
```

## 🎯 Advanced Features

### Custom Renderers

Create custom visualization renderers for specialized views:

```rust
use vmips_rust::visualization::{Renderer, RenderOutput};

struct CustomRenderer {
    name: String,
}

impl Renderer for CustomRenderer {
    fn render(&self, state: &dyn std::any::Any) -> Result<RenderOutput, String> {
        // Custom rendering logic
        let content = self.generate_custom_visualization(state)?;
        
        Ok(RenderOutput {
            content_type: "image/svg+xml".to_string(),
            content: content.into_bytes(),
            metadata: RenderMetadata {
                view_type: "custom".to_string(),
                width: 800,
                height: 600,
                render_time_ms: 15,
                data_version: 1,
            },
            timestamp: Instant::now(),
        })
    }
}

// Register custom renderer
let mut engine = VisualizationEngine::new();
engine.register_renderer("custom".to_string(), CustomRenderer::new());
```

### Event-Driven Updates

Visualizations can respond to specific simulator events:

```rust
use vmips_rust::visualization::{VisualizationEvent, VisualizationEventHandler};

struct BreakpointVisualizer;

impl VisualizationEventHandler for BreakpointVisualizer {
    fn handle_event(&mut self, event: VisualizationEvent, data: &dyn std::any::Any) {
        match event {
            VisualizationEvent::BreakpointHit => {
                // Highlight current instruction in pipeline
                self.highlight_current_instruction(data);
            }
            VisualizationEvent::StateChanged => {
                // Update all visualization views
                self.refresh_all_views();
            }
            _ => {}
        }
    }
}
```

### Performance Optimization

- **Lazy Rendering**: Only render visible views
- **Caching**: Cache expensive renderings
- **Level of Detail**: Reduce detail for small displays
- **Frame Rate Control**: Adaptive frame rates based on complexity

## 🔧 Troubleshooting

### Common Issues

1. **Poor Performance**: Reduce update frequency or disable animations
2. **Memory Usage**: Enable view caching limits
3. **Export Failures**: Check file permissions and disk space
4. **WebSocket Disconnections**: Implement automatic reconnection

### Performance Tuning

```rust
// Optimize for performance
let config = VisualizationConfig {
    update_frequency: UpdateFrequency::LowFrequency, // Reduce CPU usage
    animation: AnimationConfig {
        enabled: false, // Disable animations
        ..Default::default()
    },
    // Enable caching with limits
    cache_limit: Some(50), // Limit cached renders
};
```

### Debug Mode

```bash
# Enable debug logging for visualization
RUST_LOG=vmips_rust::visualization=debug cargo run --features visualization
```

## 📚 Examples and Tutorials

### Basic Pipeline Visualization

```rust
use vmips_rust::{TimingSimulator, visualization::PipelineViewer};

let mut simulator = TimingSimulator::new(/* config */);
let mut viewer = PipelineViewer::new();

// Enable visualization
simulator.enable_visualization(true);

// Run simulation with visualization
while simulator.step()? {
    if let Some(svg) = viewer.render(&simulator)? {
        println!("Pipeline SVG: {}", svg);
    }
}
```

### Cache Analysis Workflow

```rust
use vmips_rust::visualization::{CacheViewer, CacheAnalyzer};

let mut cache_viewer = CacheViewer::new();
let mut analyzer = CacheAnalyzer::new();

// Run simulation and collect cache data
for cycle in 0..1000 {
    simulator.step()?;
    analyzer.record_cache_access(&simulator.get_cache_state());
}

// Generate analysis report
let report = analyzer.generate_report()?;
let visualization = cache_viewer.render_analysis(&report)?;
```

## 🔗 Integration with Other Features

### Debugger Integration

Visualizations automatically respond to debugger events:

```rust
use vmips_rust::{InteractiveDebugger, visualization::VisualizationEngine};

let mut debugger = InteractiveDebugger::new();
let mut viz_engine = VisualizationEngine::new();

// Visualizations will update when debugger pauses execution
debugger.set_breakpoint(0x1000)?;
viz_engine.enable_debugger_integration(&debugger);
```

### Multi-Core Visualization

Visualize multi-core processor behavior:

```rust
use vmips_rust::{MultiCoreManager, visualization::MultiCoreViewer};

let mut multi_core = MultiCoreManager::new(4); // 4 cores
let mut viewer = MultiCoreViewer::new();

// Visualize inter-core communication and synchronization
viewer.enable_core_communication_view(true);
viewer.enable_memory_coherence_view(true);
```

## 📊 Best Practices

1. **Choose Appropriate Update Frequencies**: Balance responsiveness with performance
2. **Use Appropriate Export Formats**: SVG for interactive, PNG for static images
3. **Configure Color Schemes**: Choose accessible colors for your audience
4. **Cache Expensive Operations**: Enable caching for complex visualizations
5. **Monitor Performance**: Use built-in performance metrics to optimize

## 🔮 Future Enhancements

- **VR/AR Support**: Virtual reality visualization modes
- **Machine Learning Integration**: AI-powered performance analysis
- **Collaborative Features**: Multi-user visualization sessions
- **Advanced 3D Graphics**: Hardware-accelerated 3D rendering
- **Cloud Integration**: Remote visualization services

## See Also

- [Interactive Debugger Guide](debugger.md)
- [Web Interface Documentation](web-interface.md)
- [Multi-Core Guide](multicore.md)
- [API Reference](api.md)
- [Getting Started](getting-started.md)