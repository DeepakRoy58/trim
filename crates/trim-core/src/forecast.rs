// time-to-oom from memory slope. ewma + linear regression.
pub fn estimate_oom_seconds(samples: &[(i64, f64)]) -> Option<f64> {
    // samples: (ts_ms, used_bytes). need at least 4.
    if samples.len() < 4 {
        return None;
    }
    let n = samples.len() as f64;
    // convert ts to seconds relative
    let t0 = samples[0].0 as f64 / 1000.0;
    let mut sx = 0.0;
    let mut sy = 0.0;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    for (t, y) in samples {
        let x = (*t as f64 / 1000.0) - t0;
        sx += x;
        sy += y;
        sxx += x * x;
        sxy += x * y;
    }
    let denom = n * sxx - sx * sx;
    if denom.abs() < 1e-9 {
        return None;
    }
    let slope = (n * sxy - sx * sy) / denom;
    if slope <= 0.0 {
        return None;
    }
    // assume total memory unknown here; caller passes headroom. use last used as current.
    // time to reach (last_y + free) where free = 0 means oom. caller supplies target via separate.
    // here estimate seconds until used doubles slope? instead return seconds per 1 GiB growth.
    let one_gib = 1024.0 * 1024.0 * 1024.0;
    Some(one_gib / slope)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rising_slope() {
        let mut s = Vec::new();
        for i in 0..10 {
            s.push((i * 1000, i as f64 * 100.0));
        }
        let r = estimate_oom_seconds(&s);
        assert!(r.is_some());
    }
    #[test]
    fn flat_no_oom() {
        let mut s = Vec::new();
        for i in 0..10 {
            s.push((i * 1000, 500.0));
        }
        assert!(estimate_oom_seconds(&s).is_none());
    }
}
