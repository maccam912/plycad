use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppModel {
    pub(crate) view: ViewMode,
    #[serde(skip)]
    pub(crate) debug: bool,
}

impl AppModel {
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_to_file(
        &self,
        path: impl AsRef<std::path::Path>,
    ) -> crate::project::ProjectResult<()> {
        crate::project::save_project_file(self, path)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_from_file(
        path: impl AsRef<std::path::Path>,
    ) -> crate::project::ProjectResult<Self> {
        crate::project::load_project_file(path)
    }
}

impl Default for AppModel {
    fn default() -> Self {
        Self {
            view: ViewMode::Sketch,
            debug: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewMode {
    Sketch,
    Layout,
    Mate,
    Preview,
    Export,
}

impl ViewMode {
    pub(crate) const ALL: [Self; 5] = [
        Self::Sketch,
        Self::Layout,
        Self::Mate,
        Self::Preview,
        Self::Export,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Sketch => "Sketch",
            Self::Layout => "Layout",
            Self::Mate => "Mate",
            Self::Preview => "Preview",
            Self::Export => "Export",
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[cfg(not(target_arch = "wasm32"))]
    fn unique_project_path() -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "plycad-model-test-{}-{}.plycad",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        ))
    }

    fn view_mode_strategy() -> impl Strategy<Value = ViewMode> {
        prop::sample::select(&ViewMode::ALL)
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn model_file_round_trip_uses_project_persistence() {
        let path = unique_project_path();
        let model = AppModel {
            view: ViewMode::Preview,
            debug: true,
        };

        model.save_to_file(&path).expect("save model");
        let loaded = AppModel::load_from_file(&path).expect("load model");
        let _ = std::fs::remove_file(&path);

        assert_eq!(loaded.view, ViewMode::Preview);
        assert!(!loaded.debug);
    }

    proptest! {
        #[test]
        fn reset_restores_the_default_model(view in view_mode_strategy(), debug in any::<bool>()) {
            let mut model = AppModel { view, debug };

            model.reset();

            prop_assert_eq!(model, AppModel::default());
        }

        #[test]
        fn view_mode_serializes_to_its_label(view in view_mode_strategy()) {
            let serialized = serde_json::to_string(&view).expect("serialize view mode");

            prop_assert_eq!(serialized, format!("\"{}\"", view.label()));
        }
    }
}
