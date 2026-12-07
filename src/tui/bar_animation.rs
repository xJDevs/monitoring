//! Bars grow smoothly: each one eases from what it shows towards its new value.

use std::collections::HashMap;

/// How much of the remaining distance a bar covers in one frame.
const EASING: f64 = 0.28;
const SETTLED: f64 = 0.002;

#[derive(Default)]
pub struct BarAnimation {
    /// What each bar shows now and where it is going.
    values: HashMap<String, (f64, f64)>,
}

impl BarAnimation {
    /// What the bar `key` shows in this frame, now heading to `target`. A new bar starts empty.
    pub fn shown(&mut self, key: &str, target: f64) -> f64 {
        let entry = self.values.entry(key.to_string()).or_insert((0.0, target));
        entry.1 = target;
        entry.0
    }

    /// Moves every bar one frame closer to its target.
    pub fn step(&mut self) {
        for (shown, target) in self.values.values_mut() {
            let distance = *target - *shown;
            *shown = if distance.abs() < SETTLED {
                *target
            } else {
                *shown + distance * EASING
            };
        }
    }

    pub fn is_moving(&self) -> bool {
        self.values.values().any(|(shown, target)| shown != target)
    }
}
