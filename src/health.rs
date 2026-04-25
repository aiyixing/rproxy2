use crate::metrics::Metrics;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct HealthStatus {
    pub status: String,
    pub metrics: MetricsInfo,
}

#[derive(Debug, Clone, Serialize)]
pub struct MetricsInfo {
    pub active_connections: usize,
    pub total_requests: usize,
    pub total_responses: usize,
    pub total_errors: usize,
}

impl HealthStatus {
    pub fn healthy(metrics: &Metrics) -> Self {
        let stats = metrics.get_stats();
        Self {
            status: "healthy".to_string(),
            metrics: MetricsInfo {
                active_connections: stats.active_connections,
                total_requests: stats.total_requests,
                total_responses: stats.total_responses,
                total_errors: stats.total_errors,
            },
        }
    }

    pub fn unhealthy(metrics: &Metrics, reason: &str) -> Self {
        let stats = metrics.get_stats();
        Self {
            status: format!("unhealthy: {}", reason),
            metrics: MetricsInfo {
                active_connections: stats.active_connections,
                total_requests: stats.total_requests,
                total_responses: stats.total_responses,
                total_errors: stats.total_errors,
            },
        }
    }

    pub fn to_json(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(serde_json::to_string(self)?)
    }
}
