// this file has basic command function which are executed from main file

use comfy_table::{Cell, Color, ContentArrangement, Table, presets::UTF8_FULL_CONDENSED};
use owo_colors::OwoColorize;
use parley_api_core::{
    init::{configure_dir, init},
    interface::{InspectRequest, InspectResponse},
    requests::inspect::inspect,
    types::{ParleyError, ParleySuccess},
};

// this is the init function which just runs the init and configure_dir fn from core library
pub fn init_parley(name: String, force: bool) {
    match init(force) {
        Ok(ParleySuccess::InitSuccess(msg)) => println!("{}", msg.bright_green()),
        Err(ParleyError::InitError(msg)) => println!("{}", msg.bright_red()),
        _ => {}
    }
    configure_dir(name);
}

// this also works almost same just it uses one show fn so you can see text cleary in style
pub async fn inspect_url(
    url: String,
    params: Vec<(String, String)>,
    headers: Vec<(String, String)>,
) {
    let req = InspectRequest {
        url,
        params: params.into_iter().collect(),
        headers: headers.into_iter().collect(),
    };

    match inspect(req).await {
        Ok(ParleySuccess::InspectSuccess(res)) => show(res),
        Err(ParleyError::InspectError(msg)) => eprintln!("{}", msg.bright_red()),
        _ => {}
    }
}

// this prints the response from inspect command
fn show(res: InspectResponse) {
    let color = match res.status {
        200..=299 => Color::Green,
        300..=399 => Color::Yellow,
        _ => Color::Red,
    };

    let mut meta = table();
    meta.add_row(vec![Cell::new("Status"), Cell::new(res.status).fg(color)])
        .add_row(vec!["Version", res.version.as_str()])
        .add_row(vec!["URL", res.final_url.as_str()])
        .add_row(vec!["Type", res.content_type.as_deref().unwrap_or("-")])
        .add_row(vec![
            Cell::new("Size"),
            Cell::new(format!("{} bytes", res.body.len())),
        ]);

    let mut headers: Vec<_> = res.headers.into_iter().collect();
    headers.sort();
    let mut head = table();
    head.set_header(vec!["Header", "Value"]);
    for (name, value) in headers {
        head.add_row(vec![name, value]);
    }

    let kind = res.content_type.as_deref().unwrap_or("unknown");
    let mime = kind
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let allowed = matches!(
        mime.as_str(),
        "text/plain" | "text/html" | "application/json" | "application/xml" | "text/xml"
    ) || mime.ends_with("+json"); // e.g. application/problem+json

    let text = if res.body.is_empty() {
        "No Body".to_string()
    } else if !allowed {
        format!("Can't read a {mime} file")
    } else if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&res.body) {
        format!("{json:#}")
    } else {
        String::from_utf8_lossy(&res.body).into_owned()
    };

    let mut body = table();
    body.set_header(vec!["Body"]).add_row(vec![text]);

    println!("{meta}\n{head}\n{body}");
}

// this just generates a comfy table Table to make things much nicer in show fn
// cuz this is used three times in show fn for diff purpose
fn table() -> Table {
    let mut table = Table::new();
    table
        .load_style(UTF8_FULL_CONDENSED)
        .set_content_arrangement(ContentArrangement::Dynamic);
    table
}
