use std::path::{Component, Path};
use std::sync::Mutex;

use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::error::AppError;

#[derive(Default)]
pub struct RepositoryWatchState {
    watcher: Mutex<Option<RecommendedWatcher>>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct RepositoryChangedPayload {
    repository_path: String,
}

impl RepositoryWatchState {
    pub fn watch(&self, repository_path: &str, app: AppHandle) -> Result<(), AppError> {
        let repository = Path::new(repository_path).canonicalize()?;
        let display_path = repository.display().to_string();
        let watched_root = repository.clone();
        let mut watcher =
            notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
                let Ok(event) = result else { return };
                let relevant = event.paths.iter().any(|path| {
                    path.strip_prefix(&watched_root)
                        .ok()
                        .is_some_and(|relative| !relative.components().any(is_git_component))
                });
                if relevant {
                    let _ = app.emit(
                        "repository-changed",
                        RepositoryChangedPayload {
                            repository_path: display_path.clone(),
                        },
                    );
                }
            })
            .map_err(|error| AppError::Watch(error.to_string()))?;
        watcher
            .watch(&repository, RecursiveMode::Recursive)
            .map_err(|error| AppError::Watch(error.to_string()))?;
        *self
            .watcher
            .lock()
            .map_err(|_| AppError::Watch("watcher lock poisoned".to_owned()))? = Some(watcher);
        Ok(())
    }
}

fn is_git_component(component: Component<'_>) -> bool {
    component.as_os_str().eq_ignore_ascii_case(".git")
}
