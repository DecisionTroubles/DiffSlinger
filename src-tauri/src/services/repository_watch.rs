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
    paths: Option<Vec<String>>,
}

impl RepositoryWatchState {
    pub fn watch(&self, repository_path: &str, app: AppHandle) -> Result<(), AppError> {
        let repository = Path::new(repository_path).canonicalize()?;
        let display_path = repository_path.to_owned();
        let watched_root = repository.clone();
        let mut watcher =
            notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
                let Ok(event) = result else { return };
                if matches!(event.kind, notify::EventKind::Access(_)) && !event.need_rescan() {
                    return;
                }
                let mut rescan = event.need_rescan() || event.paths.is_empty();
                let mut paths = Vec::new();
                for path in &event.paths {
                    let Ok(relative) = path.strip_prefix(&watched_root) else {
                        rescan = true;
                        continue;
                    };
                    if relative.components().any(is_git_component) {
                        continue;
                    }
                    if relative.as_os_str().is_empty()
                        || relative.ends_with(".gitignore")
                        || relative.ends_with(".gitattributes")
                    {
                        rescan = true;
                    } else if let Some(name) = relative.to_str() {
                        paths.push(if cfg!(windows) {
                            name.replace('\\', "/")
                        } else {
                            name.to_owned()
                        });
                    } else {
                        rescan = true;
                    }
                }
                if rescan || !paths.is_empty() {
                    let _ = app.emit(
                        "repository-changed",
                        RepositoryChangedPayload {
                            repository_path: display_path.clone(),
                            paths: (!rescan).then_some(paths),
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
