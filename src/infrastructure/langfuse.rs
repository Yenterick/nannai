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

pub struct TraceRecord {
    pub id: Uuid,
    pub session_id: Uuid,
    pub name: &'static str,
    pub input: String,
    pub output: Option<String>,
    pub error: Option<String>,
    pub start: DateTime<Utc>,
}

pub struct GenerationRecord {
    pub trace_id: Uuid,
    pub name: String,
    pub model: Option<String>,
    pub system_prompt: String,
    pub messages: Vec<Value>,
    pub tools: Vec<String>,
    pub output: Option<Value>,
    pub error: Option<String>,
    pub usage: Option<HashMap<String, u32>>,
    pub temperature: Option<f64>,
    pub max_tokens: Option<u64>,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

pub struct ToolSpanRecord {
    pub trace_id: Uuid,
    pub name: String,
    pub input: Value,
    pub output: Option<String>,
    pub error: Option<String>,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

pub enum LangfuseEvent {
    Trace(TraceRecord),
    Generation(GenerationRecord),
    ToolSpan(ToolSpanRecord),
}

impl LangfuseClient {
    pub fn from_config(cfg: &Config) -> Option<Arc<Self>> {
        let (Some(public_key), Some(secret_key)) = (
            cfg.langfuse_public_key.clone(),
            cfg.langfuse_secret_key.clone(),
        ) else {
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

    pub fn record(self: &Arc<Self>, event: LangfuseEvent) {
        let this = Arc::clone(self);
        tokio::spawn(async move {
            if let Err(e) = this.send(event).await {
                log(&format!("send failed: {e}"));
            }
        });
    }

    async fn send(&self, event: LangfuseEvent) -> Result<(), String> {
        let now = Utc::now().to_rfc3339();
        let level = |error: &Option<String>| if error.is_some() { "ERROR" } else { "DEFAULT" };

        let (kind, body) = match event {
            LangfuseEvent::Trace(rec) => (
                "trace-create",
                json!({
                    "id": rec.id.to_string(),
                    "name": rec.name,
                    "sessionId": rec.session_id.to_string(),
                    "timestamp": rec.start.to_rfc3339(),
                    "input": rec.input,
                    "output": rec.output.or(rec.error),
                }),
            ),
            LangfuseEvent::Generation(rec) => {
                let mut input = vec![json!({ "role": "system", "content": rec.system_prompt })];
                input.extend(rec.messages);
                let usage = rec.usage.as_ref().map(|u| {
                    json!({
                        "input": u.get("input_tokens"),
                        "output": u.get("output_tokens"),
                        "total": u.get("total_tokens"),
                    })
                });
                (
                    "generation-create",
                    json!({
                        "id": Uuid::new_v4().to_string(),
                        "traceId": rec.trace_id.to_string(),
                        "name": rec.name,
                        "startTime": rec.start.to_rfc3339(),
                        "endTime": rec.end.to_rfc3339(),
                        "model": rec.model,
                        "modelParameters": {
                            "temperature": rec.temperature,
                            "max_tokens": rec.max_tokens,
                        },
                        "metadata": { "tools": rec.tools },
                        "input": input,
                        "output": rec.output,
                        "usageDetails": usage,
                        "level": level(&rec.error),
                        "statusMessage": rec.error,
                    }),
                )
            }
            LangfuseEvent::ToolSpan(rec) => (
                "span-create",
                json!({
                    "id": Uuid::new_v4().to_string(),
                    "traceId": rec.trace_id.to_string(),
                    "name": rec.name,
                    "startTime": rec.start.to_rfc3339(),
                    "endTime": rec.end.to_rfc3339(),
                    "input": rec.input,
                    "output": rec.output.clone().or(rec.error.clone()),
                    "level": level(&rec.error),
                    "statusMessage": rec.error,
                }),
            ),
        };

        let batch = json!({ "batch": [{
            "id": Uuid::new_v4().to_string(),
            "type": kind,
            "timestamp": now,
            "body": body,
        }]});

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
        let trace_id = Uuid::new_v4();
        let now = Utc::now();
        client
            .send(LangfuseEvent::Trace(TraceRecord {
                id: trace_id,
                session_id: session,
                name: "nannai-test",
                input: "hi".into(),
                output: Some("hello".into()),
                error: None,
                start: now,
            }))
            .await
            .unwrap();
        client
            .send(LangfuseEvent::Generation(GenerationRecord {
                trace_id,
                name: "llm-step-1".into(),
                model: Some("gpt-test".into()),
                system_prompt: "sys".into(),
                messages: vec![json!({"role":"user","content":"hi"})],
                tools: vec!["execute_process".into()],
                output: Some(json!("hello")),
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
            }))
            .await
            .unwrap();

        tokio::time::sleep(Duration::from_secs(15)).await;
        let http = reqwest::Client::new();
        let traces: Value = http
            .get(format!("{host}/api/public/traces?sessionId={session}"))
            .basic_auth(&pk, Some(&sk))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(traces["meta"]["totalItems"], 1, "trace missing: {traces}");
        let obs: Value = http
            .get(format!(
                "{host}/api/public/observations?type=GENERATION&traceId={}",
                traces["data"][0]["id"].as_str().unwrap()
            ))
            .basic_auth(&pk, Some(&sk))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(obs["meta"]["totalItems"], 1, "generation missing: {obs}");
        assert_eq!(obs["data"][0]["model"], "gpt-test");
        assert_eq!(obs["data"][0]["usageDetails"]["total"], 5);
    }
}
