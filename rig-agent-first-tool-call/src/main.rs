use rig::providers::openai::{self, OpenAI};
use rig::prelude::*;
use rig::run::response;
use rig::tool::ToolExecutionError;


#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
struct Response {
    question: String,
    result: i64,
}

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
    let model = OpenAI::from_env()?.completion(openai::GPT_4O_MINI).erase();
    let agent = AgentBuilder::new(model.clone())
        .preamble("Use your tool to answer")
        .tool(Add)
        .tool(Multiply)
        .build();

    let response = agent.prompt_typed::<Response>("What is 10+19, then multiply the result by 5?")
        .max_turns(2)
        .retries(2)
        .await?
        .output;
    println!("Model response. Question :  {}, Result: {}", response.question, response.result);


    //Agents as tool
    let bob = AgentBuilder::new(model.clone())
        .name("bob")
        .description("An employee who handles admin tasks at FootBar Inc.")
        .preamble("You are Bob, an admin employee. Your manager Alice may ask you to do things.")
        .build();

    let alice = AgentBuilder::new(model.clone())
        .name("alice")
        .preamble("you are Alice, a manager in the admin department. You manage Bob.")
        .dynamic_tool(bob.into_tool()?)
        .build();

    let response = alice.prompt("Ask Bob to draft a welcome email and tell me what he wrote.")
        .max_turns(2)
        .await?;
    
    println!("{response}");

    Ok(())
}