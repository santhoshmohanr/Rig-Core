use rig::providers::openai::{self, OpenAI};
use rig::prelude::*;
use rig::tool::ToolExecutionError;

//Add two numbders and return the response or Error
#[rig::rig_tool]
fn add(x: i64, y: i64) -> Result<i64, ToolExecutionError> {
    println!("Add tool");
    Ok(x + y)
}

//Multiply two number and return the response or Error
#[rig::rig_tool]
fn multiply(x: i64, y: i64) -> Result<i64, ToolExecutionError> {
    Ok(x * y)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    let model = OpenAI::from_env()?.completion(openai::GPT_4O_MINI);
    let agent = AgentBuilder::new(model)
        .preamble("Use your tool to answer")
        .tool(Add)
        .tool(Multiply)
        .build();

    let response = agent.prompt("What is 10+19, then multiply the result by 5?")
        .max_turns(2)
        .await?;
    println!("Model response : {}", response.output());

    Ok(())
}