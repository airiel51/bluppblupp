use crate::models::TransactionType;
use crate::now_local;
use crate::state::FinanceState;
use chrono::{Duration, NaiveDateTime};
use regex::Regex;

#[derive(Debug, Clone, PartialEq)]
pub struct ParsedQuickLog {
    pub amount: f64,
    pub tx_type: TransactionType,
    pub category_id: String,
    pub bank_account_id: Option<String>,
    pub title: String,
    pub date: NaiveDateTime,
    pub confidence: f64,
    pub detected_entities: Vec<String>,
}

pub struct AiNlpService;

impl AiNlpService {
    /// Deterministic Malaysian/English natural-language transaction parser (1:1 parity with `ai_nlp_service.dart`).
    pub fn parse(input: &str, state: &FinanceState) -> Option<ParsedQuickLog> {
        let raw = input.trim();
        if raw.is_empty() {
            return None;
        }
        let lower = raw.to_lowercase();
        let mut detected_entities = Vec::new();

        // 1. Amount extraction
        let amount_re =
            Regex::new(r"(?i)(?:rm|\$)?\s*([0-9]+(?:[.,][0-9]{1,2})?)\s*(?:rm|ringgit|myr)?")
                .unwrap();
        let mut amount = 0.0_f64;
        if let Some(caps) = amount_re.captures(raw) {
            if let Some(num_str) = caps.get(1) {
                if let Ok(parsed) = num_str.as_str().replace(',', ".").parse::<f64>() {
                    if parsed > 0.0 {
                        amount = parsed;
                        detected_entities.push(format!("Amount: RM {:.2}", amount));
                    }
                }
            }
        }
        if amount <= 0.0 {
            let fallback_re = Regex::new(r"\b(\d+(?:\.\d{1,2})?)\b").unwrap();
            if let Some(caps) = fallback_re.captures(raw) {
                if let Some(num_str) = caps.get(1) {
                    if let Ok(parsed) = num_str.as_str().parse::<f64>() {
                        if parsed > 0.0 {
                            amount = parsed;
                            detected_entities.push(format!("Amount: RM {:.2}", amount));
                        }
                    }
                }
            }
        }

        // 2. Transaction type inference
        const INCOME_KEYWORDS: &[&str] = &[
            "salary",
            "gaji",
            "income",
            "earned",
            "received",
            "got",
            "bonus",
            "freelance",
            "dividend",
            "cashback",
            "profit",
            "claim",
            "refund",
            "inflow",
        ];
        let tx_type = if INCOME_KEYWORDS.iter().any(|k| lower.contains(k)) {
            detected_entities.push("Type: Income".to_string());
            TransactionType::Income
        } else {
            detected_entities.push("Type: Expense".to_string());
            TransactionType::Expense
        };

        // 3. Category inference (exact evaluation order)
        let category_id = match tx_type {
            TransactionType::Income => {
                if ["freelance", "project", "side hustle", "gig"]
                    .iter()
                    .any(|k| lower.contains(k))
                {
                    "freelance"
                } else if ["dividend", "interest", "asnb", "invest"]
                    .iter()
                    .any(|k| lower.contains(k))
                {
                    "dividend"
                } else if ["bonus", "cashback", "reward", "angpow"]
                    .iter()
                    .any(|k| lower.contains(k))
                {
                    "bonus"
                } else {
                    "salary"
                }
            }
            TransactionType::Expense => {
                if [
                    "grab",
                    "petrol",
                    "shell",
                    "petronas",
                    "ron95",
                    "parking",
                    "toll",
                    "tng",
                    "touch n go",
                    "mrt",
                    "lrt",
                    "bus",
                    "fuel",
                    "car service",
                ]
                .iter()
                .any(|k| lower.contains(k))
                {
                    "transport"
                } else if [
                    "shopee", "lazada", "tiktok", "uniqlo", "zara", "shopping", "shoes",
                    "clothes", "keyboard", "gadget", "haul", "buy", "bought",
                ]
                .iter()
                .any(|k| lower.contains(k))
                {
                    "shopping"
                } else if [
                    "netflix",
                    "spotify",
                    "cinema",
                    "movie",
                    "game",
                    "steam",
                    "playstation",
                    "concert",
                    "karaoke",
                    "fun",
                ]
                .iter()
                .any(|k| lower.contains(k))
                {
                    "entertainment"
                } else if [
                    "pasar",
                    "groceries",
                    "grocery",
                    "supermarket",
                    "lotus",
                    "jaya grocer",
                    "village grocer",
                    "aeon",
                    "market",
                    "telur",
                    "beras",
                ]
                .iter()
                .any(|k| lower.contains(k))
                {
                    "groceries"
                } else if [
                    "pharmacy",
                    "clinic",
                    "doctor",
                    "medicine",
                    "panadol",
                    "hospital",
                    "dentist",
                    "watsons",
                    "guardian",
                    "health",
                    "supplement",
                ]
                .iter()
                .any(|k| lower.contains(k))
                {
                    "health"
                } else if [
                    "spaylater",
                    "loan",
                    "repay",
                    "repayment",
                    "instalment",
                    "debt",
                    "hutang",
                    "bayar hutang",
                    "car loan",
                ]
                .iter()
                .any(|k| lower.contains(k))
                {
                    "loan_repay"
                } else if [
                    "tnb",
                    "electric",
                    "water",
                    "unifi",
                    "maxis",
                    "celcom",
                    "digi",
                    "bill",
                    "wifi",
                    "rent",
                    "sewa",
                    "utilities",
                ]
                .iter()
                .any(|k| lower.contains(k))
                {
                    "utilities"
                } else if [
                    "lunch",
                    "dinner",
                    "breakfast",
                    "makan",
                    "coffee",
                    "kopi",
                    "starbucks",
                    "zus",
                    "mcd",
                    "kfc",
                    "burger",
                    "tea",
                    "nasi",
                    "ayam",
                    "food",
                    "cafe",
                    "boba",
                    "biscuit",
                ]
                .iter()
                .any(|k| lower.contains(k))
                {
                    "food"
                } else {
                    "other_exp"
                }
            }
        }
        .to_string();
        detected_entities.push(format!("Category: {}", category_id));

        // 4. Bank account extraction
        let mut bank_account_id = None;
        if !state.bank_accounts.is_empty() {
            let mb_word_re = Regex::new(r"(?i)\b(mb|mae)\b").unwrap();
            let matched = if ["cimb", "red bank", "cimbclicks"]
                .iter()
                .any(|k| lower.contains(k))
            {
                state
                    .bank_accounts
                    .iter()
                    .find(|b| b.name.to_lowercase().contains("cimb"))
            } else if lower.contains("maybank")
                || lower.contains("yellow")
                || mb_word_re.is_match(&lower)
            {
                state
                    .bank_accounts
                    .iter()
                    .find(|b| b.name.to_lowercase().contains("maybank"))
            } else if ["islam", "bank islam", "green"]
                .iter()
                .any(|k| lower.contains(k))
            {
                state
                    .bank_accounts
                    .iter()
                    .find(|b| b.name.to_lowercase().contains("islam"))
            } else {
                None
            };
            let target = matched.unwrap_or(&state.bank_accounts[0]);
            bank_account_id = Some(target.id.clone());
            detected_entities.push(format!("Account: {}", target.name));
        }

        // 5. Date extraction
        let now = now_local();
        let date = if lower.contains("yesterday") || lower.contains("semalam") {
            detected_entities.push("Date: Yesterday".to_string());
            now - Duration::days(1)
        } else {
            detected_entities.push("Date: Today".to_string());
            now
        };

        // 6. Merchant / Title extraction
        let mut cleaned = amount_re.replace_all(raw, " ").to_string();
        let bank_words_re =
            Regex::new(r"(?i)\b(maybank|cimb|bank islam|islam|cash|wallet)\b").unwrap();
        cleaned = bank_words_re.replace_all(&cleaned, " ").to_string();

        const STOPWORDS: &[&str] = &[
            "spent",
            "paid",
            "bought",
            "bought for",
            "spent on",
            "spent rm",
            "paid rm",
            "received",
            "got",
            "earned",
            "for",
            "with",
            "using",
            "at",
            "on",
            "semalam",
            "yesterday",
        ];
        for sw in STOPWORDS {
            let pattern = format!(r"(?i)\b{}\b", regex::escape(sw));
            if let Ok(re) = Regex::new(&pattern) {
                cleaned = re.replace_all(&cleaned, " ").to_string();
            }
        }
        let ws_re = Regex::new(r"\s+").unwrap();
        let cleaned = ws_re.replace_all(&cleaned, " ").trim().to_string();

        let title = if cleaned.len() > 2 {
            let mut chars = cleaned.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => state.get_category_by_id(&category_id).name,
            }
        } else {
            state.get_category_by_id(&category_id).name
        };

        let confidence = if amount > 0.0 { 0.95 } else { 0.60 };

        Some(ParsedQuickLog {
            amount,
            tx_type,
            category_id,
            bank_account_id,
            title,
            date,
            confidence,
            detected_entities,
        })
    }
}
