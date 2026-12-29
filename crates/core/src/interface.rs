use std::collections::HashMap;

use bytes::Bytes;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct Config {
    pub project: ConfigProject,
    pub config: ConfigConfig,
}

#[derive(Serialize, Deserialize)]
pub struct ConfigProject {
    pub name: String,
    pub version: String,
}

#[derive(Serialize, Deserialize)]
pub struct ConfigConfig {
    pub default_env: String,
    pub timeout: u32,
    pub redirects: bool,
}

pub struct InspectRequest {
    pub url: String,
    pub params: HashMap<String, String>,
    pub headers: HashMap<String, String>,
}

pub struct InspectResponse {
    pub status: u16,
    pub version: String,
    pub content_type: Option<String>,
    pub content_length: Option<u64>,
    pub headers: HashMap<String, String>,
    pub body: Bytes,
    pub final_url: String,
}
