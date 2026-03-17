use tokio::fs::File;
use tokio::io::AsyncReadExt;

use super::tool::{AsyncTool, ToolArgParsingError};

pub struct Args {
    file_path: String,
}

impl TryFrom<serde_json::Value> for Args {
    type Error = ToolArgParsingError;
    fn try_from(value: serde_json::Value) -> Result<Self, Self::Error> {
        let file_path = value["file_path"]
            .as_str()
            .ok_or(ToolArgParsingError {})?
            .to_string();

        Ok(Self { file_path })
    }
}

pub struct ReadTool;

impl AsyncTool for ReadTool {
    type Args = Args;

    async fn call(
        args: impl TryInto<Self::Args, Error = ToolArgParsingError>,
    ) -> Result<(), ToolArgParsingError> {
        let args = args.try_into()?;
        if let Ok(mut file) = File::open(args.file_path).await {
            let mut content = String::new();
            let _ = file.read_to_string(&mut content).await;
            println!("{}", content)
        }

        Ok(())
    }
}
