//! Secrets (OAuth tokens, API keys, the MCP token) kept apart from the cache database.
//!
//! The app installs an OS keyring vault with [`Store::with_vault`]. A store without one (tests,
//! the CLI, demo mode) keeps a secret in the `meta` table under a `secret:` key, as before.

use std::sync::Arc;

use crate::error::{Error, Result};
use crate::store::Store;

const META_PREFIX: &str = "secret:";

/// Where a store keeps its secrets. An implementation handles its own write failures,
/// e.g. by keeping a value in memory for the session, and never writes a secret into the database.
/// `set` tells whether the value outlives this session.
/// `get` tells a missing secret (`Ok(None)`) from one it could not read (`Err`), so a caller
/// never mistakes a locked keyring for an empty one.
pub trait SecretVault: Send + Sync {
    fn get(&self, key: &str) -> std::result::Result<Option<String>, String>;
    fn set(&self, key: &str, value: &str) -> bool;
    fn delete(&self, key: &str);
}

impl Store {
    /// Keeps secrets in `vault` instead of the `meta` table.
    pub fn with_vault(mut self, vault: Arc<dyn SecretVault>) -> Self {
        self.vault = Some(vault);
        self
    }

    pub fn secret(&self, key: &str) -> Result<Option<String>> {
        let store = self.secrets_store();
        let Some(vault) = &store.vault else {
            return store.meta(&meta_key(key));
        };
        // The fork's 0.10.1-rc.1 opened the cache without its vault. What it left in `meta` is
        // newer than the vault's value.
        let Some(plain) = store.meta(&meta_key(key))? else {
            return vault.get(key).map_err(Error::Vault);
        };
        if vault.set(key, &plain) {
            store.delete_meta(&meta_key(key))?;
        }
        Ok(Some(plain))
    }

    pub fn set_secret(&self, key: &str, value: &str) -> Result<()> {
        let store = self.secrets_store();
        match &store.vault {
            Some(vault) => {
                let kept = vault.set(key, value);
                // An older plain copy goes, unless it is the only one that outlives this session.
                if kept || store.meta(&meta_key(key))?.as_deref() != Some(value) {
                    store.delete_meta(&meta_key(key))?;
                }
                Ok(())
            }
            None => store.set_meta(&meta_key(key), value),
        }
    }

    pub fn delete_secret(&self, key: &str) -> Result<()> {
        let store = self.secrets_store();
        if let Some(vault) = &store.vault {
            vault.delete(key);
        }
        store.delete_meta(&meta_key(key))
    }

    /// The secrets belong to settings that a guest org shares with the home org.
    fn secrets_store(&self) -> &Store {
        self.app_settings.get().map_or(self, Arc::as_ref)
    }
}

fn meta_key(key: &str) -> String {
    format!("{META_PREFIX}{key}")
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use super::*;

    /// A vault in memory, shared with the test through `Arc`.
    #[derive(Default)]
    pub(crate) struct MemoryVault(pub(crate) Mutex<HashMap<String, String>>);

    /// A keyring that answers reads with nothing or an error and takes no value.
    struct RefusingVault {
        locked: bool,
    }

    impl SecretVault for RefusingVault {
        fn get(&self, _: &str) -> std::result::Result<Option<String>, String> {
            if self.locked {
                return Err("locked".to_owned());
            }
            Ok(None)
        }
        fn set(&self, _: &str, _: &str) -> bool {
            false
        }
        fn delete(&self, _: &str) {}
    }

    impl SecretVault for MemoryVault {
        fn get(&self, key: &str) -> std::result::Result<Option<String>, String> {
            Ok(self.0.lock().unwrap().get(key).cloned())
        }
        fn set(&self, key: &str, value: &str) -> bool {
            self.0
                .lock()
                .unwrap()
                .insert(key.to_owned(), value.to_owned());
            true
        }
        fn delete(&self, key: &str) {
            self.0.lock().unwrap().remove(key);
        }
    }

    #[test]
    fn without_a_vault_secrets_round_trip_through_meta() {
        let store = Store::open_in_memory().unwrap();
        store.set_secret("mcp/token", "abc").unwrap();
        assert_eq!(store.secret("mcp/token").unwrap().as_deref(), Some("abc"));
        store.delete_secret("mcp/token").unwrap();
        assert_eq!(store.secret("mcp/token").unwrap(), None);
    }

    #[test]
    fn with_a_vault_secrets_never_reach_the_database() {
        let vault = Arc::new(MemoryVault::default());
        let store = Store::open_in_memory().unwrap().with_vault(vault.clone());
        store.set_secret("mcp/token", "abc").unwrap();
        assert_eq!(store.secret("mcp/token").unwrap().as_deref(), Some("abc"));
        assert_eq!(store.meta("secret:mcp/token").unwrap(), None);
        assert_eq!(
            vault.0.lock().unwrap().get("mcp/token").map(String::as_str),
            Some("abc")
        );
        store.delete_secret("mcp/token").unwrap();
        assert!(vault.0.lock().unwrap().is_empty());
    }

    /// Regression: the cache was opened without its vault for a while, so API keys sat in `meta`.
    #[test]
    fn a_secret_left_in_the_database_moves_to_the_vault() {
        let vault = Arc::new(MemoryVault::default());
        vault.set("agents/mine/api-key", "older");
        let store = Store::open_in_memory().unwrap().with_vault(vault.clone());
        store.set_meta("secret:agents/mine/api-key", "sk").unwrap();
        for _ in 0..2 {
            let key = store.secret("agents/mine/api-key").unwrap();
            assert_eq!(key.as_deref(), Some("sk"));
        }
        assert_eq!(store.meta("secret:agents/mine/api-key").unwrap(), None);
        assert_eq!(vault.0.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_secret_the_vault_does_not_take_is_not_lost() {
        for locked in [false, true] {
            let vault = Arc::new(RefusingVault { locked });
            let store = Store::open_in_memory().unwrap().with_vault(vault);
            store.set_meta("secret:agents/mine/api-key", "sk").unwrap();
            for _ in 0..2 {
                let key = store.secret("agents/mine/api-key").unwrap();
                assert_eq!(key.as_deref(), Some("sk"));
                // Every save of the settings writes the key again.
                store.set_secret("agents/mine/api-key", "sk").unwrap();
            }
            store.set_secret("agents/mine/api-key", "new").unwrap();
            assert_eq!(store.meta("secret:agents/mine/api-key").unwrap(), None);
        }
    }

    #[test]
    fn a_guest_org_uses_the_secrets_of_the_home_org() {
        let (home_vault, guest_vault) = <(Arc<MemoryVault>, Arc<MemoryVault>)>::default();
        let home = Store::open_in_memory().unwrap();
        let home = Arc::new(home.with_vault(home_vault.clone()));
        let guest = Store::open_in_memory().unwrap();
        let guest = guest.with_vault(guest_vault.clone());
        guest.take_app_settings_from(home.clone());
        home.set_secret("agents/mine/api-key", "sk").unwrap();
        assert_eq!(
            guest.secret("agents/mine/api-key").unwrap().as_deref(),
            Some("sk")
        );
        guest.delete_secret("agents/mine/api-key").unwrap();
        assert!(home_vault.0.lock().unwrap().is_empty());
        assert!(guest_vault.0.lock().unwrap().is_empty());
    }
}
