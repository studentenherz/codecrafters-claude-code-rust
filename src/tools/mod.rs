use std::fmt::Display;

mod bash;
mod glob;
mod read;
mod write;

pub fn get_tools() -> Vec<serde_json::Value> {
    let tools = vec![
        serde_json::from_str(include_str!("./read.json")).unwrap(),
        serde_json::from_str(include_str!("./write.json")).unwrap(),
        serde_json::from_str(include_str!("./glob.json")).unwrap(),
        serde_json::from_str(include_str!("./bash.json")).unwrap(),
    ];
    tools
}

pub struct ToolArgParsingError;

#[derive(Debug)]
pub enum ToolCallError {
    NotFound,
    JsonParseError,
    ArgParseError,
}

pub enum AsyncTool {
    Read(read::ReadTool),
    Write(write::WriteTool),
    Glob(glob::GlobTool),
    Bash(bash::BashTool),
}

impl AsyncTool {
    pub async fn call(&self) -> String {
        match self {
            Self::Read(tool) => tool.call().await,
            Self::Write(tool) => tool.call().await,
            Self::Glob(tool) => tool.call().await,
            Self::Bash(tool) => tool.call().await,
        }
    }
}

impl Display for AsyncTool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read(tool) => tool.fmt(f),
            Self::Write(tool) => tool.fmt(f),
            Self::Glob(tool) => tool.fmt(f),
            Self::Bash(tool) => tool.fmt(f),
        }
    }
}

impl From<ToolArgParsingError> for ToolCallError {
    fn from(_value: ToolArgParsingError) -> Self {
        ToolCallError::ArgParseError
    }
}

pub fn create_tool(name: &str, arguments: &str) -> Result<AsyncTool, ToolCallError> {
    let args = serde_json::from_str::<serde_json::Value>(arguments)
        .map_err(|_| ToolCallError::JsonParseError)?;

    Ok(match name {
        "Read" => AsyncTool::Read(read::ReadTool::new(args)?),
        "Write" => AsyncTool::Write(write::WriteTool::new(args)?),
        "Glob" => AsyncTool::Glob(glob::GlobTool::new(args)?),
        "Bash" => AsyncTool::Bash(bash::BashTool::new(args)?),
        _ => return Err(ToolCallError::NotFound),
    })
}
