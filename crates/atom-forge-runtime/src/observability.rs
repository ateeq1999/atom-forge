//! Observability - Logging, Tracing, and Metrics

use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

pub struct Logger {
    inner: tracing_subscriber::fmt::Formatter,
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
        
        Self {
            inner: tracing_subscriber::fmt::Formatter::default(),
            level,
        }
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
                        .json()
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
        log::info!("Starting metrics exporter on port {}", self.port);
    }

    pub fn export_prometheus(&self) -> String {
        // Prometheus format export would go here
        "# HELP forge_requests_total Total requests\n# TYPE forge_requests_total counter\nforge_requests_total 0\n".to_string()
    }
}
