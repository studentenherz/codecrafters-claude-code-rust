pub struct ToolArgParsingError;

pub trait AsyncTool {
    type Args: TryFrom<serde_json::Value, Error = ToolArgParsingError>;
    async fn call(
        args: impl TryInto<Self::Args, Error = ToolArgParsingError>,
    ) -> Result<String, ToolArgParsingError>;
}
