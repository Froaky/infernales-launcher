//! Commands about the chosen offline account.

use crate::dto::AccountDto;
use crate::error::UiError;

use super::not_wired;

/// The chosen account, or `null` before the player picks a name.
#[tauri::command(rename_all = "snake_case")]
pub async fn get_account() -> Result<Option<AccountDto>, UiError> {
    not_wired(())
}

/// Chooses the offline account `name` and remembers it.
#[tauri::command(rename_all = "snake_case")]
pub async fn set_account(name: String) -> Result<AccountDto, UiError> {
    not_wired(name)
}
