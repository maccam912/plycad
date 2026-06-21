use std::error::Error;
use std::fmt;

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

use crate::model::AppModel;

pub type ProjectResult<T> = Result<T, ProjectError>;

#[derive(Debug)]
pub enum ProjectError {
    Io(std::io::Error),
    Json(serde_json::Error),
}

impl fmt::Display for ProjectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "project file IO failed: {error}"),
            Self::Json(error) => write!(f, "project JSON serialization failed: {error}"),
        }
    }
}

impl Error for ProjectError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
        }
    }
}

impl From<std::io::Error> for ProjectError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for ProjectError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

pub fn encode_project(model: &AppModel) -> ProjectResult<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    serde_json::to_writer(&mut encoder, model)?;
    Ok(encoder.finish()?)
}

pub fn decode_project(bytes: &[u8]) -> ProjectResult<AppModel> {
    let decoder = GzDecoder::new(bytes);
    Ok(serde_json::from_reader(decoder)?)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_project_file(model: &AppModel, path: impl AsRef<std::path::Path>) -> ProjectResult<()> {
    let file = std::fs::File::create(path)?;
    let writer = std::io::BufWriter::new(file);
    let mut encoder = GzEncoder::new(writer, Compression::fast());
    serde_json::to_writer(&mut encoder, model)?;
    encoder.finish()?;
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_project_file(path: impl AsRef<std::path::Path>) -> ProjectResult<AppModel> {
    let file = std::fs::File::open(path)?;
    let reader = std::io::BufReader::new(file);
    let decoder = GzDecoder::new(reader);
    Ok(serde_json::from_reader(decoder)?)
}

#[cfg(test)]
mod tests {
    use std::error::Error as _;
    use std::io::Read;

    use proptest::prelude::*;

    use super::*;
    use crate::model::ViewMode;

    fn view_mode_strategy() -> impl Strategy<Value = ViewMode> {
        prop::sample::select(&ViewMode::ALL)
    }

    fn app_model_strategy() -> impl Strategy<Value = AppModel> {
        (view_mode_strategy(), any::<bool>()).prop_map(|(view, debug)| AppModel { view, debug })
    }

    #[test]
    fn io_project_error_reports_display_message_and_source() {
        let error = ProjectError::from(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "missing project",
        ));

        assert_eq!(error.to_string(), "project file IO failed: missing project");
        assert!(error.source().is_some());
    }

    #[test]
    fn json_project_error_reports_display_message_and_source() {
        let error = ProjectError::from(
            serde_json::from_str::<AppModel>("not json").expect_err("invalid json"),
        );

        assert!(
            error
                .to_string()
                .starts_with("project JSON serialization failed:")
        );
        assert!(error.source().is_some());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn load_missing_project_file_returns_io_error() {
        let path = std::env::temp_dir().join(format!(
            "plycad-missing-project-{}-{}.plycad",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        ));

        let error = load_project_file(path).expect_err("missing project should fail");

        assert!(matches!(error, ProjectError::Io(_)));
    }

    proptest! {
        #[test]
        fn project_round_trip_persists_view_and_omits_debug(model in app_model_strategy()) {
            let bytes = encode_project(&model).expect("encode project");

            let mut json = String::new();
            GzDecoder::new(bytes.as_slice())
                .read_to_string(&mut json)
                .expect("decompress project");

            let expected_view = format!("\"view\":\"{}\"", model.view.label());
            prop_assert_eq!(json.contains(&expected_view), true);
            prop_assert!(!json.contains("debug"));

            let loaded = decode_project(&bytes).expect("decode project");
            prop_assert_eq!(loaded.view, model.view);
            prop_assert!(!loaded.debug);
        }

        #[test]
        fn decode_rejects_non_gzip_project_bytes(
            first in prop_oneof![0u8..=0x1e, 0x20u8..=u8::MAX],
            rest in prop::collection::vec(any::<u8>(), 0..128),
        ) {
            let mut bytes = Vec::with_capacity(rest.len() + 1);
            bytes.push(first);
            bytes.extend(rest);

            prop_assert!(decode_project(&bytes).is_err());
        }

        #[cfg(not(target_arch = "wasm32"))]
        #[test]
        fn project_file_round_trip(model in app_model_strategy()) {
            let path = std::env::temp_dir().join(format!(
                "plycad-project-{}-{}.plycad",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .expect("system clock")
                    .as_nanos()
            ));

            save_project_file(&model, &path).expect("save project file");
            let loaded = load_project_file(&path).expect("load project file");
            let _ = std::fs::remove_file(&path);

            prop_assert_eq!(loaded.view, model.view);
            prop_assert!(!loaded.debug);
        }
    }
}
