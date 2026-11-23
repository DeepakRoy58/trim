// sqlite store. opened lazily.
use anyhow::Result;
use sqlx::SqlitePool;

pub async fn open(path: &str) -> Result<SqlitePool> {
    let url = format!("sqlite:{}", path);
    let pool = SqlitePool::connect(&url).await?;
    for pragma in ["PRAGMA journal_mode=WAL", "PRAGMA synchronous=NORMAL", "PRAGMA cache_size=-2000", "PRAGMA mmap_size=0", "PRAGMA wal_autocheckpoint=1000"] {
        let _ = sqlx::query(pragma).execute(&pool).await;
    }
    sqlx::query("CREATE TABLE IF NOT EXISTS samples (ts INTEGER, used_bytes REAL)").execute(&pool).await?;
    sqlx::query("CREATE TABLE IF NOT EXISTS peaks (app TEXT, profile TEXT, peak_rss INTEGER, PRIMARY KEY(app,profile))").execute(&pool).await?;
    Ok(pool)
}
