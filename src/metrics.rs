use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone, Default)]
pub struct Metrics {
    inner: Arc<MetricsInner>,
}

#[derive(Debug, Default)]
struct MetricsInner {
    active_connections: AtomicUsize,
    total_requests: AtomicUsize,
    total_responses: AtomicUsize,
    total_errors: AtomicUsize,
}

impl Metrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn increment_active_connections(&self) {
        self.inner.active_connections.fetch_add(1, Ordering::Relaxed);
    }

    pub fn decrement_active_connections(&self) {
        self.inner.active_connections.fetch_sub(1, Ordering::Relaxed);
    }

    pub fn increment_total_requests(&self) {
        self.inner.total_requests.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_total_responses(&self) {
        self.inner.total_responses.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_total_errors(&self) {
        self.inner.total_errors.fetch_add(1, Ordering::Relaxed);
    }

    pub fn get_stats(&self) -> MetricsStats {
        MetricsStats {
            active_connections: self.inner.active_connections.load(Ordering::Relaxed),
            total_requests: self.inner.total_requests.load(Ordering::Relaxed),
            total_responses: self.inner.total_responses.load(Ordering::Relaxed),
            total_errors: self.inner.total_errors.load(Ordering::Relaxed),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct MetricsStats {
    pub active_connections: usize,
    pub total_requests: usize,
    pub total_responses: usize,
    pub total_errors: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_initialization() {
        let metrics = Metrics::new();
        let stats = metrics.get_stats();
        
        assert_eq!(stats.active_connections, 0);
        assert_eq!(stats.total_requests, 0);
        assert_eq!(stats.total_responses, 0);
        assert_eq!(stats.total_errors, 0);
    }

    #[test]
    fn test_increment_metrics() {
        let metrics = Metrics::new();
        
        metrics.increment_total_requests();
        metrics.increment_total_requests();
        metrics.increment_total_responses();
        metrics.increment_total_errors();
        
        let stats = metrics.get_stats();
        
        assert_eq!(stats.total_requests, 2);
        assert_eq!(stats.total_responses, 1);
        assert_eq!(stats.total_errors, 1);
    }

    #[test]
    fn test_active_connections() {
        let metrics = Metrics::new();
        
        metrics.increment_active_connections();
        metrics.increment_active_connections();
        assert_eq!(metrics.get_stats().active_connections, 2);
        
        metrics.decrement_active_connections();
        assert_eq!(metrics.get_stats().active_connections, 1);
    }

    #[test]
    fn test_metrics_clone() {
        let metrics = Metrics::new();
        metrics.increment_total_requests();
        
        let cloned = metrics.clone();
        cloned.increment_total_requests();
        
        assert_eq!(metrics.get_stats().total_requests, 2);
        assert_eq!(cloned.get_stats().total_requests, 2);
    }
}
