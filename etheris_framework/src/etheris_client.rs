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
pub struct UserCommandGuard {
    user_id: Id<UserMarker>,
    active_commands: Arc<Mutex<HashMap<Id<UserMarker>, String>>>,
    _guard: OwnedMutexGuard<()>,
}

impl Drop for UserCommandGuard {
    fn drop(&mut self) {
        let mut active = self
            .active_commands
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        active.remove(&self.user_id);
    }
}

pub fn format_busy_command_message(active_command: Option<&str>) -> String {
    match active_command {
        Some(cmd) if !cmd.is_empty() => {
            format!("aguarde a conclusão do seu comando anterior (`/{cmd}`) antes de usar outro!")
        }
        _ => "aguarde a conclusão do seu comando anterior antes de usar outro!".to_string(),
    }
}

#[derive(Debug)]
pub struct EtherisClient {
    pub http: Arc<DiscordHttpClient>,
    pub is_ready: AtomicBool,
    pub users_fighting: RwLock<HashSet<Id<UserMarker>>>,
    user_locks: Mutex<HashMap<Id<UserMarker>, Weak<AsyncMutex<()>>>>,
    active_commands: Arc<Mutex<HashMap<Id<UserMarker>, String>>>,
}

impl EtherisClient {
    pub fn new(token: String) -> Self {
        Self {
            http: Arc::new(DiscordHttpClient::new(token)),
            is_ready: AtomicBool::new(false),
            users_fighting: RwLock::new(HashSet::new()),
            user_locks: Mutex::new(HashMap::new()),
            active_commands: Arc::new(Mutex::new(HashMap::new())),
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

    pub fn active_user_command(&self, id: Id<UserMarker>) -> Option<String> {
        self.active_commands
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(&id)
            .cloned()
    }

    pub async fn lock_user_for(
        &self,
        id: Id<UserMarker>,
        command: impl Into<String>,
    ) -> UserCommandGuard {
        let guard = self.lock_user(id).await;
        let command = command.into();
        {
            let mut active = self
                .active_commands
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            active.insert(id, command);
        }
        UserCommandGuard {
            user_id: id,
            active_commands: Arc::clone(&self.active_commands),
            _guard: guard,
        }
    }

    pub async fn try_lock_user_for_timeout(
        &self,
        id: Id<UserMarker>,
        command: impl Into<String>,
        timeout: std::time::Duration,
    ) -> Result<UserCommandGuard, Option<String>> {
        match tokio::time::timeout(timeout, self.lock_user_for(id, command)).await {
            Ok(guard) => Ok(guard),
            Err(_) => Err(self.active_user_command(id)),
        }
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

    #[tokio::test]
    async fn test_user_command_guard_tracks_active_command_and_clears_on_drop() {
        let client = EtherisClient::new("dummy-token".to_string());
        let user_id = Id::new(42);

        assert_eq!(client.active_user_command(user_id), None);

        let guard = client.lock_user_for(user_id, "tutorial").await;
        assert_eq!(
            client.active_user_command(user_id).as_deref(),
            Some("tutorial")
        );

        let err = client
            .try_lock_user_for_timeout(user_id, "perfil", std::time::Duration::from_millis(20))
            .await
            .expect_err("second command should time out while first holds guard");
        assert_eq!(err.as_deref(), Some("tutorial"));

        drop(guard);
        assert_eq!(client.active_user_command(user_id), None);

        let guard2 = client
            .try_lock_user_for_timeout(user_id, "perfil", std::time::Duration::from_millis(20))
            .await
            .expect("second command should succeed once guard is dropped");
        assert_eq!(
            client.active_user_command(user_id).as_deref(),
            Some("perfil")
        );
        drop(guard2);
        assert_eq!(client.active_user_command(user_id), None);
    }

    #[tokio::test]
    async fn test_try_lock_user_for_timeout_waits_for_fast_release() {
        let client = Arc::new(EtherisClient::new("dummy-token".to_string()));
        let user_id = Id::new(43);

        let guard = client.lock_user_for(user_id, "viajar").await;
        let client_clone = Arc::clone(&client);
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            drop(guard);
        });

        let acquired = client_clone
            .try_lock_user_for_timeout(user_id, "perfil", std::time::Duration::from_millis(250))
            .await
            .expect("lock should be acquired after fast release");
        assert_eq!(
            client.active_user_command(user_id).as_deref(),
            Some("perfil")
        );
        drop(acquired);
    }

    #[test]
    fn test_format_busy_command_message() {
        assert_eq!(
            format_busy_command_message(Some("tutorial")),
            "aguarde a conclusão do seu comando anterior (`/tutorial`) antes de usar outro!"
        );
        assert_eq!(
            format_busy_command_message(Some("")),
            "aguarde a conclusão do seu comando anterior antes de usar outro!"
        );
        assert_eq!(
            format_busy_command_message(None),
            "aguarde a conclusão do seu comando anterior antes de usar outro!"
        );
    }
}
