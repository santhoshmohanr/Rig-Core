
use std::env;
use dotenvy::dotenv;
use rig::{AgentBuilder, Embed, embeddings::EmbeddingsBuilder, integrations::cli_chatbot::ChatBotBuilder, loaders::PdfFileLoader, vector_store::in_memory_store::InMemoryVectorStore};
use serde::Serialize;
use rig::providers::openai::{self, OpenAI};


#[derive(Embed, Serialize, Clone)]
struct Page {
    id: String,
    #[embed]
    text: String,
}

fn load_page(glob: &str) -> anyhow::Result<Vec<Page>>{
    let pages = PdfFileLoader::with_glob(glob)?
        .load()
        .ignore_errors()
        .by_page()
        .into_iter()
        .collect::<Result<Vec<String>, _>>()?;

    Ok(pages
        .into_iter()
        .enumerate()
        .filter(|(_, text)| !text.trim().is_empty())
        .map(|(i, text)| Page{id: format!("page-{i}"),  text: text})
        .collect()
    )
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();

    let openai_api_key = env::var("OPENAI_API_KEY")
        .expect("Open API Key Not found");
    if openai_api_key == "" {
        anyhow::ensure!(openai_api_key == "", "Open API Key is required")
    }



    let openai_client = OpenAI::from_env()?;

    let embedding_model = openai_client.embedding(openai::TEXT_EMBEDDING_3_SMALL, None).erase();

    let embeddings = EmbeddingsBuilder::new(embedding_model.clone())
        .documents(load_page("./pdf/*.pdf")?)?
        .build()
        .await?;

    let vector_store = InMemoryVectorStore::from_documents_with_id_f(embeddings, |page| page.id.clone());
    let index = vector_store.index(embedding_model);
        

    let rag_agent = AgentBuilder::new(openai_client.completion(openai::GPT_4O_MINI))
        .preamble("You are helpful medical assistant chatbot that answer all question using the provided PDF context. You answer all question related to medical")
        .dynamic_context(4, index)
        .build();

    let chatbot = ChatBotBuilder::new().agent(rag_agent).build();
    chatbot.run().await?;

    Ok(())
}
