use rig::prelude::*;
use rig::providers::openai::{self, OpenAI};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = OpenAI::from_env()?;
    
    let agent = AgentBuilder::new(client.completion(openai::GPT_4O_MINI))
        .preamble("You are a helpful assistant").build();

    let response = agent.prompt("What is the Rust programming?").await?;
    print!("Response: {}", response.output());

    Ok(())
}


