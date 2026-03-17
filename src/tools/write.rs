use tokio::fs::File;
use tokio::io::AsyncWriteExt;

use super::tool::{AsyncTool, ToolArgParsingError};

pub struct Args {
    file_path: String,
    content: String,
}

impl TryFrom<serde_json::Value> for Args {
    type Error = ToolArgParsingError;
    fn try_from(value: serde_json::Value) -> Result<Self, Self::Error> {
        let file_path = value["file_path"]
            .as_str()
            .ok_or(ToolArgParsingError {})?
            .to_string();

        let content = value["content"]
            .as_str()
            .ok_or(ToolArgParsingError {})?
            .to_string();

        Ok(Self { file_path, content })
    }
}

pub struct WriteTool;

impl AsyncTool for WriteTool {
    type Args = Args;

    async fn call(
        args: impl TryInto<Self::Args, Error = ToolArgParsingError>,
    ) -> Result<String, ToolArgParsingError> {
        let args = args.try_into()?;

        if let Ok(mut file) = File::create(args.file_path).await {
            let _ = file.write(args.content.as_bytes()).await;
        }

        Ok(args.content)
    }
}
