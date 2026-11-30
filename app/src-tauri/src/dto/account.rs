//! Shape of the chosen account as the UI sees it.

use launcher_domain::account::OfflineAccount;
use serde::Serialize;
use ts_rs::TS;

/// The offline account the game is launched with. No token ever crosses to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct AccountDto {
    /// Player name (3 to 16 characters: letters, digits and `_`).
    pub name: String,
    /// UUID Minecraft derives for this name offline, with dashes.
    pub uuid: String,
}

impl From<OfflineAccount> for AccountDto {
    fn from(account: OfflineAccount) -> Self {
        Self {
            name: account.name().as_str().to_owned(),
            uuid: account.uuid().to_string(),
        }
    }
}
