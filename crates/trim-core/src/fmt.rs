//! small text helpers for sentences the user reads.

/// format a byte count the way a person says it, for example 2GiB.
pub fn human_size(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = 1024 * 1024 * 1024;
    if bytes >= GIB && bytes.is_multiple_of(GIB) {
        format!("{}GiB", bytes / GIB)
    } else if bytes >= GIB {
        format!("{:.1}GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB && bytes.is_multiple_of(MIB) {
        format!("{}MiB", bytes / MIB)
    } else if bytes >= MIB {
        format!("{:.0}MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{}KiB", bytes / KIB)
    } else {
        format!("{bytes}B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_exact_units() {
        assert_eq!(human_size(2 * 1024 * 1024 * 1024), "2GiB");
        assert_eq!(human_size(512 * 1024 * 1024), "512MiB");
        assert_eq!(human_size(1024), "1KiB");
        assert_eq!(human_size(500), "500B");
    }
}
