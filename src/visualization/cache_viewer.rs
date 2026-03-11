// # Cache Viewer
//
// Advanced cache visualization with 3D representation capabilities.

use crate::visualization::{CacheViewMode, CacheVisualizationType, RenderMetadata, RenderOutput};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

/// Cache line state for visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheLine {
    pub set: usize,
    pub way: usize,
    pub tag: u32,
    pub valid: bool,
    pub dirty: bool,
    pub lru_position: usize,
    pub address: u32,
    pub access_count: u32,
    pub last_access_time: u64,
}

/// Cache configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    pub cache_type: CacheVisualizationType,
    pub size_bytes: usize,
    pub line_size: usize,
    pub associativity: usize,
    pub num_sets: usize,
    pub replacement_policy: ReplacementPolicy,
}

/// Cache replacement policies
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ReplacementPolicy {
    LRU,
    FIFO,
    Random,
    LFU,
}

/// Cache statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CacheStatistics {
    pub hits: u64,
    pub misses: u64,
    pub accesses: u64,
    pub hit_rate: f64,
    pub miss_rate: f64,
    pub evictions: u64,
    pub writebacks: u64,
}

/// Cache access information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheAccess {
    pub address: u32,
    pub access_type: AccessType,
    pub hit: bool,
    pub set: usize,
    pub way: Option<usize>,
    pub timestamp: u64,
}

/// Types of cache accesses
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AccessType {
    Read,
    Write,
    Instruction,
}

/// Main cache viewer
pub struct CacheViewer {
    cache_config: CacheConfig,
    cache_lines: Vec<Vec<CacheLine>>,
    statistics: CacheStatistics,
    access_history: Vec<CacheAccess>,
    max_history: usize,
    view_mode: CacheViewMode,
    heat_map_data: HashMap<usize, f64>,
    miss_heat_map_data: HashMap<usize, f64>,
}

impl CacheViewer {
    /// Create a new cache viewer
    pub fn new(config: CacheConfig) -> Self {
        let cache_lines = Self::initialize_cache_lines(&config);

        Self {
            cache_config: config,
            cache_lines,
            statistics: CacheStatistics::default(),
            access_history: Vec::new(),
            max_history: 1000,
            view_mode: CacheViewMode::Grid,
            heat_map_data: HashMap::new(),
            miss_heat_map_data: HashMap::new(),
        }
    }

    /// Update cache state
    pub fn update_cache_state(&mut self, lines: Vec<Vec<CacheLine>>, stats: CacheStatistics) {
        self.cache_lines = lines;
        self.statistics = stats;
        self.update_heat_map();
    }

    /// Record cache access
    pub fn record_access(&mut self, access: CacheAccess) {
        self.access_history.push(access);

        if self.access_history.len() > self.max_history {
            self.access_history.remove(0);
        }

        self.update_statistics();
    }

    /// Set view mode
    pub fn set_view_mode(&mut self, mode: CacheViewMode) {
        self.view_mode = mode;
    }

    /// Render cache visualization
    pub fn render(&self) -> Result<RenderOutput, String> {
        let start_time = Instant::now();

        let svg_content = match self.view_mode {
            CacheViewMode::Grid => self.render_grid_view(),
            CacheViewMode::ThreeDimensional => self.render_3d_view(),
            CacheViewMode::Statistics => self.render_statistics_view(),
            CacheViewMode::HeatMap => self.render_heat_map_view(),
        };

        let content_bytes = svg_content.into_bytes();
        let render_time = start_time.elapsed();

        Ok(RenderOutput {
            content_type: "image/svg+xml".to_string(),
            content: content_bytes,
            metadata: RenderMetadata {
                view_type: format!("cache_{:?}", self.view_mode),
                width: self.get_view_width(),
                height: self.get_view_height(),
                render_time_ms: render_time.as_millis() as u64,
                data_version: self.calculate_data_version(),
            },
            timestamp: Instant::now(),
        })
    }

    /// Render grid view of cache
    fn render_grid_view(&self) -> String {
        let mut svg = String::new();
        let width = 800;
        let height = 600;

        svg.push_str(&format!(
            r#"<svg width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">
<defs>
<style>
.cache-title {{ font-family: Arial; font-size: 16px; font-weight: bold; text-anchor: middle; }}
.cache-line {{ stroke: #333; stroke-width: 1; }}
.cache-valid {{ fill: #4caf50; }}
.cache-invalid {{ fill: #f44336; }}
.cache-dirty {{ fill: #ff9800; }}
.cache-text {{ font-family: Arial; font-size: 8px; text-anchor: middle; }}
.stats-text {{ font-family: Arial; font-size: 12px; }}
</style>
</defs>"#,
            width, height
        ));

        // Title
        svg.push_str(&format!(
            r#"<text x="{}" y="25" class="cache-title">{:?} Cache - Grid View</text>"#,
            width / 2,
            self.cache_config.cache_type
        ));

        // Cache configuration info
        svg.push_str(&format!(
            r#"<text x="50" y="50" class="stats-text">Size: {}KB | Sets: {} | Ways: {} | Line Size: {}B</text>"#,
            self.cache_config.size_bytes / 1024,
            self.cache_config.num_sets,
            self.cache_config.associativity,
            self.cache_config.line_size
        ));

        // Draw cache grid
        let grid_start_x = 50;
        let grid_start_y = 80;
        let cell_width = 20;
        let cell_height = 15;
        let max_cols = 30;

        for (set_idx, set) in self.cache_lines.iter().enumerate() {
            for (way_idx, line) in set.iter().enumerate() {
                let row = set_idx / max_cols;
                let col = set_idx % max_cols;
                let x = grid_start_x
                    + col * (cell_width + 1)
                    + way_idx * (cell_width / self.cache_config.associativity);
                let y = grid_start_y + row * (cell_height + 1);

                let fill_class = if !line.valid {
                    "cache-invalid"
                } else if line.dirty {
                    "cache-dirty"
                } else {
                    "cache-valid"
                };

                svg.push_str(&format!(
                    r#"<rect x="{}" y="{}" width="{}" height="{}" class="cache-line {}" title="Set:{} Way:{} Tag:0x{:x}"/>"#,
                    x, y, cell_width / self.cache_config.associativity, cell_height, fill_class, set_idx, way_idx, line.tag
                ));
            }
        }

        // Legend
        let legend_y = height - 100;
        svg.push_str(&format!(
            r#"<rect x="50" y="{}" width="15" height="15" class="cache-valid"/>
<text x="70" y="{}" class="stats-text">Valid</text>
<rect x="120" y="{}" width="15" height="15" class="cache-dirty"/>
<text x="140" y="{}" class="stats-text">Dirty</text>
<rect x="190" y="{}" width="15" height="15" class="cache-invalid"/>
<text x="210" y="{}" class="stats-text">Invalid</text>"#,
            legend_y,
            legend_y + 12,
            legend_y,
            legend_y + 12,
            legend_y,
            legend_y + 12
        ));

        // Statistics
        svg.push_str(&format!(
            r#"<text x="50" y="{}" class="stats-text">Hits: {} | Misses: {} | Hit Rate: {:.2}%</text>"#,
            height - 50, self.statistics.hits, self.statistics.misses, self.statistics.hit_rate * 100.0
        ));

        svg.push_str("</svg>");
        svg
    }

    /// Render 3D representation of cache
    fn render_3d_view(&self) -> String {
        let mut svg = String::new();
        let width = 900;
        let height = 700;

        svg.push_str(&format!(
            r#"<svg width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">
<defs>
<style>
.cache-title {{ font-family: Arial; font-size: 16px; font-weight: bold; text-anchor: middle; }}
.cache-block {{ stroke: #333; stroke-width: 1; }}
.cache-valid {{ fill: #4caf50; opacity: 0.8; }}
.cache-invalid {{ fill: #f44336; opacity: 0.8; }}
.cache-dirty {{ fill: #ff9800; opacity: 0.8; }}
.axis-line {{ stroke: #666; stroke-width: 2; }}
.axis-text {{ font-family: Arial; font-size: 10px; }}
</style>
</defs>"#,
            width, height
        ));

        // Title
        svg.push_str(&format!(
            r#"<text x="{}" y="25" class="cache-title">{:?} Cache - 3D View</text>"#,
            width / 2,
            self.cache_config.cache_type
        ));

        // 3D isometric projection parameters
        let center_x = width / 2;
        let center_y = height / 2;
        let block_size = 8;
        let depth_offset = 4;

        // Draw 3D cache blocks
        for (set_idx, set) in self.cache_lines.iter().enumerate().take(64) {
            // Limit for visualization
            for (way_idx, line) in set.iter().enumerate() {
                // Calculate 3D position
                let x_3d = (set_idx % 8) as i32 * block_size * 2;
                let y_3d = (set_idx / 8) as i32 * block_size * 2;
                let z_3d = way_idx as i32 * block_size;

                // Convert to 2D isometric projection
                let x_2d = center_x as i32 + x_3d - y_3d;
                let y_2d = center_y as i32 + (x_3d + y_3d) / 2 - z_3d;

                let fill_class = if !line.valid {
                    "cache-invalid"
                } else if line.dirty {
                    "cache-dirty"
                } else {
                    "cache-valid"
                };

                // Draw cube faces
                svg.push_str(&format!(
                    r#"<polygon points="{},{} {},{} {},{} {},{}" class="cache-block {}" title="Set:{} Way:{} Tag:0x{:x}"/>"#,
                    x_2d, y_2d,
                    x_2d + block_size, y_2d,
                    x_2d + block_size, y_2d + block_size,
                    x_2d, y_2d + block_size,
                    fill_class, set_idx, way_idx, line.tag
                ));

                // Top face
                svg.push_str(&format!(
                    r#"<polygon points="{},{} {},{} {},{} {},{}" class="cache-block {}" opacity="0.9"/>"#,
                    x_2d, y_2d,
                    x_2d + depth_offset, y_2d - depth_offset,
                    x_2d + block_size + depth_offset, y_2d - depth_offset,
                    x_2d + block_size, y_2d,
                    fill_class
                ));

                // Right face
                svg.push_str(&format!(
                    r#"<polygon points="{},{} {},{} {},{} {},{}" class="cache-block {}" opacity="0.7"/>"#,
                    x_2d + block_size, y_2d,
                    x_2d + block_size + depth_offset, y_2d - depth_offset,
                    x_2d + block_size + depth_offset, y_2d + block_size - depth_offset,
                    x_2d + block_size, y_2d + block_size,
                    fill_class
                ));
            }
        }

        // Axes labels
        svg.push_str(&format!(
            r#"<text x="100" y="100" class="axis-text">Sets</text>
<text x="100" y="150" class="axis-text">Ways</text>
<text x="100" y="200" class="axis-text">Cache Lines</text>"#
        ));

        svg.push_str("</svg>");
        svg
    }

    /// Render statistics view
    fn render_statistics_view(&self) -> String {
        let mut svg = String::new();
        let width = 600;
        let height = 500;

        svg.push_str(&format!(
            r#"<svg width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">
<style>
.stats-title {{ font-family: Arial; font-size: 18px; font-weight: bold; text-anchor: middle; }}
.stats-text {{ font-family: Arial; font-size: 14px; }}
.stats-value {{ font-family: Arial; font-size: 16px; font-weight: bold; }}
.metric-box {{ fill: #f5f5f5; stroke: #333; stroke-width: 1; }}
</style>"#,
            width, height
        ));

        // Title
        svg.push_str(&format!(
            r#"<text x="{}" y="30" class="stats-title">{:?} Cache Statistics</text>"#,
            width / 2,
            self.cache_config.cache_type
        ));

        // Metrics boxes
        let metrics = [
            (
                "Hit Rate",
                format!("{:.2}%", self.statistics.hit_rate * 100.0),
            ),
            ("Hits", format!("{}", self.statistics.hits)),
            ("Misses", format!("{}", self.statistics.misses)),
            ("Accesses", format!("{}", self.statistics.accesses)),
            ("Evictions", format!("{}", self.statistics.evictions)),
            ("Writebacks", format!("{}", self.statistics.writebacks)),
        ];

        for (i, (metric, value)) in metrics.iter().enumerate() {
            let x = 50 + (i % 2) * 250;
            let y = 80 + (i / 2) * 100;

            svg.push_str(&format!(
                r#"<rect x="{}" y="{}" width="200" height="80" class="metric-box"/>
<text x="{}" y="{}" class="stats-text">{}</text>
<text x="{}" y="{}" class="stats-value">{}</text>"#,
                x,
                y,
                x + 100,
                y + 25,
                metric,
                x + 100,
                y + 55,
                value
            ));
        }

        svg.push_str("</svg>");
        svg
    }

    /// Render heat map view
    fn render_heat_map_view(&self) -> String {
        let mut svg = String::new();
        let width = 800;
        let height = 800; // Increased height for two heatmaps

        svg.push_str(&format!(
            r#"<svg width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">
<style>
.heat-title {{ font-family: Arial; font-size: 16px; font-weight: bold; text-anchor: middle; }}
.heat-subtitle {{ font-family: Arial; font-size: 14px; font-weight: bold; text-anchor: middle; }}
.heat-cell {{ stroke: #333; stroke-width: 0.5; }}
</style>"#,
            width, height
        ));

        // Title
        svg.push_str(&format!(
            r#"<text x="{}" y="25" class="heat-title">{:?} Cache Heat Maps</text>"#,
            width / 2,
            self.cache_config.cache_type
        ));

        // --- Access Heat Map ---
        svg.push_str(&format!(
            r#"<text x="{}" y="50" class="heat-subtitle">Access Density</text>"#,
            width / 2
        ));

        let grid_start_x = 50;
        let grid_start_y = 70;
        let cell_size = 15;
        let max_cols = 40;

        for (set_idx, heat_value) in &self.heat_map_data {
            let row = set_idx / max_cols;
            let col = set_idx % max_cols;
            let x = grid_start_x + col * cell_size;
            let y = grid_start_y + row * cell_size;

            // Calculate heat color (blue to red gradient)
            let intensity = (heat_value * 255.0) as u8;
            let color = format!("rgb({}, 0, {})", intensity, 255 - intensity);

            svg.push_str(&format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" class="heat-cell" title="Set {} Access Heat: {:.2}"/>"#,
                x, y, cell_size, cell_size, color, set_idx, heat_value
            ));
        }

        // --- Miss Heat Map ---
        let miss_start_y =
            grid_start_y + (self.cache_config.num_sets / max_cols + 2) * cell_size + 30;

        svg.push_str(&format!(
            r#"<text x="{}" y="{}" class="heat-subtitle">Miss Density</text>"#,
            width / 2,
            miss_start_y - 20
        ));

        for (set_idx, heat_value) in &self.miss_heat_map_data {
            let row = set_idx / max_cols;
            let col = set_idx % max_cols;
            let x = grid_start_x + col * cell_size;
            let y = miss_start_y + row * cell_size;

            // Calculate heat color (white to red gradient for misses)
            let intensity = (heat_value * 255.0) as u8;
            // White (255,255,255) to Red (255,0,0)
            let color = format!("rgb(255, {}, {})", 255 - intensity, 255 - intensity);

            svg.push_str(&format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" class="heat-cell" title="Set {} Miss Heat: {:.2}"/>"#,
                x, y, cell_size, cell_size, color, set_idx, heat_value
            ));
        }

        svg.push_str("</svg>");
        svg
    }

    /// Initialize cache lines
    fn initialize_cache_lines(config: &CacheConfig) -> Vec<Vec<CacheLine>> {
        let mut cache_lines = Vec::new();

        for set in 0..config.num_sets {
            let mut set_lines = Vec::new();
            for way in 0..config.associativity {
                set_lines.push(CacheLine {
                    set,
                    way,
                    tag: 0,
                    valid: false,
                    dirty: false,
                    lru_position: way,
                    address: 0,
                    access_count: 0,
                    last_access_time: 0,
                });
            }
            cache_lines.push(set_lines);
        }

        cache_lines
    }

    /// Update heat map data
    fn update_heat_map(&mut self) {
        // Update Access Heatmap
        for (set_idx, set) in self.cache_lines.iter().enumerate() {
            let total_accesses: u32 = set.iter().map(|line| line.access_count).sum();
            let heat_value = if total_accesses > 0 {
                (total_accesses as f64).log10() / 6.0 // Normalize to 0-1 range
            } else {
                0.0
            };
            self.heat_map_data.insert(set_idx, heat_value.min(1.0));
        }

        // Update Miss Heatmap
        let mut miss_counts: HashMap<usize, u32> = HashMap::new();
        let mut max_misses = 0;

        for access in &self.access_history {
            if !access.hit {
                let count = miss_counts.entry(access.set).or_insert(0);
                *count += 1;
                if *count > max_misses {
                    max_misses = *count;
                }
            }
        }

        for set_idx in 0..self.cache_config.num_sets {
            let misses = *miss_counts.get(&set_idx).unwrap_or(&0);
            let heat_value = if max_misses > 0 {
                misses as f64 / max_misses as f64
            } else {
                0.0
            };
            self.miss_heat_map_data.insert(set_idx, heat_value);
        }
    }

    /// Update statistics
    fn update_statistics(&mut self) {
        self.statistics.accesses = self.access_history.len() as u64;
        self.statistics.hits = self.access_history.iter().filter(|a| a.hit).count() as u64;
        self.statistics.misses = self.statistics.accesses - self.statistics.hits;

        if self.statistics.accesses > 0 {
            self.statistics.hit_rate =
                self.statistics.hits as f64 / self.statistics.accesses as f64;
            self.statistics.miss_rate = 1.0 - self.statistics.hit_rate;
        }
    }

    fn get_view_width(&self) -> u32 {
        match self.view_mode {
            CacheViewMode::Grid => 800,
            CacheViewMode::ThreeDimensional => 900,
            CacheViewMode::Statistics => 600,
            CacheViewMode::HeatMap => 800,
        }
    }

    fn get_view_height(&self) -> u32 {
        match self.view_mode {
            CacheViewMode::Grid => 600,
            CacheViewMode::ThreeDimensional => 700,
            CacheViewMode::Statistics => 500,
            CacheViewMode::HeatMap => 600,
        }
    }

    fn calculate_data_version(&self) -> u64 {
        self.statistics.accesses + self.statistics.hits
    }

    pub fn get_statistics(&self) -> &CacheStatistics {
        &self.statistics
    }

    pub fn get_config(&self) -> &CacheConfig {
        &self.cache_config
    }
}

impl Default for CacheViewer {
    fn default() -> Self {
        let config = CacheConfig {
            cache_type: CacheVisualizationType::L1Data,
            size_bytes: 32768, // 32KB
            line_size: 64,
            associativity: 2,
            num_sets: 256,
            replacement_policy: ReplacementPolicy::LRU,
        };
        Self::new(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_viewer_creation() {
        let config = CacheConfig {
            cache_type: CacheVisualizationType::L1Data,
            size_bytes: 16384,
            line_size: 32,
            associativity: 2,
            num_sets: 256,
            replacement_policy: ReplacementPolicy::LRU,
        };

        let viewer = CacheViewer::new(config);
        assert_eq!(viewer.cache_lines.len(), 256);
        assert_eq!(viewer.cache_lines[0].len(), 2);
    }

    #[test]
    fn test_cache_access_recording() {
        let mut viewer = CacheViewer::default();

        let access = CacheAccess {
            address: 0x1000,
            access_type: AccessType::Read,
            hit: true,
            set: 0,
            way: Some(0),
            timestamp: 1000,
        };

        viewer.record_access(access);
        assert_eq!(viewer.access_history.len(), 1);
        assert_eq!(viewer.statistics.accesses, 1);
        assert_eq!(viewer.statistics.hits, 1);
    }

    #[test]
    fn test_render_modes() {
        let viewer = CacheViewer::default();

        // Test grid view
        let result = viewer.render();
        assert!(result.is_ok());

        // Test other modes
        let mut viewer_3d = CacheViewer::default();
        viewer_3d.set_view_mode(CacheViewMode::ThreeDimensional);
        let result_3d = viewer_3d.render();
        assert!(result_3d.is_ok());
    }

    #[test]
    fn test_statistics_calculation() {
        let mut viewer = CacheViewer::default();

        // Record some accesses
        for i in 0..10 {
            let access = CacheAccess {
                address: 0x1000 + i * 64,
                access_type: AccessType::Read,
                hit: i % 3 != 0, // ~66% hit rate
                set: i as usize % 64,
                way: Some(0),
                timestamp: 1000 + i as u64,
            };
            viewer.record_access(access);
        }

        assert_eq!(viewer.statistics.accesses, 10);
        assert!(viewer.statistics.hit_rate >= 0.6);
        assert!(viewer.statistics.hit_rate < 0.7);
    }
}
