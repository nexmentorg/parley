// this file is full of structs which are like main part of core lib
// it is used in many places such as config file and some commands in and out

use std::collections::HashMap;

use bytes::Bytes;
use serde::{Deserialize, Serialize};

// this is a config struct which basically is the config file
// it uses serde and toml to become a valid toml file
#[derive(Deserialize, Serialize)]
pub struct Config {
    pub name: String,
}

// this doesn't need a Deserialize even though i add it i don't know why
// well this is for Inspect command what it takes in argument and what it return
#[derive(Deserialize)]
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
