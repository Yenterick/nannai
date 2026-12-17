use http::{HeaderName, HeaderValue};
use rmcp::transport::{
    StreamableHttpClientTransport, streamable_http_client::StreamableHttpClientTransportConfig,
};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct HttpMcpEndpoint {
    pub uri: String,
    pub bearer_token: Option<String>,
    pub extra_headers: HashMap<HeaderName, HeaderValue>,
}

pub fn build_streamable_http_transport(
    http_client: reqwest::Client,
    endpoint: &HttpMcpEndpoint,
) -> StreamableHttpClientTransport<reqwest::Client> {
    let mut config = StreamableHttpClientTransportConfig::with_uri(endpoint.uri.clone());

    if let Some(token) = &endpoint.bearer_token {
        config = config.auth_header(token.clone());
    }

    if !endpoint.extra_headers.is_empty() {
        config.custom_headers = endpoint.extra_headers.clone();
    }

    StreamableHttpClientTransport::with_client(http_client, config)
}
