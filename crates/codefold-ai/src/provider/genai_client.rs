use genai::adapter::AdapterKind;
use genai::chat::{ChatMessage, ChatRequest};
use genai::resolver::AuthData;
use genai::{Client, ModelIden};
use tokio::runtime::Runtime;

use super::client::{AiClient, AiPrompt};
use super::config::AiProvider;
use super::credentials::ApiKey;
use crate::error::AiError;

#[derive(Clone)]
pub struct GenaiClient {
    provider: AiProvider,
    model: String,
    api_key: ApiKey,
}

impl GenaiClient {
    pub fn new(provider: AiProvider, model: impl Into<String>, api_key: ApiKey) -> Self {
        Self {
            provider,
            model: model.into(),
            api_key,
        }
    }
}

impl AiClient for GenaiClient {
    fn complete_json(&self, prompt: AiPrompt) -> Result<String, AiError> {
        let runtime = Runtime::new().map_err(|error| AiError::Runtime {
            message: error.to_string(),
        })?;
        runtime.block_on(self.complete_json_async(prompt))
    }
}

impl GenaiClient {
    async fn complete_json_async(&self, prompt: AiPrompt) -> Result<String, AiError> {
        let provider = self.provider;
        let api_key = self.api_key.clone();
        let client = Client::builder()
            .with_auth_resolver_fn(move |model_iden: ModelIden| {
                let auth = if model_iden.adapter_kind == adapter_kind(provider) {
                    Some(AuthData::from_single(api_key.expose()))
                } else {
                    None
                };
                Ok(auth)
            })
            .build();
        let chat_request =
            ChatRequest::new(vec![ChatMessage::user(prompt.user)]).with_system(prompt.system);
        let response = client
            .exec_chat(&self.model, chat_request, None)
            .await
            .map_err(|error| AiError::Provider {
                message: error.to_string(),
            })?;

        response.into_first_text().ok_or_else(|| AiError::Provider {
            message: "provider returned no text".to_owned(),
        })
    }
}

fn adapter_kind(provider: AiProvider) -> AdapterKind {
    match provider {
        AiProvider::Gemini => AdapterKind::Gemini,
        AiProvider::Mock => AdapterKind::Gemini,
    }
}
