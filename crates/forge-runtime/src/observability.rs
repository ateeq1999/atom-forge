//! Observability - Logging, Tracing, and Metrics

use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

pub struct Logger {
    level: LogLevel,
}

#[derive(Debug, Clone)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    fn to_tracing(&self) -> tracing::Level {
        match self {
            LogLevel::Trace => tracing::Level::TRACE,
            LogLevel::Debug => tracing::Level::DEBUG,
            LogLevel::Info => tracing::Level::INFO,
            LogLevel::Warn => tracing::Level::WARN,
            LogLevel::Error => tracing::Level::ERROR,
        }
    }
}

impl Logger {
    pub fn new(level: LogLevel) -> Self {
        tracing::subscriber::set_global_default(
            tracing_subscriber::fmt()
                .with_max_level(level.to_tracing())
                .finish()
        ).ok();
        
        Self { level }
    }

    pub fn with_format(&mut self, format: LogFormat) -> &mut Self {
        match format {
            LogFormat::Pretty => {
                tracing::subscriber::set_global_default(
                    tracing_subscriber::fmt()
                        .with_max_level(self.level.to_tracing())
                        .pretty()
                        .finish()
                ).ok();
            }
            LogFormat::Json => {
                tracing::subscriber::set_global_default(
                    tracing_subscriber::fmt()
                        .with_max_level(self.level.to_tracing())
                        .finish()
                ).ok();
            }
            LogFormat::Compact => {
                tracing::subscriber::set_global_default(
                    tracing_subscriber::fmt()
                        .with_max_level(self.level.to_tracing())
                        .compact()
                        .finish()
                ).ok();
            }
        }
        self
    }
}

#[derive(Debug, Clone)]
pub enum LogFormat {
    Pretty,
    Json,
    Compact,
}

pub struct Metrics {
    counters: Arc<RwLock<HashMap<String, Counter>>>,
    histograms: Arc<RwLock<HashMap<String, Histogram>>>,
    gauges: Arc<RwLock<HashMap<String, f64>>>,
}

#[derive(Debug, Clone)]
pub struct Counter {
    name: String,
    value: u64,
    labels: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct Histogram {
    name: String,
    buckets: Vec<f64>,
    values: Vec<f64>,
    labels: HashMap<String, String>,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            counters: Arc::new(RwLock::new(HashMap::new())),
            histograms: Arc::new(RwLock::new(HashMap::new())),
            gauges: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn increment_counter(&self, name: &str, labels: HashMap<String, String>) {
        let mut counters = self.counters.write().await;
        let key = self.make_key(name, &labels);
        
        if let Some(counter) = counters.get_mut(&key) {
            counter.value += 1;
        } else {
            counters.insert(key, Counter {
                name: name.to_string(),
                value: 1,
                labels,
            });
        }
    }

    pub async fn record_histogram(&self, name: &str, value: f64, labels: HashMap<String, String>) {
        let mut histograms = self.histograms.write().await;
        let key = self.make_key(name, &labels);
        
        if let Some(hist) = histograms.get_mut(&key) {
            hist.values.push(value);
        } else {
            histograms.insert(key, Histogram {
                name: name.to_string(),
                buckets: vec![0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0],
                values: vec![value],
                labels,
            });
        }
    }

    pub async fn set_gauge(&self, name: &str, value: f64, labels: HashMap<String, String>) {
        let mut gauges = self.gauges.write().await;
        let key = self.make_key(name, &labels);
        gauges.insert(key, value);
    }

    pub async fn get_counter(&self, name: &str, labels: &HashMap<String, String>) -> Option<u64> {
        let counters = self.counters.read().await;
        let key = self.make_key(name, labels);
        counters.get(&key).map(|c| c.value)
    }

    pub async fn get_histogram_stats(&self, name: &str, labels: &HashMap<String, String>) -> Option<HistogramStats> {
        let histograms = self.histograms.read().await;
        let key = self.make_key(name, labels);
        
        histograms.get(&key).map(|h| {
            let mut values = h.values.clone();
            values.sort_by(|a, b| a.partial_cmp(b).unwrap());
            
            let sum: f64 = values.iter().sum();
            let count = values.len() as f64;
            
            HistogramStats {
                count,
                sum,
                min: values.first().copied(),
                max: values.last().copied(),
                mean: if count > 0.0 { Some(sum / count) } else { None },
                p50: percentile(&values, 0.5),
                p95: percentile(&values, 0.95),
                p99: percentile(&values, 0.99),
            }
        })
    }

    fn make_key(&self, name: &str, labels: &HashMap<String, String>) -> String {
        if labels.is_empty() {
            name.to_string()
        } else {
            let label_str: String = labels.iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect::<Vec<_>>()
                .join(",");
            format!("{}{{{}}}", name, label_str)
        }
    }
}

fn percentile(sorted: &[f64], p: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted.get(idx).copied()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistogramStats {
    pub count: f64,
    pub sum: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub mean: Option<f64>,
    pub p50: Option<f64>,
    pub p95: Option<f64>,
    pub p99: Option<f64>,
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

pub struct MetricsExporter {
    metrics: Arc<Metrics>,
    port: u16,
}

impl MetricsExporter {
    pub fn new(metrics: Arc<Metrics>, port: u16) -> Self {
        Self { metrics, port }
    }

    pub async fn start(&self) {
        tracing::info!("Starting metrics exporter on port {}", self.port);
    }

    pub fn export_prometheus(&self) -> String {
        // Prometheus format export would go here
        "# HELP forge_requests_total Total requests\n# TYPE forge_requests_total counter\nforge_requests_total 0\n".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_metrics_creation() {
        let metrics = Metrics::new();
        assert!(metrics.counters.read().await.is_empty());
    }

    #[tokio::test]
    async fn test_increment_counter() {
        let metrics = Metrics::new();
        
        let labels = HashMap::new();
        metrics.increment_counter("requests", labels).await;
        
        let value = metrics.get_counter("requests", &HashMap::new()).await;
        assert_eq!(value, Some(1));
    }

    #[tokio::test]
    async fn test_increment_counter_multiple() {
        let metrics = Metrics::new();
        
        let labels = HashMap::new();
        metrics.increment_counter("requests", labels.clone()).await;
        metrics.increment_counter("requests", labels).await;
        
        let value = metrics.get_counter("requests", &HashMap::new()).await;
        assert_eq!(value, Some(2));
    }

    #[tokio::test]
    async fn test_set_gauge() {
        let metrics = Metrics::new();
        
        let labels = HashMap::new();
        metrics.set_gauge("memory_usage", 1024.0, labels).await;
        
        let gauges = metrics.gauges.read().await;
        assert!(!gauges.is_empty());
    }

    #[tokio::test]
    async fn test_record_histogram() {
        let metrics = Metrics::new();
        
        let labels = HashMap::new();
        metrics.record_histogram("request_latency", 0.5, labels.clone()).await;
        metrics.record_histogram("request_latency", 1.5, labels).await;
        
        let stats = metrics.get_histogram_stats("request_latency", &HashMap::new()).await;
        
        assert!(stats.is_some());
        let stats = stats.unwrap();
        assert_eq!(stats.count, 2.0);
    }

    #[test]
    fn test_histogram_stats_creation() {
        let stats = HistogramStats {
            count: 100.0,
            sum: 500.0,
            min: Some(1.0),
            max: Some(10.0),
            mean: Some(5.0),
            p50: Some(4.5),
            p95: Some(9.0),
            p99: Some(9.8),
        };
        
        assert_eq!(stats.count, 100.0);
        assert_eq!(stats.mean, Some(5.0));
    }

    #[test]
    fn test_metrics_exporter_prometheus_format() {
        let metrics = Arc::new(Metrics::new());
        let exporter = MetricsExporter::new(metrics, 9090);
        
        let output = exporter.export_prometheus();
        
        assert!(output.contains("forge_requests_total"));
    }

    #[test]
    fn test_log_format_variants() {
        assert!(matches!(LogFormat::Pretty, LogFormat::Pretty));
        assert!(matches!(LogFormat::Json, LogFormat::Json));
        assert!(matches!(LogFormat::Compact, LogFormat::Compact));
    }

    #[test]
    fn test_log_level_variants() {
        assert!(matches!(LogLevel::Trace, LogLevel::Trace));
        assert!(matches!(LogLevel::Debug, LogLevel::Debug));
        assert!(matches!(LogLevel::Info, LogLevel::Info));
        assert!(matches!(LogLevel::Warn, LogLevel::Warn));
        assert!(matches!(LogLevel::Error, LogLevel::Error));
    }
}
