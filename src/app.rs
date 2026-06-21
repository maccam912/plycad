#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use crate::model::AppModel;
use crate::view::{self, AppAction};

#[derive(Default)]
pub struct PlycadApp {
    model: AppModel,
    project_status: Option<String>,
    #[cfg(target_arch = "wasm32")]
    file_events: Rc<RefCell<Vec<FileEvent>>>,
}

#[cfg(target_arch = "wasm32")]
struct LoadedProject {
    model: AppModel,
    file_name: String,
}

#[cfg(target_arch = "wasm32")]
enum FileEvent {
    Loaded(Result<LoadedProject, String>),
    Saved(Result<String, String>),
}

impl PlycadApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    fn reset(&mut self) {
        self.model.reset();
        self.project_status = None;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_to_file(
        &self,
        path: impl AsRef<std::path::Path>,
    ) -> crate::project::ProjectResult<()> {
        self.model.save_to_file(path)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_from_file(
        &mut self,
        path: impl AsRef<std::path::Path>,
    ) -> crate::project::ProjectResult<()> {
        let debug = self.model.debug;
        self.model = AppModel::load_from_file(path)?;
        self.model.debug = debug;
        Ok(())
    }

    fn apply_loaded_model(&mut self, mut model: AppModel) {
        model.debug = self.model.debug;
        self.model = model;
    }

    fn run_action(&mut self, action: AppAction, ctx: &egui::Context) {
        match action {
            AppAction::New => self.reset(),
            #[cfg(not(target_arch = "wasm32"))]
            AppAction::Load => self.load_with_dialog(),
            #[cfg(target_arch = "wasm32")]
            AppAction::Load => self.load_with_dialog(ctx),
            #[cfg(not(target_arch = "wasm32"))]
            AppAction::Save => self.save_with_dialog(),
            #[cfg(target_arch = "wasm32")]
            AppAction::Save => self.save_with_dialog(ctx),
            #[cfg(not(target_arch = "wasm32"))]
            AppAction::Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn load_with_dialog(&mut self) {
        let Some(path) = project_file_dialog("Load PlyCAD project").pick_file() else {
            return;
        };

        match AppModel::load_from_file(&path) {
            Ok(model) => {
                self.apply_loaded_model(model);
                self.project_status = Some(format!("Loaded {}", project_file_name(&path)));
            }
            Err(error) => {
                self.project_status = Some(format!("Load failed: {error}"));
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn load_with_dialog(&mut self, ctx: &egui::Context) {
        let events = Rc::clone(&self.file_events);
        let ctx = ctx.clone();

        wasm_bindgen_futures::spawn_local(async move {
            let Some(handle) = project_file_dialog("Load PlyCAD project").pick_file().await else {
                return;
            };

            let file_name = handle.file_name();
            let bytes = handle.read().await;
            let result = crate::project::decode_project(&bytes)
                .map(|model| LoadedProject { model, file_name })
                .map_err(|error| error.to_string());

            events.borrow_mut().push(FileEvent::Loaded(result));
            ctx.request_repaint();
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn save_with_dialog(&mut self) {
        let Some(path) = project_file_dialog("Save PlyCAD project")
            .set_file_name("untitled.plycad")
            .save_file()
        else {
            return;
        };

        let path = path_with_default_extension(path);
        match self.model.save_to_file(&path) {
            Ok(()) => {
                self.project_status = Some(format!("Saved {}", project_file_name(&path)));
            }
            Err(error) => {
                self.project_status = Some(format!("Save failed: {error}"));
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn save_with_dialog(&mut self, ctx: &egui::Context) {
        let bytes = match crate::project::encode_project(&self.model) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.project_status = Some(format!("Save failed: {error}"));
                return;
            }
        };

        let events = Rc::clone(&self.file_events);
        let ctx = ctx.clone();

        wasm_bindgen_futures::spawn_local(async move {
            let result = async {
                let handle = project_file_dialog("Save PlyCAD project")
                    .set_file_name("untitled.plycad")
                    .save_file()
                    .await
                    .ok_or_else(|| "save canceled".to_owned())?;
                let file_name = handle.file_name();
                handle
                    .write(&bytes)
                    .await
                    .map_err(|error| error.to_string())?;
                Ok(file_name)
            }
            .await;

            events.borrow_mut().push(FileEvent::Saved(result));
            ctx.request_repaint();
        });
    }

    #[cfg(target_arch = "wasm32")]
    fn process_file_events(&mut self) {
        let events = {
            let mut events = self.file_events.borrow_mut();
            events.drain(..).collect::<Vec<_>>()
        };

        for event in events {
            match event {
                FileEvent::Loaded(Ok(loaded)) => {
                    self.apply_loaded_model(loaded.model);
                    self.project_status = Some(format!("Loaded {}", loaded.file_name));
                }
                FileEvent::Loaded(Err(error)) => {
                    self.project_status = Some(format!("Load failed: {error}"));
                }
                FileEvent::Saved(Ok(file_name)) => {
                    self.project_status = Some(format!("Saved {file_name}"));
                }
                FileEvent::Saved(Err(error)) => {
                    self.project_status = Some(format!("Save failed: {error}"));
                }
            }
        }
    }
}

impl eframe::App for PlycadApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        #[cfg(target_arch = "wasm32")]
        self.process_file_events();

        let action =
            view::show_menu_bar(ui, &mut self.model).or_else(|| view::shortcut_action(ui.ctx()));
        if let Some(action) = action {
            self.run_action(action, ui.ctx());
        }

        if self.model.debug {
            egui::Panel::bottom("debug_panel")
                .resizable(true)
                .default_size(140.0)
                .show_inside(ui, |ui| {
                    view::show_debug_panel(ui, &self.model);
                });
        }

        if let Some(status) = &self.project_status {
            egui::Panel::bottom("project_status_bar").show_inside(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(status);
                });
            });
        }

        egui::CentralPanel::default().show_inside(ui, |ui| {
            let available = ui.available_size();
            let (rect, _response) = ui.allocate_exact_size(available, egui::Sense::drag());
            view::draw_workspace(ui, rect);
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn project_file_dialog(title: &str) -> rfd::FileDialog {
    rfd::FileDialog::new()
        .set_title(title)
        .add_filter("PlyCAD project", &["plycad"])
}

#[cfg(target_arch = "wasm32")]
fn project_file_dialog(title: &str) -> rfd::AsyncFileDialog {
    rfd::AsyncFileDialog::new()
        .set_title(title)
        .add_filter("PlyCAD project", &["plycad"])
}

#[cfg(not(target_arch = "wasm32"))]
fn path_with_default_extension(mut path: std::path::PathBuf) -> std::path::PathBuf {
    if path.extension().is_none() {
        path.set_extension("plycad");
    }
    path
}

#[cfg(not(target_arch = "wasm32"))]
fn project_file_name(path: &std::path::Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("project")
        .to_owned()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::path::PathBuf;

    use proptest::prelude::*;

    use super::*;
    use crate::model::ViewMode;

    fn unique_project_path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "plycad-app-test-{}-{}.plycad",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        ))
    }

    #[test]
    fn default_app_starts_with_default_model_and_no_status() {
        let app = PlycadApp::default();

        assert_eq!(app.model, AppModel::default());
        assert_eq!(app.project_status, None);
    }

    #[test]
    fn reset_restores_model_and_clears_status() {
        let mut app = PlycadApp {
            model: AppModel {
                view: ViewMode::Export,
                debug: true,
            },
            project_status: Some("Saved design.plycad".to_owned()),
        };

        app.reset();

        assert_eq!(app.model, AppModel::default());
        assert_eq!(app.project_status, None);
    }

    #[test]
    fn apply_loaded_model_preserves_current_debug_setting() {
        let mut app = PlycadApp {
            model: AppModel {
                view: ViewMode::Sketch,
                debug: true,
            },
            project_status: None,
        };

        app.apply_loaded_model(AppModel {
            view: ViewMode::Preview,
            debug: false,
        });

        assert_eq!(app.model.view, ViewMode::Preview);
        assert!(app.model.debug);
    }

    #[test]
    fn app_file_round_trip_preserves_current_debug_setting_on_load() {
        let path = unique_project_path();
        let source = PlycadApp {
            model: AppModel {
                view: ViewMode::Mate,
                debug: true,
            },
            project_status: None,
        };
        source.save_to_file(&path).expect("save app project");

        let mut target = PlycadApp {
            model: AppModel {
                view: ViewMode::Sketch,
                debug: true,
            },
            project_status: Some("existing status".to_owned()),
        };
        target.load_from_file(&path).expect("load app project");
        let _ = std::fs::remove_file(&path);

        assert_eq!(target.model.view, ViewMode::Mate);
        assert!(target.model.debug);
        assert_eq!(target.project_status, Some("existing status".to_owned()));
    }

    #[test]
    fn load_from_file_error_leaves_model_unchanged() {
        let mut app = PlycadApp {
            model: AppModel {
                view: ViewMode::Layout,
                debug: true,
            },
            project_status: None,
        };
        let before = app.model.clone();

        let result = app.load_from_file(unique_project_path());

        assert!(result.is_err());
        assert_eq!(app.model, before);
    }

    #[test]
    fn project_file_name_uses_final_utf8_path_component() {
        let path = PathBuf::from("/tmp/example.plycad");

        assert_eq!(project_file_name(&path), "example.plycad");
    }

    #[test]
    fn project_file_name_falls_back_without_file_name() {
        assert_eq!(project_file_name(std::path::Path::new("/")), "project");
    }

    proptest! {
        #[test]
        fn default_extension_is_added_when_missing(stem in "[A-Za-z0-9_-]{1,32}") {
            let path = PathBuf::from(stem);
            let updated = path_with_default_extension(path);

            prop_assert_eq!(updated.extension().and_then(|extension| extension.to_str()), Some("plycad"));
        }

        #[test]
        fn existing_extension_is_preserved(
            stem in "[A-Za-z0-9_-]{1,32}",
            extension in "[A-Za-z0-9_-]{1,12}",
        ) {
            let path = PathBuf::from(format!("{stem}.{extension}"));
            let updated = path_with_default_extension(path.clone());

            prop_assert_eq!(updated, path);
        }
    }
}
