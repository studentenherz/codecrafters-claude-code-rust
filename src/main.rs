use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use dotenvy::dotenv;
use serde_json::{Value, json};
use std::{env, process};

mod agreement;
mod spinner;
mod tools;

use agreement::Agreement;
use tools::{call_tool, get_tools};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    pretty_env_logger::init();

    let args = Args::parse();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let model = env::var("LOCAL_TEST_MODEL").unwrap_or("anthropic/claude-haiku-4.5".to_string());

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let tools = get_tools();

    let client = Client::with_config(config);
    let mut messages = vec![json!({
        "role": "user",
        "content": args.prompt
    })];

    loop {
        let mut response: Value = spinner::spin_with(
            "Thinking...",
            "Thought for ",
            client.chat().create_byot(json!({
                "messages": messages,
                "model": model,
                "tools": tools
            })),
        )
        .await?;

        log::debug!("{}", response);

        let message = response["choices"][0]["message"].take();
        messages.push(message.clone());

        if let Some(tool_calls) = message["tool_calls"].as_array() {
            for call in tool_calls {
                let id = call["id"].as_str().expect("Wrong format");
                let name = call["function"]["name"].as_str().expect("Wrong format");
                let arguments = call["function"]["arguments"]
                    .as_str()
                    .expect("Wrong format");

                if let Some(agreement) = agreement::ask(&format!(
                    "Allow agent to run {} with arguments {}",
                    name, arguments
                ))? {
                    match agreement {
                        Agreement::Yes => {
                            let tool_response =
                                spinner::spin_with(name, name, call_tool(name, arguments))
                                    .await
                                    .expect("Error while calling the tool");

                            messages.push(json!({
                                "role": "tool",
                                "tool_call_id": id,
                                "content": tool_response
                            }));
                        }
                        Agreement::No => {
                            eprintln!("User rejected call");
                            std::process::exit(2);
                        }
                        Agreement::Reason(reason) => {
                            eprintln!("User rejected with reason: {}", reason);
                        }
                    }
                }
            }
        } else if let Some(content) = message["content"].as_str() {
            println!("{}", content);
            break;
        }

        if response["choices"][0]["finish_reason"].as_str() == Some("stop") {
            break;
        }
    }

    Ok(())
}
