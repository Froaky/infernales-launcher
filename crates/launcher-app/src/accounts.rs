//! Accounts the game can be launched with.

use launcher_domain::account::{OfflineAccount, PlayerName};

use crate::ports::Md5Hasher;

/// The offline account of `name`, with the UUID Minecraft derives for it.
#[must_use]
pub fn offline_account(name: PlayerName, hasher: &impl Md5Hasher) -> OfflineAccount {
    let digest = hasher.md5(OfflineAccount::digest_input(&name).as_bytes());
    OfflineAccount::from_digest(name, digest)
}
