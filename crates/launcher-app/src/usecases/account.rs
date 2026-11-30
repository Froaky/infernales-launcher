//! Use cases of the chosen offline account.

use launcher_domain::account::{OfflineAccount, PlayerName};

use crate::accounts::offline_account;
use crate::ports::{AccountStore, AccountStoreError, Md5Hasher};

/// Reads the chosen offline account.
pub struct GetAccount<S, H> {
    store: S,
    hasher: H,
}

impl<S: AccountStore, H: Md5Hasher> GetAccount<S, H> {
    /// The use case over `store`, deriving UUIDs with `hasher`.
    #[must_use]
    pub fn new(store: S, hasher: H) -> Self {
        Self { store, hasher }
    }

    /// The chosen account, or `None` before the player chooses a name.
    ///
    /// # Errors
    /// Returns the reason the stored account cannot be read.
    pub fn execute(&self) -> Result<Option<OfflineAccount>, AccountStoreError> {
        Ok(self
            .store
            .load()?
            .map(|name| offline_account(name, &self.hasher)))
    }
}

/// Chooses the offline account to play with, and remembers it.
pub struct SelectAccount<S, H> {
    store: S,
    hasher: H,
}

impl<S: AccountStore, H: Md5Hasher> SelectAccount<S, H> {
    /// The use case over `store`, deriving UUIDs with `hasher`.
    #[must_use]
    pub fn new(store: S, hasher: H) -> Self {
        Self { store, hasher }
    }

    /// Remembers `name` and returns its account.
    ///
    /// # Errors
    /// Returns the reason it cannot be stored.
    pub fn execute(&self, name: PlayerName) -> Result<OfflineAccount, AccountStoreError> {
        self.store.save(&name)?;
        Ok(offline_account(name, &self.hasher))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::InMemoryAccountStore;
    use crate::testing::store_contract::Damage;

    /// A digest that only depends on the length of the input, enough to tell names apart.
    struct LengthMd5;

    impl Md5Hasher for LengthMd5 {
        fn md5(&self, bytes: &[u8]) -> [u8; 16] {
            [u8::try_from(bytes.len()).unwrap(); 16]
        }
    }

    #[test]
    fn has_no_account_before_one_is_chosen() {
        let store = InMemoryAccountStore::new();
        assert_eq!(GetAccount::new(&store, LengthMd5).execute(), Ok(None));
    }

    #[test]
    fn remembers_the_chosen_account_and_derives_its_uuid() {
        let store = InMemoryAccountStore::new();
        let name = PlayerName::parse("Steve").unwrap();

        let chosen = SelectAccount::new(&store, LengthMd5)
            .execute(name.clone())
            .unwrap();
        let read = GetAccount::new(&store, LengthMd5).execute().unwrap();

        assert_eq!(chosen.name(), &name);
        assert_eq!(read, Some(chosen));
    }

    #[test]
    fn reports_a_damaged_account_file() {
        let store = InMemoryAccountStore::new();
        store.plant(Damage::Corrupt);

        assert_eq!(
            GetAccount::new(&store, LengthMd5).execute(),
            Err(AccountStoreError::Corrupt)
        );
    }
}
