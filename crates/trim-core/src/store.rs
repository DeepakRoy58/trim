// sqlite store. opened lazily.
use anyhow::Result;
use sqlx::SqlitePool;

pub async fn open(path: &str) -> Result<SqlitePool> {
    let url = format!("sqlite:{}", path);
    let pool = SqlitePool::connect(&url).await?;
    for pragma in [
        "PRAGMA journal_mode=WAL",
        "PRAGMA synchronous=NORMAL",
        "PRAGMA cache_size=-2000",
        "PRAGMA mmap_size=0",
        "PRAGMA wal_autocheckpoint=1000",
    ] {
        let _ = sqlx::query(pragma).execute(&pool).await;
    }
    sqlx::query("CREATE TABLE IF NOT EXISTS samples (ts INTEGER, used_bytes REAL)")
        .execute(&pool)
        .await?;
    sqlx::query("CREATE TABLE IF NOT EXISTS peaks (app TEXT, profile TEXT, peak_rss INTEGER, PRIMARY KEY(app,profile))").execute(&pool).await?;
    sqlx::query("CREATE TABLE IF NOT EXISTS exec_peaks (exe TEXT PRIMARY KEY, peak_rss INTEGER, runs INTEGER)").execute(&pool).await?;
    Ok(pool)
}

/// Record a peak memory usage for an executable
pub async fn record_peak(pool: &SqlitePool, exe: &str, peak_rss: u64) -> Result<()> {
    sqlx::query(
        "INSERT INTO exec_peaks (exe, peak_rss, runs) VALUES (?, ?, 1)
         ON CONFLICT(exe) DO UPDATE SET peak_rss = MAX(peak_rss, excluded.peak_rss), runs = runs + 1"
    )
    .bind(exe)
    .bind(peak_rss as i64)
    .execute(pool)
    .await?;
    Ok(())
}

/// Get the 90th percentile peak for an executable (approximate using max)
pub fn get_predicted_peak(_exe: &str) -> Option<u64> {
    // For now, just return None - full implementation needs async pool access
    None
}
