use std::collections::HashMap;

use chrono::{Datelike, Local, Weekday};

use crate::config::MemoVisibility;

///
/// This function takes a classic Linux-style CRON string, and converts it to a
/// tokio-cron-scheduler compatible CRON string, by appending a 0 for seconds.
///
pub fn normalize_cron(cron_expr: &str) -> String {
    let fields: Vec<&str> = cron_expr.split_whitespace().collect();

    if fields.len() == 5 {
        format!("0 {}", cron_expr)
    } else {
        cron_expr.to_string()
    }
}


/// 
/// Adds a memo via the Memo's API.
///
pub async fn add_memo(client: &reqwest::Client, base_url: &str, token: &str, text: &str, visibility: &MemoVisibility) -> Result<(), reqwest::Error> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("Authorization", format!("Bearer {}", token).parse().unwrap());
    headers.insert("Content-Type", "application/json".parse().unwrap());

    let visibility_string = format!("{:?}", visibility);
    let mut json_body = HashMap::new();
    json_body.insert("content", text);
    json_body.insert("visibility", visibility_string.as_str());

    return match client.post(format!("{}/api/v1/memos", base_url)).headers(headers).json(&json_body).send().await {
        Ok(res) => {
            println!("{:?}", res.text().await.unwrap());
            Ok(())
        },
        Err(err) => { eprintln!("Error adding memo: {}", err); Err(err) }
    };
}

///
/// Formats a number, such as 3, to "3rd"
///
fn ordinal(n: u32) -> String {
    let suffix = match n % 100 {
        11 | 12 | 13 => "th",
        _ => match n % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    format!("{}{}", n, suffix)
}

///
/// Formats the current time now in the format "Sat 1st".
///
pub fn format_day() -> String {
    let today = Local::now();
    let weekday = match today.weekday() {
        Weekday::Mon => "Mon",
        Weekday::Tue => "Tue",
        Weekday::Wed => "Wed",
        Weekday::Thu => "Thu",
        Weekday::Fri => "Fri",
        Weekday::Sat => "Sat",
        Weekday::Sun => "Sun",
    };
    let day_with_suffix = ordinal(today.day());
    format!("{} {}", weekday, day_with_suffix)
}
