use std::io::IsTerminal;
#[cfg(test)]
use std::sync::{Arc, Mutex};

use crate::api::ApiError;

pub fn use_color() -> bool {
    std::io::stdout().is_terminal()
}

/// Format a URL as a clickable OSC 8 hyperlink in terminals that support it.
pub fn hyperlink(url: &str) -> String {
    if use_color() {
        format!("\x1b]8;;{url}\x1b\\{url}\x1b]8;;\x1b\\")
    } else {
        url.to_string()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum OutputFormat {
    Auto,
    Text,
    Json,
}

impl OutputFormat {
    /// Whether this format produces JSON: `auto` does unless stdout is a terminal.
    pub fn is_json(self) -> bool {
        self.is_json_for(std::io::stdout().is_terminal())
    }

    fn is_json_for(self, stdout_is_terminal: bool) -> bool {
        match self {
            OutputFormat::Json => true,
            OutputFormat::Text => false,
            OutputFormat::Auto => !stdout_is_terminal,
        }
    }

    /// Resolve the `--output` value and its `--json` alias, which wins.
    pub fn from_flags(output: &str, json: bool) -> Self {
        match output {
            _ if json => OutputFormat::Json,
            "json" => OutputFormat::Json,
            "text" => OutputFormat::Text,
            _ => OutputFormat::Auto,
        }
    }

    /// Recover the format from raw arguments when they failed to parse.
    ///
    /// Scanning stops at `--`, after which everything is positional.
    pub fn from_raw_args(args: &[String], env: Option<&str>) -> Self {
        let mut output = env.unwrap_or("auto");
        let mut json = false;
        let mut iter = args.iter().skip(1).map(String::as_str).peekable();
        while let Some(arg) = iter.next() {
            if arg == "--" {
                break;
            } else if arg == "--json" {
                json = true;
            } else if arg == "--output" || arg == "-o" {
                // Another option in its place means that the value is missing.
                output = iter
                    .next_if(|value| !value.starts_with('-'))
                    .unwrap_or(output);
            } else if let Some(value) = arg.strip_prefix("--output=") {
                output = value;
            } else if let Some(value) = arg.strip_prefix("-o") {
                output = value.strip_prefix('=').unwrap_or(value);
            }
        }
        Self::from_flags(output, json)
    }
}

#[derive(Clone)]
pub struct OutputConfig {
    pub json: bool,
    pub quiet: bool,
    /// When set in tests, `print_data` appends to this buffer instead of stdout.
    #[cfg(test)]
    pub captured: Option<Arc<Mutex<Vec<String>>>>,
}

impl OutputConfig {
    pub fn new(format: OutputFormat, quiet: bool) -> Self {
        Self {
            json: format.is_json(),
            quiet,
            #[cfg(test)]
            captured: None,
        }
    }

    /// Print data to stdout (tables, JSON, or single values). Always shown.
    pub fn print_data(&self, data: &str) {
        #[cfg(test)]
        if let Some(ref buf) = self.captured {
            buf.lock().unwrap().push(data.to_owned());
            return;
        }
        println!("{data}");
    }

    /// Print an informational message to stderr. Suppressed by --quiet.
    pub fn print_message(&self, msg: &str) {
        if !self.quiet {
            eprintln!("{msg}");
        }
    }

    /// Print an error to stderr, in the format the caller asked for.
    pub fn print_error(&self, error: &ApiError) {
        if self.json {
            eprintln!("{}", error.to_structured_json());
        } else {
            eprintln!("{}", error_text(error));
        }
    }

    /// Print the result of a mutation (create/update/delete).
    ///
    /// JSON mode: prints structured JSON to stdout.
    /// Human mode: prints the human message to stdout so callers can capture it.
    pub fn print_result(&self, json_value: &serde_json::Value, human_message: &str) {
        if self.json {
            println!(
                "{}",
                serde_json::to_string_pretty(json_value).expect("failed to serialize JSON")
            );
        } else {
            println!("{human_message}");
        }
    }
}

#[cfg(test)]
impl OutputConfig {
    /// Non-capturing test config (JSON mode, quiet).
    pub fn for_test() -> Self {
        Self {
            json: true,
            quiet: true,
            captured: None,
        }
    }

    /// Human-mode config that captures all `print_data` calls to the returned buffer.
    pub fn capturing() -> (Self, Arc<Mutex<Vec<String>>>) {
        let buf = Arc::new(Mutex::new(Vec::new()));
        let out = Self {
            json: false,
            quiet: true,
            captured: Some(Arc::clone(&buf)),
        };
        (out, buf)
    }

    /// JSON-mode config that captures all `print_data` calls to the returned buffer.
    pub fn capturing_json() -> (Self, Arc<Mutex<Vec<String>>>) {
        let buf = Arc::new(Mutex::new(Vec::new()));
        let out = Self {
            json: true,
            quiet: true,
            captured: Some(Arc::clone(&buf)),
        };
        (out, buf)
    }
}

/// An error for people: the message, then what to do about it.
fn error_text(error: &ApiError) -> String {
    let message = format!("error: {error}");
    match error.hint() {
        Some(hint) => format!("{message}\n{hint}"),
        None => message,
    }
}

/// Exit codes for agent-friendly error handling.
pub mod exit_codes {
    use super::ApiError;

    pub const SUCCESS: i32 = 0;
    /// General / unexpected error.
    pub const GENERAL_ERROR: i32 = 1;
    /// Config or auth error (missing credentials, bad profile).
    pub const CONFIG_ERROR: i32 = 2;
    /// Resource not found.
    pub const NOT_FOUND: i32 = 3;

    pub fn for_error(e: &ApiError) -> i32 {
        match e {
            ApiError::Auth(_) | ApiError::InvalidInput(_) | ApiError::ConfirmationRequired(_) => {
                CONFIG_ERROR
            }
            ApiError::NotFound(_) => NOT_FOUND,
            ApiError::Conflict(_) => GENERAL_ERROR,
            _ => GENERAL_ERROR,
        }
    }
}

/// Format an ISO 8601 UTC timestamp for human display.
///
/// `"2026-03-29T07:34:19Z"` → `"2026-03-29 07:34"`
/// Strings that don't match the pattern (e.g. `"-"`) are returned unchanged.
pub fn format_timestamp(ts: &str) -> String {
    let inner = ts.strip_suffix('Z').unwrap_or(ts);
    if let Some((date, time)) = inner.split_once('T') {
        let hm = time.get(..5).unwrap_or(time);
        return format!("{date} {hm}");
    }
    ts.to_string()
}

/// Mask a credential string for safe display.
///
/// Keeps the first 6 and last 4 characters for long values so users can
/// verify which credential is in use without exposing the full secret.
/// Short values (≤ 10 chars) are fully obscured.
pub fn mask_credential(s: &str) -> String {
    if s.len() <= 10 {
        return "•".repeat(s.len());
    }
    format!("{}…{}", &s[..6], &s[s.len() - 4..])
}

/// Render a simple two-column key/value block for single-resource output.
pub fn kv_block(pairs: &[(&str, String)]) -> String {
    let max_key = pairs.iter().map(|(k, _)| k.len()).max().unwrap_or(0);
    pairs
        .iter()
        .map(|(k, v)| format!("{:width$}  {}", k, v, width = max_key))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Render a simple table with a header row and data rows.
pub fn table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let col_count = headers.len();
    let mut widths: Vec<usize> = headers.iter().map(|h| h.len()).collect();
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            if i < col_count {
                widths[i] = widths[i].max(cell.len());
            }
        }
    }

    let header_line: String = headers
        .iter()
        .enumerate()
        .map(|(i, h)| format!("{:width$}", h, width = widths[i]))
        .collect::<Vec<_>>()
        .join("  ");

    let sep: String = widths
        .iter()
        .map(|w| "-".repeat(*w))
        .collect::<Vec<_>>()
        .join("  ");

    let data_lines: Vec<String> = rows
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .take(col_count)
                .map(|(i, cell)| format!("{:width$}", cell, width = widths[i]))
                .collect::<Vec<_>>()
                .join("  ")
        })
        .collect();

    let mut out = vec![header_line, sep];
    out.extend(data_lines);
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw_format(args: &[&str], env: Option<&str>) -> OutputFormat {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        OutputFormat::from_raw_args(&args, env)
    }

    #[test]
    fn only_auto_depends_on_the_terminal() {
        for (format, in_terminal, piped) in [
            (OutputFormat::Auto, false, true),
            (OutputFormat::Text, false, false),
            (OutputFormat::Json, true, true),
        ] {
            assert_eq!(format.is_json_for(true), in_terminal);
            assert_eq!(format.is_json_for(false), piped);
        }
    }

    #[test]
    fn raw_args_give_the_format_in_every_spelling() {
        for args in [
            &["zoom", "meetings", "--output", "json"][..],
            &["zoom", "--output=json", "meetings"],
            &["zoom", "-o", "json"],
            &["zoom", "-ojson"],
            &["zoom", "-o=json"],
            &["zoom", "meetings", "--json"],
            &["zoom", "--json", "-o", "text"],
            &["zoom", "-o", "text", "-o", "json"],
            &["zoom", "-o", "--json"],
        ] {
            assert!(raw_format(args, None) == OutputFormat::Json, "{args:?}");
        }
    }

    #[test]
    fn raw_args_win_over_the_environment() {
        let format = raw_format(&["zoom", "-o", "json"], Some("text"));
        assert!(format == OutputFormat::Json);
    }

    #[test]
    fn raw_args_without_a_format_use_the_environment() {
        let args = &["zoom", "meetings"];
        assert!(raw_format(args, Some("text")) == OutputFormat::Text);
        assert!(raw_format(args, Some("json")) == OutputFormat::Json);
    }

    #[test]
    fn raw_args_that_name_no_known_format_mean_auto() {
        for args in [
            &["zoom", "meetings"][..],
            &["zoom", "-o", "xml"],
            &["zoom", "-o"],
            &["zoom", "--", "--json"],
            &["zoom", "-o", "--", "--json"],
        ] {
            assert!(raw_format(args, None) == OutputFormat::Auto, "{args:?}");
        }
    }

    #[test]
    fn kv_block_aligns_keys() {
        let pairs = [("id", "123".into()), ("topic", "Standup".into())];
        let out = kv_block(&pairs);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 2);
        let id_pos = lines[0].find("123").unwrap();
        let topic_pos = lines[1].find("Standup").unwrap();
        assert_eq!(id_pos, topic_pos, "values must be column-aligned");
    }

    #[test]
    fn table_renders_header_and_separator() {
        let headers = ["ID", "TOPIC", "DURATION"];
        let rows = vec![
            vec!["111".into(), "Standup".into(), "15".into()],
            vec!["222".into(), "All Hands".into(), "60".into()],
        ];
        let out = table(&headers, &rows);
        let lines: Vec<&str> = out.lines().collect();
        assert!(lines[0].contains("ID"));
        assert!(lines[0].contains("TOPIC"));
        assert!(lines[1].contains("---"));
        assert!(lines[2].contains("Standup"));
        assert!(lines[3].contains("All Hands"));
    }

    #[test]
    fn table_pads_to_widest_cell() {
        let headers = ["NAME"];
        let rows = vec![vec!["short".into()], vec!["much longer name".into()]];
        let out = table(&headers, &rows);
        let lines: Vec<&str> = out.lines().collect();
        assert!(lines[1].len() >= "much longer name".len());
    }

    #[test]
    fn format_timestamp_formats_iso8601() {
        assert_eq!(format_timestamp("2026-03-29T07:34:19Z"), "2026-03-29 07:34");
        assert_eq!(format_timestamp("2020-04-06T17:15:00Z"), "2020-04-06 17:15");
    }

    #[test]
    fn format_timestamp_passes_through_non_timestamps() {
        assert_eq!(format_timestamp("-"), "-");
        assert_eq!(format_timestamp(""), "");
    }

    #[test]
    fn mask_credential_masks_long_values() {
        assert_eq!(mask_credential("abcdefghijklmnop"), "abcdef…mnop");
    }

    #[test]
    fn mask_credential_dots_short_values() {
        assert_eq!(mask_credential("short"), "•••••");
        assert_eq!(mask_credential(""), "");
    }

    #[test]
    fn exit_codes_for_error_maps_correctly() {
        assert_eq!(
            exit_codes::for_error(&ApiError::Auth("x".into())),
            exit_codes::CONFIG_ERROR
        );
        assert_eq!(
            exit_codes::for_error(&ApiError::NotFound("x".into())),
            exit_codes::NOT_FOUND
        );
        assert_eq!(
            exit_codes::for_error(&ApiError::RateLimit),
            exit_codes::GENERAL_ERROR
        );
        assert_eq!(
            exit_codes::for_error(&ApiError::ConfirmationRequired("x".into())),
            exit_codes::CONFIG_ERROR
        );
    }
}
