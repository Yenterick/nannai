//! Minimal Langfuse client (public ingestion API).
//!
//! Sends one `trace-create` + one `generation-create` per LLM call. Delivery is
//! fire-and-forget so it never delays a reply, and failures are appended to
//! `langfuse.log` (writing to stderr would corrupt the TUI).

use crate::config::Config;
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::Write;
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

const LOG_FILE: &str = "langfuse.log";

pub struct LangfuseClient {
    http: reqwest::Client,
    ingestion_url: String,
    public_key: String,
    secret_key: String,
}

/// Everything we know about one finished (or failed) LLM call.
pub struct GenerationRecord {
    pub session_id: Uuid,
    pub name: &'static str,
    pub model: Option<String>,
    pub system_prompt: String,
    pub messages: Vec<Value>,
    pub user_input: String,
    pub output: Option<String>,
    pub error: Option<String>,
    pub usage: Option<HashMap<String, u32>>,
    pub temperature: Option<f64>,
    pub max_tokens: Option<u64>,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl LangfuseClient {
    /// `None` (and a line in the log) when the keys are missing, so tracing is just off.
    pub fn from_config(cfg: &Config) -> Option<Arc<Self>> {
        let (Some(public_key), Some(secret_key)) = (
            cfg.langfuse_public_key.clone(),
            cfg.langfuse_secret_key.clone(),
        ) else {
            log("tracing disabled: LANGFUSE_PUBLIC_KEY / LANGFUSE_SECRET_KEY not set");
            return None;
        };
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .ok()?;
        let ingestion_url = format!(
            "{}/api/public/ingestion",
            cfg.langfuse_host.trim_end_matches('/')
        );
        log(&format!("tracing enabled -> {ingestion_url}"));
        Some(Arc::new(Self {
            http,
            ingestion_url,
            public_key,
            secret_key,
        }))
    }

    /// Queue a record for delivery; returns immediately.
    pub fn record(self: &Arc<Self>, rec: GenerationRecord) {
        let this = Arc::clone(self);
        tokio::spawn(async move {
            if let Err(e) = this.send(rec).await {
                log(&format!("send failed: {e}"));
            }
        });
    }

    async fn send(&self, rec: GenerationRecord) -> Result<(), String> {
        let trace_id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        let mut gen_input = vec![json!({ "role": "system", "content": rec.system_prompt })];
        gen_input.extend(rec.messages);

        let usage = rec.usage.as_ref().map(|u| {
            json!({
                "input": u.get("input_tokens"),
                "output": u.get("output_tokens"),
                "total": u.get("total_tokens"),
            })
        });

        let batch = json!({ "batch": [
            {
                "id": Uuid::new_v4().to_string(),
                "type": "trace-create",
                "timestamp": now,
                "body": {
                    "id": trace_id,
                    "name": rec.name,
                    "sessionId": rec.session_id.to_string(),
                    "timestamp": rec.start.to_rfc3339(),
                    "input": rec.user_input,
                    "output": rec.output.clone().or(rec.error.clone()),
                }
            },
            {
                "id": Uuid::new_v4().to_string(),
                "type": "generation-create",
                "timestamp": now,
                "body": {
                    "id": Uuid::new_v4().to_string(),
                    "traceId": trace_id,
                    "name": rec.name,
                    "startTime": rec.start.to_rfc3339(),
                    "endTime": rec.end.to_rfc3339(),
                    "model": rec.model,
                    "modelParameters": {
                        "temperature": rec.temperature,
                        "max_tokens": rec.max_tokens,
                    },
                    "input": gen_input,
                    "output": rec.output,
                    "usageDetails": usage,
                    "level": if rec.error.is_some() { "ERROR" } else { "DEFAULT" },
                    "statusMessage": rec.error,
                }
            }
        ]});

        let resp = self
            .http
            .post(&self.ingestion_url)
            .basic_auth(&self.public_key, Some(&self.secret_key))
            .json(&batch)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        let status = resp.status();
        let body: Value = resp.json().await.unwrap_or(Value::Null);
        // Ingestion answers 207 with per-event results, so a 2xx alone isn't success.
        let rejected = body["errors"].as_array().is_some_and(|e| !e.is_empty());
        if !status.is_success() || rejected {
            return Err(format!("HTTP {status}: {body}"));
        }
        Ok(())
    }
}

fn log(msg: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(LOG_FILE)
    {
        let _ = writeln!(f, "{} {msg}", Utc::now().to_rfc3339());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs the local Langfuse stack: `cargo test langfuse -- --ignored`
    #[tokio::test]
    #[ignore]
    async fn sends_trace_and_generation_to_local_langfuse() {
        dotenvy::dotenv().ok();
        let host = std::env::var("LANGFUSE_HOST").unwrap();
        let pk = std::env::var("LANGFUSE_PUBLIC_KEY").unwrap();
        let sk = std::env::var("LANGFUSE_SECRET_KEY").unwrap();
        let client = LangfuseClient {
            http: reqwest::Client::new(),
            ingestion_url: format!("{host}/api/public/ingestion"),
            public_key: pk.clone(),
            secret_key: sk.clone(),
        };
        let session = Uuid::new_v4();
        let now = Utc::now();
        client
            .send(GenerationRecord {
                session_id: session,
                name: "nannai-test",
                model: Some("gpt-test".into()),
                system_prompt: "sys".into(),
                messages: vec![json!({"role":"user","content":"hi"})],
                user_input: "hi".into(),
                output: Some("hello".into()),
                error: None,
                usage: Some(HashMap::from([
                    ("input_tokens".into(), 3),
                    ("output_tokens".into(), 2),
                    ("total_tokens".into(), 5),
                ])),
                temperature: Some(0.2),
                max_tokens: Some(100),
                start: now,
                end: now,
            })
            .await
            .unwrap();

        tokio::time::sleep(Duration::from_secs(15)).await;
        let http = reqwest::Client::new();
        let traces: Value = http
            .get(format!("{host}/api/public/traces?sessionId={session}"))
            .basic_auth(&pk, Some(&sk))
            .send().await.unwrap().json().await.unwrap();
        assert_eq!(traces["meta"]["totalItems"], 1, "trace missing: {traces}");
        let obs: Value = http
            .get(format!("{host}/api/public/observations?type=GENERATION&traceId={}", traces["data"][0]["id"].as_str().unwrap()))
            .basic_auth(&pk, Some(&sk))
            .send().await.unwrap().json().await.unwrap();
        assert_eq!(obs["meta"]["totalItems"], 1, "generation missing: {obs}");
        assert_eq!(obs["data"][0]["model"], "gpt-test");
        assert_eq!(obs["data"][0]["usageDetails"]["total"], 5);
    }
}
