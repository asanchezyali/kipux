//! Anthropic Claude vision client (SDD §14 Fase 6). Rust has no official
//! Anthropic SDK, so we call the Messages API over raw HTTP with `reqwest`.
//! A receipt photo is sent as a base64 image with a strict-JSON output schema;
//! the model returns line items we turn into editable transactions.
//!
//! The API key lives ONLY in the gitignored `.env` (`ANTHROPIC_API_KEY`) — it is
//! never committed, logged, or echoed back to the browser.

use anyhow::{anyhow, Context};
use rust_decimal::Decimal;
use serde::Deserialize;

const ENDPOINT: &str = "https://api.anthropic.com/v1/messages";
const ANTHROPIC_VERSION: &str = "2023-06-01";
/// Fast, capable multimodal model — right default for receipt OCR.
const MODEL: &str = "claude-haiku-4-5";

/// A parsed receipt line item, money already normalized to `Decimal`.
#[derive(Clone, Debug)]
pub struct ParsedItem {
    pub description: String,
    pub qty: Decimal,
    pub amount: Decimal,
}

/// The structured result of parsing a receipt image.
#[derive(Clone, Debug)]
pub struct ParsedReceipt {
    pub merchant: String,
    pub date: String,
    pub currency: String,
    pub items: Vec<ParsedItem>,
    pub total: Decimal,
}

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    api_key: Option<String>,
}

impl Client {
    /// Build from an explicit key (Shuttle secrets, env, …). Missing/empty is
    /// not fatal — the app still runs; receipt upload reports OCR unconfigured.
    pub fn from_key(api_key: Option<String>) -> Self {
        let api_key = api_key.filter(|k| !k.trim().is_empty());
        if api_key.is_none() {
            tracing::warn!("ANTHROPIC_API_KEY not set — receipt scanning disabled");
        }
        Self {
            http: reqwest::Client::new(),
            api_key,
        }
    }

    /// Build from the `ANTHROPIC_API_KEY` environment variable.
    pub fn from_env() -> Self {
        Self::from_key(std::env::var("ANTHROPIC_API_KEY").ok())
    }

    pub fn is_configured(&self) -> bool {
        self.api_key.is_some()
    }

    /// Send a receipt image to Claude and get back structured, editable items.
    /// `media_type` is one of image/jpeg, image/png, image/webp, image/gif.
    pub async fn parse_receipt(
        &self,
        image: &[u8],
        media_type: &str,
    ) -> anyhow::Result<ParsedReceipt> {
        let api_key = self
            .api_key
            .as_deref()
            .ok_or_else(|| anyhow!("Anthropic API key not configured"))?;

        use base64::Engine;
        let data = base64::engine::general_purpose::STANDARD.encode(image);

        let body = serde_json::json!({
            "model": MODEL,
            "max_tokens": 2048,
            "messages": [{
                "role": "user",
                "content": [
                    { "type": "image", "source": {
                        "type": "base64", "media_type": media_type, "data": data } },
                    { "type": "text", "text": PROMPT }
                ]
            }],
            "output_config": { "format": { "type": "json_schema", "schema": schema() } }
        });

        let resp = self
            .http
            .post(ENDPOINT)
            .header("x-api-key", api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .json(&body)
            .send()
            .await
            .context("calling Anthropic API")?;

        if !resp.status().is_success() {
            let status = resp.status();
            // Body may carry an error message, but never surface the key.
            let text = resp.text().await.unwrap_or_default();
            tracing::error!("Anthropic API {status}: {text}");
            return Err(anyhow!("Anthropic API returned {status}"));
        }

        let parsed: MessagesResponse = resp.json().await.context("decoding Anthropic response")?;

        if parsed.stop_reason.as_deref() == Some("refusal") {
            return Err(anyhow!("the model declined to process this image"));
        }

        // With a json_schema output format the first text block is valid JSON.
        let json = parsed
            .content
            .iter()
            .find_map(|b| match b {
                ContentBlock::Text { text } => Some(text.as_str()),
                ContentBlock::Other => None,
            })
            .ok_or_else(|| anyhow!("no text block in Anthropic response"))?;

        let raw: RawReceipt = serde_json::from_str(json).context("parsing receipt JSON")?;
        Ok(raw.normalize())
    }
}

// --- Anthropic response envelope -------------------------------------------

#[derive(Deserialize)]
struct MessagesResponse {
    content: Vec<ContentBlock>,
    #[serde(default)]
    stop_reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum ContentBlock {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(other)]
    Other,
}

// --- Model output shape (money as strings; parsed to Decimal below) --------

#[derive(Deserialize)]
struct RawReceipt {
    #[serde(default)]
    merchant: String,
    #[serde(default)]
    date: String,
    #[serde(default)]
    currency: String,
    #[serde(default)]
    items: Vec<RawItem>,
    #[serde(default)]
    total: String,
}

#[derive(Deserialize)]
struct RawItem {
    #[serde(default)]
    description: String,
    #[serde(default)]
    qty: String,
    #[serde(default)]
    total: String,
}

impl RawReceipt {
    fn normalize(self) -> ParsedReceipt {
        let items = self
            .items
            .into_iter()
            .filter(|i| !i.description.trim().is_empty())
            .map(|i| ParsedItem {
                description: i.description.trim().to_string(),
                qty: parse_money(&i.qty).max(Decimal::ONE),
                amount: parse_money(&i.total),
            })
            .filter(|i| !i.amount.is_zero())
            .collect();
        ParsedReceipt {
            merchant: self.merchant.trim().to_string(),
            date: self.date.trim().to_string(),
            currency: self.currency.trim().to_string(),
            items,
            total: parse_money(&self.total),
        }
    }
}

/// Parse a receipt money value to an integer `Decimal`. kipux is COP-integer
/// throughout (see `money::fmt` and the quick-add parser), so any '.'/',' are
/// thousands separators, not decimals — we keep digits only. "7.600" → 7600,
/// "$53.000" → 53000.
fn parse_money(s: &str) -> Decimal {
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.parse::<Decimal>().unwrap_or(Decimal::ZERO)
}

const PROMPT: &str = "Extract the line items from this receipt photo. \
`qty` is the item count (default \"1\"). `total` per item is that line's total \
price (quantity × unit price), copied exactly as printed. Set the top-level \
`total` to the receipt's grand total, copied exactly as printed. If a field is \
unreadable, use an empty string. Do not invent items.";

/// Strict JSON schema for `output_config.format` (money as strings so we keep
/// `Decimal` at the edge — never `f64`).
fn schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "merchant": { "type": "string" },
            "date":     { "type": "string" },
            "currency": { "type": "string" },
            "items": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "description": { "type": "string" },
                        "qty":         { "type": "string" },
                        "total":       { "type": "string" }
                    },
                    "required": ["description", "qty", "total"],
                    "additionalProperties": false
                }
            },
            "total": { "type": "string" }
        },
        "required": ["merchant", "date", "currency", "items", "total"],
        "additionalProperties": false
    })
}
