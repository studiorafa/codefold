use std::collections::BTreeMap;
use std::env;
use std::sync::{Arc, Mutex};

#[cfg(feature = "native-keyring")]
use keyring_core::{Entry, Error as KeyringError};

use super::config::{AiProvider, KeySource};
use crate::error::AiError;

pub const KEYRING_SERVICE: &str = "codefold";

#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl ApiKey {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

pub trait CredentialStore {
    fn get(&self, provider: AiProvider) -> Result<Option<ApiKey>, AiError>;
    fn set(&self, provider: AiProvider, key: ApiKey) -> Result<(), AiError>;
    fn delete(&self, provider: AiProvider) -> Result<(), AiError>;
}

#[derive(Clone, Debug, Default)]
pub struct KeyringCredentialStore;

#[cfg(feature = "native-keyring")]
impl CredentialStore for KeyringCredentialStore {
    fn get(&self, provider: AiProvider) -> Result<Option<ApiKey>, AiError> {
        match entry(provider)?.get_password() {
            Ok(secret) => Ok(Some(ApiKey::new(secret))),
            Err(error) if is_missing_keyring_entry(&error) => Ok(None),
            Err(error) => Err(AiError::CredentialStore {
                message: error.to_string(),
            }),
        }
    }

    fn set(&self, provider: AiProvider, key: ApiKey) -> Result<(), AiError> {
        entry(provider)?
            .set_password(key.expose())
            .map_err(|error| AiError::CredentialStore {
                message: error.to_string(),
            })
    }

    fn delete(&self, provider: AiProvider) -> Result<(), AiError> {
        match entry(provider)?.delete_credential() {
            Ok(()) => Ok(()),
            Err(error) if is_missing_keyring_entry(&error) => Ok(()),
            Err(error) => Err(AiError::CredentialStore {
                message: error.to_string(),
            }),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MemoryCredentialStore {
    keys: Arc<Mutex<BTreeMap<String, String>>>,
}

impl CredentialStore for MemoryCredentialStore {
    fn get(&self, provider: AiProvider) -> Result<Option<ApiKey>, AiError> {
        let keys = self.keys.lock().map_err(|error| AiError::CredentialStore {
            message: error.to_string(),
        })?;
        Ok(keys.get(provider.as_str()).cloned().map(ApiKey::new))
    }

    fn set(&self, provider: AiProvider, key: ApiKey) -> Result<(), AiError> {
        let mut keys = self.keys.lock().map_err(|error| AiError::CredentialStore {
            message: error.to_string(),
        })?;
        keys.insert(provider.as_str().to_owned(), key.expose().to_owned());
        Ok(())
    }

    fn delete(&self, provider: AiProvider) -> Result<(), AiError> {
        let mut keys = self.keys.lock().map_err(|error| AiError::CredentialStore {
            message: error.to_string(),
        })?;
        keys.remove(provider.as_str());
        Ok(())
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct ResolvedCredential {
    pub key: ApiKey,
    pub source: KeySource,
}

pub fn resolve_credential(
    provider: AiProvider,
    store: &dyn CredentialStore,
) -> Result<ResolvedCredential, AiError> {
    if provider == AiProvider::Mock {
        return Ok(ResolvedCredential {
            key: ApiKey::new("mock"),
            source: KeySource::Mock,
        });
    }

    let env_var = provider.env_key();
    if let Ok(value) = env::var(env_var) {
        if !value.trim().is_empty() {
            return Ok(ResolvedCredential {
                key: ApiKey::new(value),
                source: KeySource::Environment,
            });
        }
    }

    if let Some(key) = store.get(provider)? {
        return Ok(ResolvedCredential {
            key,
            source: KeySource::Keychain,
        });
    }

    Err(AiError::MissingApiKey {
        provider: provider.title().to_owned(),
        env_var: env_var.to_owned(),
    })
}

pub fn credential_status(
    provider: AiProvider,
    store: &dyn CredentialStore,
) -> Result<KeySource, AiError> {
    match resolve_credential(provider, store) {
        Ok(resolved) => Ok(resolved.source),
        Err(AiError::MissingApiKey { .. }) => Ok(KeySource::None),
        Err(error) => Err(error),
    }
}

#[cfg(feature = "native-keyring")]
fn entry(provider: AiProvider) -> Result<Entry, AiError> {
    ensure_native_store()?;
    Entry::new(KEYRING_SERVICE, provider.as_str()).map_err(|error| AiError::CredentialStore {
        message: error.to_string(),
    })
}

#[cfg(feature = "native-keyring")]
fn ensure_native_store() -> Result<(), AiError> {
    use std::sync::OnceLock;

    static STORE_INIT: OnceLock<Result<(), String>> = OnceLock::new();
    STORE_INIT
        .get_or_init(|| keyring::use_native_store(false).map_err(|error| error.to_string()))
        .clone()
        .map_err(|message| AiError::CredentialStore { message })
}

#[cfg(feature = "native-keyring")]
fn is_missing_keyring_entry(error: &KeyringError) -> bool {
    matches!(error, KeyringError::NoEntry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_store_round_trips_without_printing_key() {
        let store = MemoryCredentialStore::default();
        store
            .set(AiProvider::Gemini, ApiKey::new("secret-value"))
            .unwrap();

        let key = store.get(AiProvider::Gemini).unwrap().unwrap();

        assert_eq!(key.expose(), "secret-value");
    }

    #[test]
    fn memory_store_delete_removes_key() {
        let store = MemoryCredentialStore::default();
        store
            .set(AiProvider::Gemini, ApiKey::new("secret"))
            .unwrap();
        store.delete(AiProvider::Gemini).unwrap();

        assert!(store.get(AiProvider::Gemini).unwrap().is_none());
    }
}
