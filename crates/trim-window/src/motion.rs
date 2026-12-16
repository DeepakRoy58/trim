// Motion helpers. Everything animated in the window goes through these curves,
// and reduced motion turns every duration to zero.

use std::time::Instant;

fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

/// Critically damped: smooth, no overshoot. For opacity and layout.
pub fn soft(p: f32) -> f32 {
    let p = clamp01(p);
    if p >= 1.0 {
        return 1.0;
    }
    let f = |q: f32| 1.0 - (-7.0 * q).exp() * (1.0 + 7.0 * q);
    f(p) / f(1.0)
}

/// From rest with a small overshoot. For sizes and positions that "settle".
pub fn spring(p: f32) -> f32 {
    let p = clamp01(p);
    if p >= 1.0 {
        return 1.0;
    }
    let raw = |q: f32| {
        1.0 - (-6.5 * q).exp() * ((9.86 * q).cos() + (6.5 / 9.86) * (9.86 * q).sin())
    };
    raw(p) / raw(1.0)
}

/// Fast start, long tail. For small opacity reveals only.
pub fn expo(p: f32) -> f32 {
    let p = clamp01(p);
    if p >= 1.0 {
        return 1.0;
    }
    (1.0 - 2f32.powf(-10.0 * p)) / (1.0 - 2f32.powf(-10.0))
}

/// In-out quint. For travel across the screen.
pub fn in_out(p: f32) -> f32 {
    let p = clamp01(p);
    if p < 0.5 {
        16.0 * p.powi(5)
    } else {
        1.0 - (-2.0 * p + 2.0).powi(5) / 2.0
    }
}

static REDUCED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Reduced motion from the environment or the desktop setting, read once.
pub fn reduced_motion() -> bool {
    *REDUCED.get_or_init(|| {
        if std::env::var("TRIM_REDUCED_MOTION").is_ok() {
            return true;
        }
        std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "enable-animations"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains("false"))
            .unwrap_or(false)
    })
}

/// One animated value that springs toward its target.
#[derive(Clone, Copy)]
pub struct Anim {
    from: f32,
    to: f32,
    started: Option<Instant>,
}

impl Anim {
    pub fn new(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            started: None,
        }
    }

    pub fn set_target(&mut self, target: f32, now: Instant) {
        if (self.to - target).abs() < 0.01 {
            return;
        }
        self.from = self.value(now);
        self.to = target;
        self.started = Some(now);
    }

    pub fn value(&self, now: Instant) -> f32 {
        if reduced_motion() {
            return self.to;
        }
        match self.started {
            Some(start) => {
                let p = now.duration_since(start).as_secs_f32() / 0.5;
                self.from + (self.to - self.from) * spring(p)
            }
            None => self.to,
        }
    }

    pub fn is_animating(&self, now: Instant) -> bool {
        !reduced_motion()
            && self
                .started
                .map(|s| now.duration_since(s).as_secs_f32() < 0.5)
                .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curves_span_zero_to_one() {
        for f in [soft, spring, expo, in_out] {
            assert_eq!(f(0.0), 0.0);
            assert_eq!(f(1.0), 1.0);
            for i in 0..=10 {
                let v = f(i as f32 / 10.0);
                assert!(v >= -0.2 && v <= 1.2, "{v}");
            }
        }
    }

    #[test]
    fn anim_moves_toward_target() {
        let now = Instant::now();
        let mut a = Anim::new(0.0);
        a.set_target(100.0, now);
        assert!(a.value(now) < 10.0);
        assert!(a.value(now) >= 0.0);
        // after the duration it is settled
        assert!((a.value(now + std::time::Duration::from_millis(600)) - 100.0).abs() < 0.01);
    }
}
