use serde::Deserialize;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::plugin::{PluginHandle, TauriPlugin};
use tauri::{Manager, Runtime, State, Wry};

use super::{adopt, newest_kept, open_kept, remove_other_copies, shown, GlanceState, Problem};
use crate::error::AppError;
use crate::AppState;

pub struct Glance {
    state: Mutex<GlanceState>,
    dir: PathBuf,
}

pub struct PhoneFile<R: Runtime>(PluginHandle<R>);

#[derive(Debug, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase")]
enum FileReply {
    Cancelled,
    NoFolder,
    NoAccess,
    Missing,
    Unchanged,
    Copied { path: PathBuf },
}

pub fn run(context: tauri::Context<Wry>) {
    tauri::Builder::default()
        .plugin(phone_file_plugin())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let kept = newest_kept(&dir).and_then(|path| Some((open_kept(&path).ok()?, path)));
            let (conn, path, state) = match kept {
                Some((conn, path)) => {
                    let state = GlanceState {
                        shown: Some(shown(&conn)),
                        problem: None,
                    };
                    (conn, path, state)
                }
                None => (
                    crate::db::initialize_in_memory().map_err(|e| e.message)?,
                    dir.clone(),
                    GlanceState::default(),
                ),
            };
            app.manage(AppState::new(conn, dir.clone(), path, false));
            app.manage(Glance {
                state: Mutex::new(state),
                dir,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_glance_state,
            pick_phone_copy,
            refresh_phone_copy,
            crate::features::get_accounts_snapshot,
            crate::features::list_persons,
            crate::features::get_consolidation_currency,
        ])
        .run(context)
        .expect("error while running tauri application");
}

fn phone_file_plugin<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::new("phone-file")
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            app.manage(PhoneFile(api.register_android_plugin(
                "com.teamsumbal.saldo",
                "PhoneFilePlugin",
            )?));
            #[cfg(not(target_os = "android"))]
            let _ = (app, api);
            Ok(())
        })
        .build()
}

#[tauri::command]
pub fn get_glance_state(glance: State<'_, Glance>) -> Result<GlanceState, AppError> {
    Ok(lock(&glance)?.clone())
}

#[tauri::command]
pub async fn pick_phone_copy(
    files: State<'_, PhoneFile<Wry>>,
    app_state: State<'_, AppState>,
    glance: State<'_, Glance>,
) -> Result<GlanceState, AppError> {
    let reply = ask(&files, "pick").await?;
    apply(reply, &app_state, &glance)
}

#[tauri::command]
pub async fn refresh_phone_copy(
    files: State<'_, PhoneFile<Wry>>,
    app_state: State<'_, AppState>,
    glance: State<'_, Glance>,
) -> Result<GlanceState, AppError> {
    let reply = ask(&files, "refresh").await?;
    apply(reply, &app_state, &glance)
}

async fn ask(files: &PhoneFile<Wry>, command: &'static str) -> Result<FileReply, AppError> {
    let handle = files.0.clone();
    tauri::async_runtime::spawn_blocking(move || handle.run_mobile_plugin::<FileReply>(command, ()))
        .await
        .map_err(|e| AppError::from(e.to_string()))?
        .map_err(|e| AppError::from(e.to_string()))
}

fn apply(reply: FileReply, app_state: &AppState, glance: &Glance) -> Result<GlanceState, AppError> {
    let mut state = lock(glance)?;
    match reply {
        FileReply::Cancelled | FileReply::Unchanged => {}
        FileReply::NoFolder if state.shown.is_some() => state.problem = Some(Problem::NoAccess),
        FileReply::NoFolder => {}
        FileReply::NoAccess => state.problem = Some(Problem::NoAccess),
        FileReply::Missing => state.problem = Some(Problem::NoCopyInFolder),
        FileReply::Copied { path } => match adopt(&path, &glance.dir) {
            Ok((conn, kept)) => {
                let shown_now = shown(&conn);
                drop(app_state.replace_conn(conn)?);
                *app_state
                    .db_path
                    .lock()
                    .map_err(|e| AppError::from(e.to_string()))? = kept.clone();
                remove_other_copies(&glance.dir, &kept);
                *state = GlanceState {
                    shown: Some(shown_now),
                    problem: None,
                };
            }
            Err(problem) => state.problem = Some(problem),
        },
    }
    Ok(state.clone())
}

fn lock(glance: &Glance) -> Result<std::sync::MutexGuard<'_, GlanceState>, AppError> {
    glance
        .state
        .lock()
        .map_err(|e| AppError::from(e.to_string()))
}
