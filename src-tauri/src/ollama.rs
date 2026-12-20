use reqwest::Client;
use serde::{Deserialize, Serialize};

pub struct OllamaClient {
  client: Client,
  base_url: String,
  model: String,
}

#[derive(Debug, Serialize)]
pub struct EmbeddingRequest {
  pub model: String,
  pub prompt: String,
}

#[derive(Debug, Deserialize)]
pub struct EmbeddingResponse {
  pub embedding: Vec<f32>,
}

#[derive(Debug, Serialize)]
pub struct GenerateRequest {
  pub model: String,
  pub prompt: String,
  pub stream: bool,
}

#[derive(Debug, Deserialize)]
pub struct GenerateResponse {
  pub response: String,
}

impl OllamaClient {
  pub fn new(base_url: &str, model: &str) -> Self {
    Self {
      client: Client::new(),
      base_url: base_url.to_string(),
      model: model.to_string(),
    }
  }

  pub async fn embed(&self, text: &str) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
    let req = EmbeddingRequest {
      model: self.model.clone(),
      prompt: text.to_string(),
    };
    let resp: EmbeddingResponse = self
      .client
      .post(format!("{}/api/embeddings", self.base_url))
      .json(&req)
      .send()
      .await?
      .json()
      .await?;
    Ok(resp.embedding)
  }

  pub async fn generate(&self, prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
    let req = GenerateRequest {
      model: self.model.clone(),
      prompt: prompt.to_string(),
      stream: false,
    };
    let resp: GenerateResponse = self
      .client
      .post(format!("{}/api/generate", self.base_url))
      .json(&req)
      .send()
      .await?
      .json()
      .await?;
    Ok(resp.response)
  }

  pub async fn is_available(&self) -> bool {
    self.client
      .get(format!("{}/api/tags", self.base_url))
      .send()
      .await
      .is_ok()
  }
}