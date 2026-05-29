/// Redis-backed sliding window rate limiter.
/// Usage: call `check_rate_limit(redis, key, limit, window_secs)` in handlers.
use redis::AsyncCommands;
use crate::config::redis::RedisPool;
use crate::errors::app_error::AppError;

pub async fn check_rate_limit(
    redis: &mut RedisPool,
    key: &str,
    limit: u64,
    window_secs: u64,
) -> Result<(), AppError> {
    let redis_key = format!("rate_limit:{}", key);

    let count: u64 = redis.incr(&redis_key, 1).await
        .map_err(|e| AppError::Redis(e))?;

    if count == 1 {
        // First request in window — set expiry
        let _: () = redis.expire(&redis_key, window_secs as i64).await
            .map_err(|e| AppError::Redis(e))?;
    }

    if count > limit {
        return Err(AppError::RateLimited);
    }

    Ok(())
}
