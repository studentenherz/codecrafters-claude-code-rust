use super::tool::{AsyncTool, ToolArgParsingError};
use glob::glob;

pub struct Args {
    pattern: String,
}

impl TryFrom<serde_json::Value> for Args {
    type Error = ToolArgParsingError;
    fn try_from(value: serde_json::Value) -> Result<Self, Self::Error> {
        let pattern = value["pattern"]
            .as_str()
            .ok_or(ToolArgParsingError {})?
            .to_string();
        Ok(Self { pattern })
    }
}

pub struct GlobTool;

impl AsyncTool for GlobTool {
    type Args = Args;

    async fn call(
        args: impl TryInto<Self::Args, Error = ToolArgParsingError>,
    ) -> Result<String, ToolArgParsingError> {
        let args = args.try_into()?;
        // Collect matches as strings
        let mut matches: Vec<String> = Vec::new();
        for entry in glob(&args.pattern).map_err(|_| ToolArgParsingError {})? {
            match entry {
                Ok(path) => {
                    // Convert to string path
                    if let Some(path_str) = path.to_str() {
                        matches.push(path_str.to_string());
                    }
                }
                Err(_) => (),
            }
        }
        // Join with newline
        Ok(matches.join("\n"))
    }
}
