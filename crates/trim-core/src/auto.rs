// auto mode: react to pressure with hysteresis.
pub struct AutoState {
    pub paused: bool,
    pub last_pressure: f64,
    pub threshold_high: f64,
    pub threshold_low: f64,
}

impl AutoState {
    pub fn new() -> Self {
        Self {
            paused: false,
            last_pressure: 0.0,
            threshold_high: 60.0,
            threshold_low: 30.0,
        }
    }
    pub fn should_squeeze(&mut self, pressure: f64) -> bool {
        if self.paused {
            return false;
        }
        self.last_pressure = pressure;
        pressure > self.threshold_high
    }
    pub fn should_release(&self, pressure: f64) -> bool {
        pressure < self.threshold_low
    }
}

impl Default for AutoState {
    fn default() -> Self {
        Self::new()
    }
}
