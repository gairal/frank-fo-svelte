use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::RwLock;

struct CacheEntry<T> {
    expires_at: Instant,
    value: T,
}

#[allow(
    clippy::redundant_pub_crate,
    reason = "unreachable_pub forbids pub in private module"
)]
pub(crate) struct TtlCache<T> {
    entry: Arc<RwLock<Option<CacheEntry<T>>>>,
    ttl: Duration,
}

impl<T> Clone for TtlCache<T> {
    fn clone(&self) -> Self {
        Self {
            entry: Arc::clone(&self.entry),
            ttl: self.ttl,
        }
    }
}

impl<T> TtlCache<T> {
    #[allow(
        clippy::redundant_pub_crate,
        reason = "unreachable_pub forbids pub in private module"
    )]
    pub(crate) fn new(ttl: Duration) -> Self {
        Self {
            entry: Arc::new(RwLock::new(None)),
            ttl,
        }
    }

    #[allow(
        clippy::redundant_pub_crate,
        reason = "unreachable_pub forbids pub in private module"
    )]
    pub(crate) async fn get_or_try_init<E, F>(
        &self,
        load: impl FnOnce() -> F + Send,
    ) -> Result<T, E>
    where
        T: Clone + Send + Sync,
        F: Future<Output = Result<T, E>> + Send,
    {
        if self.ttl.is_zero() {
            return load().await;
        }

        if let Some(cached) = self.entry.read().await.as_ref()
            && Instant::now() < cached.expires_at
        {
            return Ok(cached.value.clone());
        }

        let mut guard = self.entry.write().await;
        if let Some(cached) = guard.as_ref()
            && Instant::now() < cached.expires_at
        {
            return Ok(cached.value.clone());
        }

        let value = load().await?;
        let expires_at = Instant::now()
            .checked_add(self.ttl)
            .unwrap_or_else(Instant::now);
        *guard = Some(CacheEntry {
            expires_at,
            value: value.clone(),
        });
        drop(guard);

        Ok(value)
    }
}
