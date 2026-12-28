// this file is first module in Request module which doesnt need a config file
// this handles the inspect command to send of a direct request with some headers and params
// by seeing this file i don't think you got it or not
// its an ai genrated code, but i have checked each and every line of this so basically
// i have wrote this file

use reqwest::header::{CONTENT_TYPE, HeaderMap};

use crate::{
    interface::{InspectRequest, InspectResponse},
    types::{ParleyError, ParleySuccess},
};

pub async fn inspect(req: InspectRequest) -> Result<ParleySuccess, ParleyError> {
    let headers = HeaderMap::try_from(&req.headers)
        .map_err(|e| ParleyError::InspectError(format!("Invalid headers: {e}")))?;

    let certs = webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .filter_map(|c| reqwest::Certificate::from_der(c).ok());

    let client = reqwest::Client::builder()
        .tls_certs_only(certs)
        .build()
        .map_err(|e| ParleyError::InspectError(format!("Client failed: {e}")))?;

    let res = client
        .get(&req.url)
        .query(&req.params)
        .headers(headers)
        .send()
        .await
        .map_err(|e| ParleyError::InspectError(format!("Request failed: {e}")))?;

    let status = res.status().as_u16();
    let version = format!("{:?}", res.version());
    let content_type = res
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(String::from);
    let content_length = res.content_length();
    let headers = res
        .headers()
        .iter()
        .map(|(k, v)| {
            (
                k.to_string(),
                String::from_utf8_lossy(v.as_bytes()).into_owned(),
            )
        })
        .collect();
    let final_url = res.url().to_string();
    let body = res
        .bytes()
        .await
        .map_err(|e| ParleyError::InspectError(format!("Could not read body: {e}")))?;

    Ok(ParleySuccess::InspectSuccess(InspectResponse {
        status,
        version,
        content_type,
        content_length,
        headers,
        body,
        final_url,
    }))
}
