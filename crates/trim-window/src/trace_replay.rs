// Trace replay integration for deterministic UI testing.
// Uses the trim-ui-dev crate (dev-only, never ships).

use std::time::{Duration, Instant};
use trim_ui_dev::TracePlayer;

/// Replay controller for UI testing
pub struct ReplayController {
    player: Option<TracePlayer>,
    current_sample: Option<serde_json::Value>,
    last_update: Instant,
    interval: Duration,
    playing: bool,
    loop_playback: bool,
}

impl ReplayController {
    pub fn new() -> Self {
        Self {
            player: None,
            current_sample: None,
            last_update: Instant::now(),
            interval: Duration::from_secs(1),
            playing: false,
            loop_playback: true,
        }
    }

    pub fn load_trace(&mut self, path: &str) -> Result<(), String> {
        self.player = Some(TracePlayer::new(path)?);
        self.current_sample = None;
        Ok(())
    }

    pub fn start(&mut self) {
        self.playing = true;
        self.last_update = Instant::now();
    }

    pub fn stop(&mut self) {
        self.playing = false;
    }

    pub fn set_interval(&mut self, interval: Duration) {
        self.interval = interval;
    }

    pub fn set_loop(&mut self, loop_playback: bool) {
        self.loop_playback = loop_playback;
    }

    pub fn current_sample(&self) -> Option<&serde_json::Value> {
        self.current_sample.as_ref()
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    pub fn update(&mut self) -> bool {
        if !self.playing || self.last_update.elapsed() < self.interval {
            return false;
        }
        self.last_update = Instant::now();
        let Some(player) = &mut self.player else {
            return false;
        };
        if let Some(sample) = player.next_sample() {
            self.current_sample = Some(sample);
            return true;
        }
        if self.loop_playback {
            player.reset();
            if let Some(sample) = player.next_sample() {
                self.current_sample = Some(sample);
                return true;
            }
        }
        self.playing = false;
        false
    }

    pub fn step_forward(&mut self) -> bool {
        let Some(player) = &mut self.player else {
            return false;
        };
        match player.next_sample() {
            Some(sample) => {
                self.current_sample = Some(sample);
                true
            }
            None => false,
        }
    }

    pub fn progress(&self) -> f32 {
        self.player.as_ref().map(|p| p.progress()).unwrap_or(0.0)
    }
}

impl Default for ReplayController {
    fn default() -> Self {
        Self::new()
    }
}
