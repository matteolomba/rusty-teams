//! API keys that this fork kept under its own keyring names, up to 0.10.1, move once to the
//! place upstream uses (ADR 0128). Without this the user would have to type them again.

use gpui_kit::Context;

use super::super::provider_keys;
use super::{AgentRuns, run_store};
use crate::runtime;

/// Set when nothing is left to move.
const DONE_KEY: &str = "agents.fork_keys_moved";

struct Candidate {
    agent_id: String,
    /// The plain copy the 0.10.1 pre-release wrote to the database when it had no keyring. It
    /// is newer than a value in the keyring.
    plain: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct Moved {
    agent_id: String,
    key_id: String,
}

/// The keyring user of the fork: the database file, then the secret's name.
fn keyring_user(agent_id: &str) -> String {
    format!("cache.sqlite3/agents/{agent_id}/api-key")
}

fn meta_key(agent_id: &str) -> String {
    format!("secret:agents/{agent_id}/api-key")
}

/// Saves every key that is found under a new id. The flag is false when one could not be read
/// or saved: the next start tries again.
fn move_candidates(
    candidates: Vec<Candidate>,
    read: impl Fn(&str) -> Result<Option<String>, String>,
    save: impl Fn(&str, &str) -> Result<(), String>,
) -> (Vec<Moved>, bool) {
    let mut moved = Vec::new();
    let mut complete = true;
    for Candidate { agent_id, plain } in candidates {
        let found = match plain {
            Some(key) => Ok(Some(key)),
            None => read(&keyring_user(&agent_id)),
        };
        let saved = found.and_then(|key| match key.filter(|key| !key.is_empty()) {
            Some(key) => {
                let key_id = uuid::Uuid::new_v4().to_string();
                save(&key_id, &key).map(|()| Some(key_id))
            }
            None => Ok(None),
        });
        match saved {
            Ok(Some(key_id)) => moved.push(Moved { agent_id, key_id }),
            Ok(None) => {}
            Err(error) => {
                log::warn!("an API key saved by an earlier version was not moved: {error}");
                complete = false;
            }
        }
    }
    (moved, complete)
}

mod fork_keyring {
    use store::{KeyringError, keyring_entry, keyring_lock};

    const SERVICE: &str = "rusty-teams";

    pub fn read(user: &str) -> Result<Option<String>, String> {
        let _turn = keyring_lock();
        match keyring_entry(SERVICE, user).and_then(|entry| entry.get_password()) {
            Ok(key) => Ok(Some(key)),
            Err(KeyringError::NoEntry) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    pub fn delete(user: &str) {
        let _turn = keyring_lock();
        match keyring_entry(SERVICE, user).and_then(|entry| entry.delete_credential()) {
            Ok(()) | Err(KeyringError::NoEntry) => {}
            Err(error) => log::warn!("an old API key stays in the keyring: {error}"),
        }
    }
}

impl AgentRuns {
    pub(super) fn move_fork_keys(&mut self, cx: &mut Context<Self>) {
        // Tests have no keys of the fork, and the thread would wake their scheduler.
        if cfg!(any(test, feature = "test-support")) {
            return;
        }
        let app = self.app.read(cx);
        if app.mode.demo || app.store.meta(DONE_KEY).ok().flatten().is_some() {
            return;
        }
        let candidates: Vec<Candidate> = self
            .settings
            .agents
            .iter()
            .filter(|agent| {
                !agent.is_command() && agent.api_key().is_empty() && agent.key_id.is_empty()
            })
            .map(|agent| Candidate {
                agent_id: agent.id.clone(),
                plain: app.store.meta(&meta_key(&agent.id)).ok().flatten(),
            })
            .collect();
        cx.spawn(async move |this, cx| {
            // The keyring may wait for its password.
            let result = runtime::spawn(async move {
                tokio::task::spawn_blocking(move || {
                    move_candidates(candidates, fork_keyring::read, provider_keys::save)
                })
                .await
                .ok()
            })
            .await
            .ok()
            .flatten();
            if let Some((moved, complete)) = result {
                let _ = this.update(cx, |runs, cx| runs.take_fork_keys(moved, complete, cx));
            }
        })
        .detach();
    }

    fn take_fork_keys(&mut self, moved: Vec<Moved>, complete: bool, cx: &mut Context<Self>) {
        let mut taken = Vec::new();
        for Moved { agent_id, key_id } in moved {
            let mut agents = self.settings.agents.iter_mut();
            // A key typed in the meantime goes first.
            let agent = agents.find(|agent| {
                agent.id == agent_id && agent.api_key().is_empty() && agent.key_id.is_empty()
            });
            if let Some(agent) = agent {
                agent.key_id = key_id;
                taken.push(agent_id);
            }
        }
        if !taken.is_empty() {
            self.save_settings(cx);
        }
        let store = self.app.read(cx).store.clone();
        // The old copies go only when the new id is really in the database.
        let saved = run_store::load_settings(&store);
        taken.retain(|agent_id| {
            let mut agents = saved.agents.iter();
            agents.any(|agent| &agent.id == agent_id && !agent.key_id.is_empty())
        });
        for agent_id in &taken {
            let key = meta_key(agent_id);
            // Overwritten first, so the key does not stay in the freed pages of the file.
            if store.meta(&key).ok().flatten().is_some() {
                let _ = store.replace_secret_meta(&key, "");
                let _ = store.delete_meta(&key);
            }
        }
        if complete {
            let _ = store.set_meta(DONE_KEY, "1");
        }
        if !taken.is_empty() {
            runtime::handle().spawn_blocking(move || {
                for agent_id in taken {
                    fork_keyring::delete(&keyring_user(&agent_id));
                }
            });
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    fn candidate(agent_id: &str, plain: Option<&str>) -> Candidate {
        Candidate {
            agent_id: agent_id.to_owned(),
            plain: plain.map(str::to_owned),
        }
    }

    #[test]
    fn keys_of_the_fork_move_and_the_plain_copy_wins() {
        let saved = RefCell::new(Vec::new());
        let (moved, complete) =
            move_candidates(
                vec![
                    candidate("vault", None),
                    candidate("plain", Some("newer")),
                    candidate("none", None),
                ],
                |user| {
                    Ok((user != "cache.sqlite3/agents/none/api-key")
                        .then(|| "from-keyring".to_owned()))
                },
                |_, key| {
                    saved.borrow_mut().push(key.to_owned());
                    Ok(())
                },
            );
        assert!(complete);
        let agents: Vec<&str> = moved.iter().map(|moved| moved.agent_id.as_str()).collect();
        assert_eq!(agents, ["vault", "plain"]);
        assert_ne!(moved[0].key_id, moved[1].key_id);
        assert_eq!(*saved.borrow(), ["from-keyring", "newer"]);
    }

    #[test]
    fn a_keyring_that_refuses_leaves_the_key_for_the_next_start() {
        let (moved, complete) = move_candidates(
            vec![candidate("locked", None)],
            |_| Err("locked".to_owned()),
            |_, _| Ok(()),
        );
        assert_eq!((moved, complete), (Vec::new(), false));
        let (moved, complete) = move_candidates(
            vec![candidate("plain", Some("key"))],
            |_| Ok(None),
            |_, _| Err("no keyring".to_owned()),
        );
        assert_eq!((moved, complete), (Vec::new(), false));
    }
}
