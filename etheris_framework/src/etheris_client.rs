use etheris_database::EtherisDatabase;
use etheris_discord::{
    twilight_model::{
        id::{marker::UserMarker, Id},
        user::{CurrentUser, User},
    },
    DiscordHttpClient,
};
use std::{
    collections::{HashMap, HashSet},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, Weak,
    },
};
use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard, RwLock};

#[derive(Debug)]
pub struct EtherisClient {
    pub http: Arc<DiscordHttpClient>,
    pub is_ready: AtomicBool,
    pub users_fighting: RwLock<HashSet<Id<UserMarker>>>,
    user_locks: Mutex<HashMap<Id<UserMarker>, Weak<AsyncMutex<()>>>>,
}

impl EtherisClient {
    pub fn new(token: String) -> Self {
        Self {
            http: Arc::new(DiscordHttpClient::new(token)),
            is_ready: AtomicBool::new(false),
            users_fighting: RwLock::new(HashSet::new()),
            user_locks: Mutex::new(HashMap::new()),
        }
    }

    fn get_or_create_user_lock(&self, id: Id<UserMarker>) -> Arc<AsyncMutex<()>> {
        let mut map = self
            .user_locks
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        if map.len() > 256 {
            map.retain(|_, weak| weak.strong_count() > 0);
        }

        if let Some(existing) = map.get(&id).and_then(Weak::upgrade) {
            return existing;
        }

        let lock = Arc::new(AsyncMutex::new(()));
        map.insert(id, Arc::downgrade(&lock));
        lock
    }

    pub async fn lock_user(&self, id: Id<UserMarker>) -> OwnedMutexGuard<()> {
        self.get_or_create_user_lock(id).lock_owned().await
    }

    pub fn try_lock_user(&self, id: Id<UserMarker>) -> Option<OwnedMutexGuard<()>> {
        self.get_or_create_user_lock(id).try_lock_owned().ok()
    }

    pub async fn current_user(&self) -> anyhow::Result<CurrentUser> {
        Ok(self.http.current_user().await?.model().await?)
    }

    pub async fn get_user(&self, id: Id<UserMarker>) -> anyhow::Result<User> {
        Ok(self.http.user(id).await?.model().await?)
    }

    pub async fn init(&self, _db: Arc<EtherisDatabase>) -> anyhow::Result<()> {
        self.is_ready.swap(true, Ordering::Relaxed);
        let current_user = self.current_user().await?;

        tracing::info!(
            username = %current_user.name,
            user_id = %current_user.id,
            "Discord client initialized"
        );

        Ok(())
    }

    pub async fn mark_user_as_fighter(&self, id: Id<UserMarker>) {
        self.users_fighting.write().await.insert(id);
    }

    pub async fn remove_user_fighting_mark(&self, id: Id<UserMarker>) {
        self.users_fighting.write().await.remove(&id);
    }

    pub async fn is_user_fighting(&self, id: Id<UserMarker>) -> bool {
        self.users_fighting.read().await.contains(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fighting_marks_lifecycle() {
        let client = EtherisClient::new("dummy-token".to_string());
        let user_id = Id::new(100);

        assert!(!client.is_user_fighting(user_id).await);
        client.mark_user_as_fighter(user_id).await;
        assert!(client.is_user_fighting(user_id).await);
        client.remove_user_fighting_mark(user_id).await;
        assert!(!client.is_user_fighting(user_id).await);
    }

    #[tokio::test]
    async fn test_user_locks_serialize_same_user_and_allow_different_users() {
        let client = EtherisClient::new("dummy-token".to_string());
        let user_a = Id::new(1);
        let user_b = Id::new(2);

        let guard_a = client.lock_user(user_a).await;
        assert!(client.try_lock_user(user_a).is_none());

        let guard_b = client.try_lock_user(user_b);
        assert!(guard_b.is_some());
        drop(guard_b);

        drop(guard_a);
        assert!(client.try_lock_user(user_a).is_some());
    }
}
