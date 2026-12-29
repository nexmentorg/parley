use comfy_table::{
    Attribute, Cell, Color, ContentArrangement, Table, presets::UTF8_FULL_CONDENSED,
};
use markup_fmt::{Language, config::FormatOptions, format_text};
use owo_colors::OwoColorize;
use parley_api_core::{
    interface::{InspectRequest, InspectResponse},
    requests::inspect::inspect,
    types::{ParleyError, ParleySuccess},
};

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
        Ok(ParleySuccess::InspectSuccess(res)) => show_inspect_response(res),
        Err(ParleyError::InspectError(msg)) => eprintln!("{}", msg.bright_red()),
        _ => {}
    }
}

// this prints the response from inspect command
fn show_inspect_response(res: InspectResponse) {
    const WANTED: &[&str] = &[
        "content-type",
        "content-length",
        "content-encoding",
        "cache-control",
        "etag",
        "last-modified",
        "location",
        "set-cookie",
        "www-authenticate",
        "retry-after",
        "x-ratelimit-limit",
        "x-ratelimit-remaining",
        "x-ratelimit-reset",
        "x-request-id",
        "server",
        "date",
    ];

    let status = match res.status {
        200..=299 => res.status.to_string().green().bold().to_string(),
        300..=399 => res.status.to_string().yellow().bold().to_string(),
        _ => res.status.to_string().red().bold().to_string(),
    };
    println!("\n======================================================================");
    println!(
        "\n{}\n{status} - {} - {}",
        "METADATA".bright_magenta().bold(),
        res.version.dimmed(),
        res.final_url.underline()
    );
    println!(
        "{}",
        format!(
            "{} · {} bytes",
            res.content_type.as_deref().unwrap_or("unknown type"),
            res.body.len()
        )
        .dimmed()
    );

    let mut found: Vec<(usize, String, String)> = res
        .headers
        .into_iter()
        .filter_map(|(name, value)| {
            let name = name.to_ascii_lowercase();
            let pos = WANTED.iter().position(|w| *w == name)?;
            Some((pos, name, value))
        })
        .collect();
    found.sort();

    if !found.is_empty() {
        let mut table = Table::new();
        table
            .load_style(UTF8_FULL_CONDENSED)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(["HEADER", "VALUE"].map(|h| {
                Cell::new(h)
                    .fg(Color::DarkMagenta)
                    .add_attribute(Attribute::Bold)
            }));
        for (_, name, value) in found {
            table.add_row(vec![Cell::new(name).fg(Color::Cyan), Cell::new(value)]);
        }
        println!("\n{table}");
    }

    let mime = res
        .content_type
        .as_deref()
        .and_then(|c| c.split(';').next())
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    let language = match mime.as_str() {
        "text/html" => Some(Language::Html),
        "application/xml" | "text/xml" => Some(Language::Xml),
        m if m.ends_with("+xml") => Some(Language::Xml),
        _ => None,
    };
    let readable = language.is_some()
        || mime.is_empty()
        || mime.starts_with("text/")
        || mime == "application/json"
        || mime.ends_with("+json");

    let text = if res.body.is_empty() {
        "No Body".to_string()
    } else if !readable {
        format!("Can't read a {mime} file")
    } else if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&res.body) {
        format!("{json:#}")
    } else {
        let raw = String::from_utf8_lossy(&res.body);
        language
            .and_then(|lang| {
                format_text(&raw, lang, &FormatOptions::default(), |code, _| {
                    Ok(code.into())
                })
                .ok()
            })
            .unwrap_or_else(|| raw.into_owned())
    };

    println!("\n{}\n{text}\n", "BODY".bright_magenta().bold());

    println!("======================================================================\n");
}
