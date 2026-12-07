//! Where secrets are kept: the system keyring, or an in-memory store in
//! tests (which can simulate a keyring that is unavailable or that fails
//! to read while still answering "no entry" correctly).

/// A place to keep secrets by account name.
///
/// `get` tells "there is no secret" (`Ok(None)`) apart from "the store
/// could not be asked" (`Err`): only the first may ever lead to deleting
/// anything.
pub(super) trait SecretStore {
    fn get(&self, account: &str) -> Result<Option<String>, String>;
    fn set(&self, account: &str, secret: &str) -> Result<(), String>;
    fn delete(&self, account: &str) -> Result<(), String>;
    /// Whether the store worked the last time it was used (`None`: not
    /// used yet).
    fn usable(&self) -> Option<bool>;
}

/// Keyring service name of Pairee's secrets.
#[cfg(not(test))]
const SERVICE: &str = "pairee";

#[cfg(not(test))]
struct OsKeyring;

/// How the keyring answered last: 0 not asked yet, 1 it worked, 2 it failed.
#[cfg(not(test))]
static LAST_ANSWER: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

#[cfg(not(test))]
impl OsKeyring {
    fn entry(account: &str) -> Result<keyring::Entry, String> {
        keyring::Entry::new(SERVICE, account).map_err(|e| e.to_string())
    }

    /// Notes whether the keyring answered, and passes `result` on.
    fn noted<T>(result: Result<T, String>) -> Result<T, String> {
        let answer = if result.is_ok() { 1 } else { 2 };
        LAST_ANSWER.store(answer, std::sync::atomic::Ordering::Relaxed);
        result
    }
}

#[cfg(not(test))]
impl SecretStore for OsKeyring {
    fn get(&self, account: &str) -> Result<Option<String>, String> {
        Self::noted(match Self::entry(account).map(|e| e.get_password()) {
            Ok(Ok(secret)) => Ok(Some(secret)),
            Ok(Err(keyring::Error::NoEntry)) => Ok(None),
            Ok(Err(e)) => Err(e.to_string()),
            Err(e) => Err(e),
        })
    }

    fn set(&self, account: &str, secret: &str) -> Result<(), String> {
        Self::noted(
            Self::entry(account).and_then(|e| e.set_password(secret).map_err(|e| e.to_string())),
        )
    }

    fn delete(&self, account: &str) -> Result<(), String> {
        Self::noted(match Self::entry(account).map(|e| e.delete_credential()) {
            Ok(Ok(()) | Err(keyring::Error::NoEntry)) => Ok(()),
            Ok(Err(e)) => Err(e.to_string()),
            Err(e) => Err(e),
        })
    }

    fn usable(&self) -> Option<bool> {
        match LAST_ANSWER.load(std::sync::atomic::Ordering::Relaxed) {
            1 => Some(true),
            2 => Some(false),
            _ => None,
        }
    }
}

#[cfg(not(test))]
pub(super) fn store() -> &'static dyn SecretStore {
    &OsKeyring
}

#[cfg(test)]
pub(super) fn store() -> &'static dyn SecretStore {
    &test_store::Memory
}

#[cfg(test)]
pub(crate) mod test_store {
    //! Per-thread in-memory keyring for tests.
    use super::SecretStore;
    use std::cell::RefCell;
    use std::collections::HashMap;

    thread_local! {
        static SECRETS: RefCell<HashMap<String, String>> = RefCell::default();
        static AVAILABLE: RefCell<bool> = const { RefCell::new(true) };
        static READS_FAIL: RefCell<bool> = const { RefCell::new(false) };
    }

    pub struct Memory;

    fn check() -> Result<(), String> {
        if AVAILABLE.with(|a| *a.borrow()) {
            Ok(())
        } else {
            Err("no keyring".into())
        }
    }

    impl SecretStore for Memory {
        fn get(&self, account: &str) -> Result<Option<String>, String> {
            check()?;
            if READS_FAIL.with(|f| *f.borrow()) {
                return Err("keyring locked".into());
            }
            Ok(SECRETS.with(|s| s.borrow().get(account).cloned()))
        }
        fn set(&self, account: &str, secret: &str) -> Result<(), String> {
            check()?;
            SECRETS.with(|s| s.borrow_mut().insert(account.into(), secret.into()));
            Ok(())
        }
        fn delete(&self, account: &str) -> Result<(), String> {
            check()?;
            SECRETS.with(|s| s.borrow_mut().remove(account));
            Ok(())
        }
        fn usable(&self) -> Option<bool> {
            Some(AVAILABLE.with(|a| *a.borrow()))
        }
    }

    /// `false`: every call fails (no keyring at all).
    pub fn set_available(available: bool) {
        AVAILABLE.with(|a| *a.borrow_mut() = available);
    }

    /// `true`: reads fail (a transient error) while writes still work.
    pub fn set_reads_fail(fail: bool) {
        READS_FAIL.with(|f| *f.borrow_mut() = fail);
    }

    pub fn secret(account: &str) -> Option<String> {
        SECRETS.with(|s| s.borrow().get(account).cloned())
    }

    pub fn put(account: &str, secret: &str) {
        SECRETS.with(|s| s.borrow_mut().insert(account.into(), secret.into()));
    }
}
