use crate::ai_nlp::{AiNlpService, ParsedQuickLog};
use crate::state::FinanceState;
use regex::Regex;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum ShortcutParseOutcome {
    OpenQuickLog,
    TransactionDetected {
        parsed: ParsedQuickLog,
        raw_text: String,
    },
    None,
}

pub struct IosShortcutParser;

impl IosShortcutParser {
    fn parse_query_map(query: &str) -> HashMap<String, String> {
        let mut map = HashMap::new();
        let trimmed = query.trim_start_matches('?');
        for pair in trimmed.split('&') {
            if pair.is_empty() {
                continue;
            }
            let mut split = pair.splitn(2, '=');
            let key = split.next().unwrap_or("").trim();
            if key.is_empty() {
                continue;
            }
            let raw_val = split.next().unwrap_or("");
            let decoded = urlencoding::decode(&raw_val.replace('+', " "))
                .map(|c| c.into_owned())
                .unwrap_or_else(|_| raw_val.to_string());
            map.insert(key.to_lowercase(), decoded);
        }
        map
    }

    /// Parses a full URL (`blupp://...` or `https://.../?...` or `/#/?...`) for iOS Shortcuts & quick-log links.
    pub fn parse_url(url: &str, state: &FinanceState) -> ShortcutParseOutcome {
        let trimmed = url.trim();
        if trimmed.is_empty() {
            return ShortcutParseOutcome::None;
        }

        // Split fragment first
        let (before_hash, fragment) = match trimmed.split_once('#') {
            Some((a, b)) => (a, Some(b)),
            None => (trimmed, None),
        };
        let (path_part, query_part) = match before_hash.split_once('?') {
            Some((a, b)) => (a, Some(b)),
            None => (before_hash, None),
        };

        let mut params = query_part.map(Self::parse_query_map).unwrap_or_default();
        if let Some(frag) = fragment {
            if let Some((_, frag_q)) = frag.split_once('?') {
                for (k, v) in Self::parse_query_map(frag_q) {
                    params.entry(k).or_insert(v);
                }
            }
        }

        let is_blupp_scheme = path_part.to_lowercase().starts_with("blupp://");
        let action = params
            .get("action")
            .or_else(|| params.get("open"))
            .map(|s| s.to_lowercase());

        let should_open_quick_log = matches!(action.as_deref(), Some("add") | Some("quick"))
            || params.contains_key("add")
            || params.contains_key("quick")
            || (is_blupp_scheme
                && (path_part.eq_ignore_ascii_case("blupp://add")
                    || path_part.to_lowercase().ends_with("/add")));

        if should_open_quick_log {
            return ShortcutParseOutcome::OpenQuickLog;
        }

        let mut text = if is_blupp_scheme {
            params
                .get("text")
                .or_else(|| params.get("log"))
                .or_else(|| params.get("content"))
                .or_else(|| params.get("msg"))
                .cloned()
        } else {
            params
                .get("log")
                .or_else(|| params.get("text"))
                .or_else(|| params.get("content"))
                .or_else(|| params.get("msg"))
                .cloned()
        };

        if text.is_none() && is_blupp_scheme {
            if let Some(after_scheme) = path_part.strip_prefix("blupp://") {
                if let Some((_, sub_path)) = after_scheme.split_once('/') {
                    if !sub_path.is_empty() && !sub_path.eq_ignore_ascii_case("add") {
                        text = Some(
                            urlencoding::decode(sub_path)
                                .map(|c| c.into_owned())
                                .unwrap_or_else(|_| sub_path.to_string()),
                        );
                    }
                }
            }
        }

        if let Some(raw_text) = text {
            let clean = raw_text.trim().to_string();
            if !clean.is_empty() {
                if let Some(parsed) = AiNlpService::parse(&clean, state) {
                    if parsed.amount > 0.0 {
                        return ShortcutParseOutcome::TransactionDetected {
                            parsed,
                            raw_text: clean,
                        };
                    }
                }
            }
        }

        ShortcutParseOutcome::None
    }

    /// Evaluates copied clipboard text for bank SMS / DuitNow notifications (`checkClipboardForTransaction`).
    pub fn parse_clipboard_auto(text: &str, state: &FinanceState) -> Option<ParsedQuickLog> {
        let clean = text.trim();
        if clean.is_empty() {
            return None;
        }
        let has_amount = Regex::new(r"(?i)(?:rm|\$|myr)?\s*\d+(?:[.,]\d{1,2})?")
            .unwrap()
            .is_match(clean);
        let has_bank_kw = Regex::new(
            r"(?i)(duitnow|transfer|paid|maybank|cimb|tng|touch\s*n\s*go|shopeepay|grabpay|debit|credit|purchase|bayaran|transaksi)",
        )
        .unwrap()
        .is_match(clean);

        if has_amount && (has_bank_kw || clean.len() < 80) {
            let parsed = AiNlpService::parse(clean, state)?;
            if parsed.amount > 0.0 {
                return Some(parsed);
            }
        }
        None
    }
}
