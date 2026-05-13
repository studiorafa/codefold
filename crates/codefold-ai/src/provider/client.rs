use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::error::AiError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiPrompt {
    pub system: String,
    pub user: String,
}

pub trait AiClient {
    fn complete_json(&self, prompt: AiPrompt) -> Result<String, AiError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MockAiClient {
    response: String,
}

impl MockAiClient {
    pub fn new(response: impl Into<String>) -> Self {
        Self {
            response: response.into(),
        }
    }
}

impl AiClient for MockAiClient {
    fn complete_json(&self, _prompt: AiPrompt) -> Result<String, AiError> {
        Ok(self.response.clone())
    }
}

#[derive(Clone, Debug)]
pub struct SequenceMockAiClient {
    responses: Arc<Mutex<VecDeque<String>>>,
    fallback: String,
}

impl SequenceMockAiClient {
    pub fn new(responses: Vec<String>) -> Self {
        let fallback = responses.last().cloned().unwrap_or_else(|| "{}".to_owned());
        Self {
            responses: Arc::new(Mutex::new(VecDeque::from(responses))),
            fallback,
        }
    }
}

impl AiClient for SequenceMockAiClient {
    fn complete_json(&self, _prompt: AiPrompt) -> Result<String, AiError> {
        let mut responses = self.responses.lock().map_err(|error| AiError::Provider {
            message: error.to_string(),
        })?;
        Ok(responses
            .pop_front()
            .unwrap_or_else(|| self.fallback.clone()))
    }
}
