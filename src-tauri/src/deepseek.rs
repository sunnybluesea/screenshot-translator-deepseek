use reqwest::Client;
use serde::{Deserialize, Serialize};

const DEEPSEEK_API_URL: &str = "https://api.deepseek.com/v1/chat/completions";

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Debug, Clone)]
pub struct TranslationResult {
    pub source_lang: String,
    pub target_lang: String,
    pub translated_text: String,
}

pub struct DeepSeekClient {
    client: Client,
    api_key: String,
}

impl DeepSeekClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .unwrap_or_default(),
            api_key,
        }
    }

    pub async fn translate(
        &self,
        text: &str,
        target_lang: &str,
    ) -> Result<TranslationResult, String> {
        let prompt = format!(
            "Translate the following text to {}. Output format:\n[source_language] -> [target_language]\nTranslation\n\nText: {}",
            target_lang, text
        );

        let request = ChatRequest {
            model: "deepseek-chat".to_string(),
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt,
            }],
            temperature: 0.3,
            max_tokens: 2048,
        };

        let response = self
            .client
            .post(DEEPSEEK_API_URL)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    "Request timed out. Please try again.".to_string()
                } else {
                    format!("Network error: {}", e)
                }
            })?;

        let status = response.status();

        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err("API Key is invalid. Please check your API key in Settings.".to_string());
        }
        if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            return Err("API quota exceeded. Please try again later.".to_string());
        }
        if !status.is_success() {
            return Err(format!("API error ({}): Please try again.", status.as_u16()));
        }

        let chat_response: ChatResponse = response.json().await.map_err(|e| {
            format!("Failed to parse response: {}", e)
        })?;

        let content = chat_response
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default();

        Self::parse_translation(&content)
    }

    fn parse_translation(content: &str) -> Result<TranslationResult, String> {
        let content = content.trim();

        let (langs_line, translation) = if let Some(pos) = content.find('\n') {
            let (first, rest) = content.split_at(pos);
            (first, rest.trim().to_string())
        } else {
            return Ok(TranslationResult {
                source_lang: "auto".to_string(),
                target_lang: "unknown".to_string(),
                translated_text: content.to_string(),
            });
        };

        let langs = langs_line.trim();
        let parts: Vec<&str> = langs.split(" -> ").collect();
        let (source_lang, target_lang) = if parts.len() >= 2 {
            (
                parts[0].trim().trim_start_matches('[').trim_end_matches(']').to_string(),
                parts[1].trim().trim_start_matches('[').trim_end_matches(']').to_string(),
            )
        } else {
            ("auto".to_string(), "unknown".to_string())
        };

        Ok(TranslationResult {
            source_lang,
            target_lang,
            translated_text: translation,
        })
    }
}
