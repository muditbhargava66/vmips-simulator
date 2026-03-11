// # Performance Viewer
//
// Performance analytics dashboard with real-time metrics tracking.

use crate::visualization::{PerformanceMetric, RenderMetadata, RenderOutput};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::time::{Instant, SystemTime};

/// Performance metrics collection
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub instructions_per_cycle: f64,
    pub cache_hit_rate: f64,
    pub branch_prediction_accuracy: f64,
    pub pipeline_utilization: f64,
    pub memory_bandwidth: f64,
    pub execution_time_ms: f64,
    pub stall_cycles: u64,
    pub throughput: f64,
}

/// Performance data point
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceDataPoint {
    pub timestamp: SystemTime,
    pub cycle: u64,
    pub value: f64,
}

/// Performance trend data
#[derive(Debug, Clone)]
pub struct PerformanceTrend {
    pub data_points: VecDeque<PerformanceDataPoint>,
    pub max_points: usize,
    pub min_value: f64,
    pub max_value: f64,
    pub average: f64,
}

/// Performance alert
#[derive(Debug, Clone)]
pub struct PerformanceAlert {
    pub metric: PerformanceMetric,
    pub level: AlertLevel,
    pub message: String,
    pub timestamp: SystemTime,
    pub value: f64,
}

/// Alert severity levels
#[derive(Debug, Clone, PartialEq)]
pub enum AlertLevel {
    Info,
    Warning,
    Critical,
}

/// Main performance viewer
pub struct PerformanceViewer {
    current_metrics: PerformanceMetrics,
    performance_trends: HashMap<PerformanceMetric, PerformanceTrend>,
    last_update: Instant,
    total_samples: u64,
    alerts: Vec<PerformanceAlert>,
    alert_thresholds: HashMap<PerformanceMetric, (f64, f64)>, // (warning, critical)
}

impl PerformanceViewer {
    /// Create a new performance viewer
    pub fn new() -> Self {
        Self {
            current_metrics: PerformanceMetrics::default(),
            performance_trends: Self::initialize_trends(),
            last_update: Instant::now(),
            total_samples: 0,
            alerts: Vec::new(),
            alert_thresholds: Self::default_thresholds(),
        }
    }

    /// Update performance metrics
    pub fn update_metrics(&mut self, metrics: PerformanceMetrics) {
        self.current_metrics = metrics;
        self.total_samples += 1;

        let current_time = SystemTime::now();
        let current_cycle = self.total_samples;

        // Update trends for key metrics
        self.update_trend(
            PerformanceMetric::InstructionsPerCycle,
            self.current_metrics.instructions_per_cycle,
            current_time,
            current_cycle,
        );
        self.update_trend(
            PerformanceMetric::CacheHitRate,
            self.current_metrics.cache_hit_rate,
            current_time,
            current_cycle,
        );
        self.update_trend(
            PerformanceMetric::BranchPredictionAccuracy,
            self.current_metrics.branch_prediction_accuracy,
            current_time,
            current_cycle,
        );
        self.update_trend(
            PerformanceMetric::PipelineUtilization,
            self.current_metrics.pipeline_utilization,
            current_time,
            current_cycle,
        );

        self.check_alerts();
        self.last_update = Instant::now();
    }

    /// Render performance dashboard
    pub fn render(&self) -> Result<RenderOutput, String> {
        let start_time = Instant::now();
        let svg_content = self.render_dashboard();
        let content_bytes = svg_content.into_bytes();
        let render_time = start_time.elapsed();

        Ok(RenderOutput {
            content_type: "image/svg+xml".to_string(),
            content: content_bytes,
            metadata: RenderMetadata {
                view_type: "performance_dashboard".to_string(),
                width: 1200,
                height: 800,
                render_time_ms: render_time.as_millis() as u64,
                data_version: self.total_samples,
            },
            timestamp: Instant::now(),
        })
    }

    /// Render complete dashboard
    fn render_dashboard(&self) -> String {
        let mut svg = String::new();
        let width = 1200;
        let height = 800;

        svg.push_str(&format!(
            r#"<svg width="{}" height="{}" xmlns="http://www.w3.org/2000/svg">
<defs>
<style>
.dashboard-title {{ font-family: Arial; font-size: 24px; font-weight: bold; text-anchor: middle; }}
.metric-title {{ font-family: Arial; font-size: 14px; font-weight: bold; text-anchor: middle; }}
.metric-value {{ font-family: Arial; font-size: 18px; font-weight: bold; text-anchor: middle; }}
.metric-box {{ stroke: #333; stroke-width: 1; rx: 5; }}
.trend-line {{ stroke-width: 2; fill: none; }}
.grid-line {{ stroke: #e0e0e0; stroke-width: 0.5; }}
.alert-critical {{ fill: #ffebee; stroke: #f44336; stroke-width: 2; }}
.alert-warning {{ fill: #fff3e0; stroke: #ff9800; stroke-width: 2; }}
</style>
</defs>"#,
            width, height
        ));

        // Dashboard title
        svg.push_str(&format!(
            r#"<text x="{}" y="30" class="dashboard-title">Performance Analytics Dashboard</text>"#,
            width / 2
        ));

        // Current metrics panel
        svg.push_str(&self.render_current_metrics(50, 60, 300, 200));

        // Performance trends graph
        svg.push_str(&self.render_performance_trends(370, 60, 800, 400));

        // Statistics panel
        svg.push_str(&self.render_statistics(50, 280, 300, 200));

        // Alerts panel
        svg.push_str(&self.render_alerts(50, 500, 1120, 150));

        // System info
        svg.push_str(&format!(
            r#"<text x="50" y="700" style="font-family: Arial; font-size: 12px;">
Simulator: VMIPS v0.3.0 | Samples: {} | Uptime: {:.1}s
</text>"#,
            self.total_samples,
            self.last_update.elapsed().as_secs_f32()
        ));

        svg.push_str("</svg>");
        svg
    }

    /// Render current metrics panel
    fn render_current_metrics(&self, x: i32, y: i32, width: i32, height: i32) -> String {
        format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" class="metric-{}"/>
<text x="{}" y="{}" class="metric-{}">Current Metrics</text>
<text x="{}" y="{}" class="metric-{}">IPC: {:.2}</text>
<text x="{}" y="{}" class="metric-{}">Cache: {:.1}%</text>
<text x="{}" y="{}" class="metric-{}">Branch: {:.1}%</text>
<text x="{}" y="{}" class="metric-{}">Pipeline: {:.1}%</text>"#,
            x,
            y,
            width,
            height,
            "#f8f9fa",
            "box",
            x + width / 2,
            y + 20,
            "title",
            x + width / 2,
            y + 50,
            "value",
            self.current_metrics.instructions_per_cycle,
            x + width / 2,
            y + 80,
            "value",
            self.current_metrics.cache_hit_rate * 100.0,
            x + width / 2,
            y + 110,
            "value",
            self.current_metrics.branch_prediction_accuracy * 100.0,
            x + width / 2,
            y + 140,
            "value",
            self.current_metrics.pipeline_utilization * 100.0
        )
    }

    /// Render performance trends
    fn render_performance_trends(&self, x: i32, y: i32, width: i32, height: i32) -> String {
        let mut svg = format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" class="metric-{}"/>
<text x="{}" y="{}" class="metric-{}">Performance Trends</text>"#,
            x,
            y,
            width,
            height,
            "#f8f9fa",
            "box",
            x + width / 2,
            y + 20,
            "title"
        );

        // Draw grid
        for i in 0..=10 {
            let line_x = x + 20 + (width - 40) * i / 10;
            svg.push_str(&format!(
                r#"<line x1="{}" y1="{}" x2="{}" y2="{}" class="grid-line"/>"#,
                line_x,
                y + 40,
                line_x,
                y + height - 20
            ));
        }

        for i in 0..=5 {
            let line_y = y + 40 + (height - 60) * i / 5;
            svg.push_str(&format!(
                r#"<line x1="{}" y1="{}" x2="{}" y2="{}" class="grid-line"/>"#,
                x + 20,
                line_y,
                x + width - 20,
                line_y
            ));
        }

        // Draw IPC trend line if data available
        if let Some(trend) = self
            .performance_trends
            .get(&PerformanceMetric::InstructionsPerCycle)
        {
            if trend.data_points.len() > 1 {
                svg.push_str(&self.render_trend_line(
                    trend,
                    x + 20,
                    y + 40,
                    width - 40,
                    height - 60,
                    "#1976d2",
                ));
            }
        }

        // Legend
        svg.push_str(&format!(
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-width="3"/>
<text x="{}" y="{}" style="font-family: Arial; font-size: 10px;">IPC</text>"#,
            x + width - 150,
            y + 50,
            x + width - 135,
            y + 50,
            "#1976d2",
            x + width - 130,
            y + 54
        ));

        svg
    }

    /// Render trend line
    fn render_trend_line(
        &self,
        trend: &PerformanceTrend,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        color: &str,
    ) -> String {
        if trend.data_points.len() < 2 {
            return String::new();
        }

        let mut points = String::new();
        let value_range = trend.max_value - trend.min_value;
        if value_range == 0.0 {
            return String::new();
        }

        for (i, point) in trend.data_points.iter().enumerate() {
            let point_x = x + (width * i as i32) / (trend.data_points.len() as i32 - 1);
            let normalized_value = (point.value - trend.min_value) / value_range;
            let point_y = y + height - (height as f64 * normalized_value) as i32;

            if i == 0 {
                points.push_str(&format!("M {} {}", point_x, point_y));
            } else {
                points.push_str(&format!(" L {} {}", point_x, point_y));
            }
        }

        format!(
            r#"<path d="{}" stroke="{}" class="trend-line"/>"#,
            points, color
        )
    }

    /// Render statistics panel
    fn render_statistics(&self, x: i32, y: i32, width: i32, height: i32) -> String {
        format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" class="metric-{}"/>
<text x="{}" y="{}" class="metric-{}">Statistics</text>
<text x="{}" y="{}" style="font-family: Arial; font-size: 12px;">Total Samples: {}</text>
<text x="{}" y="{}" style="font-family: Arial; font-size: 12px;">Avg IPC: {:.2}</text>
<text x="{}" y="{}" style="font-family: Arial; font-size: 12px;">Peak Cache Hit: {:.1}%</text>
<text x="{}" y="{}" style="font-family: Arial; font-size: 12px;">Execution Time: {:.1}ms</text>"#,
            x,
            y,
            width,
            height,
            "#f8f9fa",
            "box",
            x + width / 2,
            y + 20,
            "title",
            x + 20,
            y + 50,
            self.total_samples,
            x + 20,
            y + 70,
            self.get_average_metric(PerformanceMetric::InstructionsPerCycle),
            x + 20,
            y + 90,
            self.get_max_metric(PerformanceMetric::CacheHitRate) * 100.0,
            x + 20,
            y + 110,
            self.current_metrics.execution_time_ms
        )
    }

    /// Render alerts panel
    fn render_alerts(&self, x: i32, y: i32, width: i32, height: i32) -> String {
        let mut svg = format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" class="metric-{}"/>
<text x="{}" y="{}" class="metric-{}">Performance Alerts</text>"#,
            x,
            y,
            width,
            height,
            "#f8f9fa",
            "box",
            x + width / 2,
            y + 20,
            "title"
        );

        if self.alerts.is_empty() {
            svg.push_str(&format!(
                r#"<text x="{}" y="{}" style="font-family: Arial; font-size: 14px; fill: {}; text-anchor: middle;">No active alerts</text>"#,
                x + width / 2, y + height / 2, "#4caf50"
            ));
        } else {
            for (i, alert) in self.alerts.iter().take(4).enumerate() {
                let alert_y = y + 40 + i as i32 * 25;
                let color = match alert.level {
                    AlertLevel::Critical => "#f44336",
                    AlertLevel::Warning => "#ff9800",
                    AlertLevel::Info => "#2196f3",
                };

                svg.push_str(&format!(
                    r#"<circle cx="{}" cy="{}" r="5" fill="{}"/>
<text x="{}" y="{}" style="font-family: Arial; font-size: 12px;">{}</text>"#,
                    x + 20,
                    alert_y,
                    color,
                    x + 35,
                    alert_y + 4,
                    alert.message
                ));
            }
        }

        svg
    }

    /// Update trend data for a metric
    fn update_trend(
        &mut self,
        metric: PerformanceMetric,
        value: f64,
        timestamp: SystemTime,
        cycle: u64,
    ) {
        if let Some(trend) = self.performance_trends.get_mut(&metric) {
            let data_point = PerformanceDataPoint {
                timestamp,
                cycle,
                value,
            };
            trend.data_points.push_back(data_point);

            if trend.data_points.len() > trend.max_points {
                trend.data_points.pop_front();
            }

            // Update statistics
            trend.min_value = trend
                .data_points
                .iter()
                .map(|p| p.value)
                .fold(f64::INFINITY, f64::min);
            trend.max_value = trend
                .data_points
                .iter()
                .map(|p| p.value)
                .fold(f64::NEG_INFINITY, f64::max);
            trend.average = trend.data_points.iter().map(|p| p.value).sum::<f64>()
                / trend.data_points.len() as f64;
        }
    }

    /// Check for performance alerts
    fn check_alerts(&mut self) {
        self.alerts.clear();

        // Check IPC
        if let Some((warning, critical)) = self
            .alert_thresholds
            .get(&PerformanceMetric::InstructionsPerCycle)
        {
            let ipc = self.current_metrics.instructions_per_cycle;
            if ipc < *critical {
                self.alerts.push(PerformanceAlert {
                    metric: PerformanceMetric::InstructionsPerCycle,
                    level: AlertLevel::Critical,
                    message: format!("Critical: IPC too low ({:.2})", ipc),
                    timestamp: SystemTime::now(),
                    value: ipc,
                });
            } else if ipc < *warning {
                self.alerts.push(PerformanceAlert {
                    metric: PerformanceMetric::InstructionsPerCycle,
                    level: AlertLevel::Warning,
                    message: format!("Warning: Low IPC ({:.2})", ipc),
                    timestamp: SystemTime::now(),
                    value: ipc,
                });
            }
        }

        // Check cache hit rate
        if let Some((_warning, critical)) =
            self.alert_thresholds.get(&PerformanceMetric::CacheHitRate)
        {
            let hit_rate = self.current_metrics.cache_hit_rate;
            if hit_rate < *critical {
                self.alerts.push(PerformanceAlert {
                    metric: PerformanceMetric::CacheHitRate,
                    level: AlertLevel::Critical,
                    message: format!(
                        "Critical: Cache hit rate too low ({:.1}%)",
                        hit_rate * 100.0
                    ),
                    timestamp: SystemTime::now(),
                    value: hit_rate,
                });
            }
        }
    }

    /// Get average value for a metric
    fn get_average_metric(&self, metric: PerformanceMetric) -> f64 {
        self.performance_trends
            .get(&metric)
            .map(|t| t.average)
            .unwrap_or(0.0)
    }

    /// Get maximum value for a metric
    fn get_max_metric(&self, metric: PerformanceMetric) -> f64 {
        self.performance_trends
            .get(&metric)
            .map(|t| t.max_value)
            .unwrap_or(0.0)
    }

    /// Initialize performance trends
    fn initialize_trends() -> HashMap<PerformanceMetric, PerformanceTrend> {
        let mut trends = HashMap::new();
        let metrics = [
            PerformanceMetric::InstructionsPerCycle,
            PerformanceMetric::CacheHitRate,
            PerformanceMetric::BranchPredictionAccuracy,
            PerformanceMetric::PipelineUtilization,
        ];

        for metric in &metrics {
            trends.insert(
                *metric,
                PerformanceTrend {
                    data_points: VecDeque::new(),
                    max_points: 50,
                    min_value: 0.0,
                    max_value: 0.0,
                    average: 0.0,
                },
            );
        }

        trends
    }

    /// Default alert thresholds
    fn default_thresholds() -> HashMap<PerformanceMetric, (f64, f64)> {
        let mut thresholds = HashMap::new();
        thresholds.insert(PerformanceMetric::InstructionsPerCycle, (0.8, 0.5)); // warning, critical
        thresholds.insert(PerformanceMetric::CacheHitRate, (0.7, 0.5));
        thresholds.insert(PerformanceMetric::BranchPredictionAccuracy, (0.8, 0.6));
        thresholds.insert(PerformanceMetric::PipelineUtilization, (0.7, 0.5));
        thresholds
    }

    #[allow(dead_code)] // Utility method for chart generation
    fn generate_chart_svg(&self, _metrics: &[(PerformanceMetric, Vec<f64>)]) -> String {
        let mut svg = String::new();
        svg.push_str("<svg width=\"600\" height=\"400\" xmlns=\"http://www.w3.org/2000/svg\">");
        svg.push_str("<text x=\"300\" y=\"30\" text-anchor=\"middle\">Performance Charts</text>");

        // Simple chart visualization
        svg.push_str("<rect x=\"50\" y=\"50\" width=\"500\" height=\"300\" fill=\"white\" stroke=\"black\"/>");
        svg.push_str("<line x1=\"70\" y1=\"330\" x2=\"530\" y2=\"330\" stroke=\"black\"/>");
        svg.push_str("<line x1=\"70\" y1=\"70\" x2=\"70\" y2=\"330\" stroke=\"black\"/>");

        // Add some sample data points
        svg.push_str("<circle cx=\"100\" cy=\"200\" r=\"3\" fill=\"blue\"/>");
        svg.push_str("<circle cx=\"150\" cy=\"180\" r=\"3\" fill=\"blue\"/>");
        svg.push_str("<circle cx=\"200\" cy=\"220\" r=\"3\" fill=\"blue\"/>");
        svg.push_str("<circle cx=\"250\" cy=\"160\" r=\"3\" fill=\"blue\"/>");
        svg.push_str("<circle cx=\"300\" cy=\"140\" r=\"3\" fill=\"blue\"/>");

        svg.push_str("</svg>");
        svg
    }

    pub fn get_current_metrics(&self) -> &PerformanceMetrics {
        &self.current_metrics
    }

    pub fn get_alerts(&self) -> &[PerformanceAlert] {
        &self.alerts
    }
}

impl Default for PerformanceViewer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_performance_viewer_creation() {
        let viewer = PerformanceViewer::new();
        assert_eq!(viewer.total_samples, 0);
        assert!(!viewer.performance_trends.is_empty());
    }

    #[test]
    fn test_metrics_update() {
        let mut viewer = PerformanceViewer::new();
        let metrics = PerformanceMetrics {
            instructions_per_cycle: 1.5,
            cache_hit_rate: 0.85,
            branch_prediction_accuracy: 0.92,
            pipeline_utilization: 0.78,
            memory_bandwidth: 1000.0,
            execution_time_ms: 10.5,
            stall_cycles: 100,
            throughput: 950.0,
        };

        viewer.update_metrics(metrics);
        assert_eq!(viewer.total_samples, 1);
        assert_eq!(viewer.current_metrics.instructions_per_cycle, 1.5);
    }

    #[test]
    fn test_alert_generation() {
        let mut viewer = PerformanceViewer::new();
        let low_performance_metrics = PerformanceMetrics {
            instructions_per_cycle: 0.3, // Below critical threshold
            cache_hit_rate: 0.4,         // Below critical threshold
            ..Default::default()
        };

        viewer.update_metrics(low_performance_metrics);
        assert!(!viewer.alerts.is_empty());

        // Check that we have critical alerts
        let critical_alerts: Vec<_> = viewer
            .alerts
            .iter()
            .filter(|a| a.level == AlertLevel::Critical)
            .collect();
        assert!(!critical_alerts.is_empty());
    }

    #[test]
    fn test_render_dashboard() {
        let viewer = PerformanceViewer::new();
        let result = viewer.render();
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output.content_type, "image/svg+xml");
        assert!(output.content.len() > 0);
    }

    #[test]
    fn test_trend_tracking() {
        let mut viewer = PerformanceViewer::new();

        // Add several data points
        for i in 1..=10 {
            let metrics = PerformanceMetrics {
                instructions_per_cycle: 1.0 + (i as f64) * 0.1,
                ..Default::default()
            };
            viewer.update_metrics(metrics);
        }

        let ipc_trend = viewer
            .performance_trends
            .get(&PerformanceMetric::InstructionsPerCycle)
            .unwrap();
        assert_eq!(ipc_trend.data_points.len(), 10);
        assert!(ipc_trend.average > 1.0);
    }
}
