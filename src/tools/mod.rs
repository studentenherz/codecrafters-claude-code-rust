use tool::AsyncTool;

mod glob;
mod read;
mod tool;
mod write;

pub fn get_tools() -> Vec<serde_json::Value> {
    let tools = vec![
        serde_json::from_str(include_str!("./read.json")).unwrap(),
        serde_json::from_str(include_str!("./write.json")).unwrap(),
        serde_json::from_str(include_str!("./glob.json")).unwrap(),
    ];
    tools
}

#[derive(Debug)]
pub enum ToolCallError {
    NotFound,
    JsonParseError,
    ArgParseError,
}

pub async fn call_tool(name: &str, arguments: &str) -> Result<String, ToolCallError> {
    let args: serde_json::Value =
        serde_json::from_str(arguments).map_err(|_| ToolCallError::JsonParseError)?;

    match name {
        "Read" => read::ReadTool::call(args)
            .await
            .map_err(|_| ToolCallError::ArgParseError),
        "Write" => write::WriteTool::call(args)
            .await
            .map_err(|_| ToolCallError::ArgParseError),
        "Glob" => glob::GlobTool::call(args)
            .await
            .map_err(|_| ToolCallError::ArgParseError),
        _ => Err(ToolCallError::NotFound),
    }
}
