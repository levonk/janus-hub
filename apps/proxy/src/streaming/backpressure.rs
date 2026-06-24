use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Clone)]
pub struct BackpressureConfig {
    pub max_buffer_size: usize,
    pub high_water_mark: usize,
    pub low_water_mark: usize,
    pub backpressure_threshold: f64,
}

impl Default for BackpressureConfig {
    fn default() -> Self {
        Self {
            max_buffer_size: 10_000, // 10K chunks
            high_water_mark: 7_500,  // 75% of max
            low_water_mark: 2_500,   // 25% of max
            backpressure_threshold: 0.8, // 80% full
        }
    }
}

pub struct BackpressureController {
    config: BackpressureConfig,
    current_buffer_size: AtomicUsize,
    total_dropped: AtomicUsize,
}

impl BackpressureController {
    pub fn new(config: BackpressureConfig) -> Self {
        Self {
            config,
            current_buffer_size: AtomicUsize::new(0),
            total_dropped: AtomicUsize::new(0),
        }
    }

    pub fn with_default_config() -> Self {
        Self::new(BackpressureConfig::default())
    }

    pub fn can_accept(&self) -> bool {
        let current = self.current_buffer_size.load(Ordering::Relaxed);
        current < self.config.max_buffer_size
    }

    pub fn is_under_backpressure(&self) -> bool {
        let current = self.current_buffer_size.load(Ordering::Relaxed);
        let threshold = (self.config.max_buffer_size as f64 * self.config.backpressure_threshold) as usize;
        current >= threshold
    }

    pub fn is_high_water_mark(&self) -> bool {
        let current = self.current_buffer_size.load(Ordering::Relaxed);
        current >= self.config.high_water_mark
    }

    pub fn is_low_water_mark(&self) -> bool {
        let current = self.current_buffer_size.load(Ordering::Relaxed);
        current <= self.config.low_water_mark
    }

    pub fn increment(&self) -> bool {
        if self.can_accept() {
            self.current_buffer_size.fetch_add(1, Ordering::Relaxed);
            true
        } else {
            self.total_dropped.fetch_add(1, Ordering::Relaxed);
            false
        }
    }

    pub fn decrement(&self) {
        self.current_buffer_size.fetch_sub(1, Ordering::Relaxed);
    }

    pub fn current_size(&self) -> usize {
        self.current_buffer_size.load(Ordering::Relaxed)
    }

    pub fn dropped_count(&self) -> usize {
        self.total_dropped.load(Ordering::Relaxed)
    }

    pub fn reset(&self) {
        self.current_buffer_size.store(0, Ordering::Relaxed);
    }

    pub fn utilization(&self) -> f64 {
        let current = self.current_buffer_size.load(Ordering::Relaxed);
        current as f64 / self.config.max_buffer_size as f64
    }
}

impl Default for BackpressureController {
    fn default() -> Self {
        Self::with_default_config()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backpressure_controller() {
        let config = BackpressureConfig {
            max_buffer_size: 100,
            high_water_mark: 75,
            low_water_mark: 25,
            backpressure_threshold: 0.8,
        };
        let controller = BackpressureController::new(config);

        assert!(controller.can_accept());
        assert!(!controller.is_under_backpressure());

        // Fill to backpressure threshold (80% of 100 = 80)
        for _ in 0..80 {
            controller.increment();
        }

        assert!(controller.can_accept()); // 80 < 100, so still can accept
        assert!(controller.is_under_backpressure()); // 80 >= 80, so under backpressure
        assert!(controller.is_high_water_mark()); // 80 >= 75, so high water mark

        // Fill beyond capacity
        for _ in 0..21 {
            controller.increment();
        }

        assert!(!controller.can_accept()); // 101 >= 100, so cannot accept

        // Drain to low water mark
        for _ in 0..76 {
            controller.decrement();
        }

        assert!(controller.can_accept());
        assert!(!controller.is_under_backpressure());
        assert!(controller.is_low_water_mark());
    }

    #[test]
    fn test_dropped_counting() {
        let controller = BackpressureController::with_default_config();

        // Fill buffer
        for _ in 0..10_000 {
            controller.increment();
        }

        // Try to add more - should be dropped
        for _ in 0..100 {
            controller.increment();
        }

        assert_eq!(controller.dropped_count(), 100);
    }
}
