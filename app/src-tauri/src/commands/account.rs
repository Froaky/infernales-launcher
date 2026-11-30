//! Commands about the chosen offline account.

use launcher_app::usecases::{GetAccount, SelectAccount};
use launcher_domain::account::PlayerName;
use launcher_infra::hash::RustCryptoMd5;
use tauri::State;

use crate::dto::AccountDto;
use crate::error::UiError;
use crate::state::AppState;

/// The chosen account, or `null` before the player picks a name.
// Tauri hands managed state over by value, so the lint cannot be satisfied here.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn get_account(state: State<'_, AppState>) -> Result<Option<AccountDto>, UiError> {
    let account = GetAccount::new(&state.accounts, RustCryptoMd5).execute()?;
    Ok(account.map(AccountDto::from))
}

/// Chooses the offline account `name` and remembers it.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command(rename_all = "snake_case")]
pub async fn set_account(state: State<'_, AppState>, name: String) -> Result<AccountDto, UiError> {
    let name = PlayerName::parse(&name)?;
    let account = SelectAccount::new(&state.accounts, RustCryptoMd5).execute(name)?;
    Ok(account.into())
}
