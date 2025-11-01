use crate::config::Config;
use sqlx::PgPool;
use std::sync::Arc;
use tokio::time::{Duration, interval};

/// Background task that periodically deletes old requests based on retention policy
pub async fn start_cleanup_task(db: PgPool, config: Arc<Config>) {
    let cleanup_interval_secs = config.limits.cleanup_interval_seconds;
    let mut interval = interval(Duration::from_secs(cleanup_interval_secs));

    tracing::info!(
        "Starting cleanup task - will delete requests older than {} hours every {} seconds",
        config.limits.cleanup_request_retention_hours,
        cleanup_interval_secs
    );

    loop {
        interval.tick().await;

        match cleanup_old_requests(&db, config.limits.cleanup_request_retention_hours).await {
            Ok(deleted_count) => {
                if deleted_count > 0 {
                    tracing::info!("Cleanup task: deleted {} old requests", deleted_count);
                }
            }
            Err(e) => {
                tracing::error!("Cleanup task error: {:?}", e);
            }
        }
    }
}

/// Delete requests older than the specified retention hours
async fn cleanup_old_requests(db: &PgPool, retention_hours: i64) -> Result<u64, sqlx::Error> {
    let result =
        sqlx::query("DELETE FROM http_requests WHERE created_at < NOW() - INTERVAL '1 hour' * $1")
            .bind(retention_hours)
            .execute(db)
            .await?;

    Ok(result.rows_affected())
}
