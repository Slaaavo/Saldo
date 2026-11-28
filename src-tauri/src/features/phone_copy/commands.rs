use serde::Serialize;
use tauri::State;

use super::{copy_path, PhoneCopyState};
use crate::error::AppError;
use crate::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneCopyStatus {
    pub path: String,
    #[serde(flatten)]
    pub copy: PhoneCopyState,
}

#[tauri::command]
pub fn get_phone_copy_status(state: State<'_, AppState>) -> Result<PhoneCopyStatus, AppError> {
    let db_path = state
        .db_path
        .lock()
        .map_err(|e| AppError::from(e.to_string()))?
        .clone();
    let copy = state
        .phone_copy
        .lock()
        .map_err(|e| AppError::from(e.to_string()))?
        .clone();
    Ok(PhoneCopyStatus {
        path: copy_path(&db_path).to_string_lossy().into_owned(),
        copy,
    })
}
