use chrono::{Datelike, NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransactionType {
    Expense,
    Income,
}

impl TransactionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            TransactionType::Expense => "expense",
            TransactionType::Income => "income",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        if s.eq_ignore_ascii_case("income") {
            TransactionType::Income
        } else {
            TransactionType::Expense
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BurnRadarZone {
    Safe,
    Caution,
    Over,
}

/// Convert ARGB32 color integer (e.g. 0xFFFFB800) to uppercase Flutter/Supabase string ("0xFFFFB800").
pub fn argb_to_hex_string(argb: u32) -> String {
    format!("0x{:08X}", argb)
}

/// Convert ARGB32 color integer to CSS `#RRGGBB` string.
pub fn argb_to_css_hex(argb: u32) -> String {
    let r = (argb >> 16) & 0xFF;
    let g = (argb >> 8) & 0xFF;
    let b = argb & 0xFF;
    format!("#{:02X}{:02X}{:02X}", r, g, b)
}

/// Convert ARGB32 color integer + custom alpha (0.0..=1.0) to CSS `rgba(r, g, b, a)`.
pub fn argb_to_css_rgba(argb: u32, alpha: f64) -> String {
    let r = (argb >> 16) & 0xFF;
    let g = (argb >> 8) & 0xFF;
    let b = argb & 0xFF;
    format!("rgba({}, {}, {}, {:.3})", r, g, b, alpha.clamp(0.0, 1.0))
}

/// Parse Flutter/Supabase `0xAARRGGBB` or `#RRGGBB` color string into ARGB32 u32.
pub fn parse_color_hex(raw: Option<&str>, default_argb: u32) -> u32 {
    let Some(s) = raw else {
        return default_argb;
    };
    let trimmed = s.trim();
    if let Some(stripped) = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
    {
        u32::from_str_radix(stripped, 16).unwrap_or(default_argb)
    } else if let Some(stripped) = trimmed.strip_prefix('#') {
        if stripped.len() == 6 {
            u32::from_str_radix(stripped, 16)
                .map(|rgb| 0xFF00_0000 | rgb)
                .unwrap_or(default_argb)
        } else {
            u32::from_str_radix(stripped, 16).unwrap_or(default_argb)
        }
    } else {
        trimmed.parse::<u32>().unwrap_or(default_argb)
    }
}

/// Returns the number of calendar days in `(year, month)` (1-indexed month 1..=12).
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = if month >= 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let first_of_next = NaiveDate::from_ymd_opt(next_year, next_month, 1)
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(year, 1, 1).unwrap());
    let last_of_cur = first_of_next.pred_opt().unwrap_or(first_of_next);
    last_of_cur.day()
}

/// Format NaiveDateTime as local wall-clock ISO-8601 without timezone offset
/// (matches Dart's `DateTime.toIso8601String()` and keeps iOS Scriptable widget UTC-date parity).
pub fn format_wall_iso(dt: NaiveDateTime) -> String {
    dt.format("%Y-%m-%dT%H:%M:%S%.3f").to_string()
}

/// Parse ISO-8601 strings (with or without `Z` / `+00:00` offset) into NaiveDateTime preserving
/// the wall-clock date/time components just like Dart's `DateTime.tryParse` + Scriptable's UTC fields.
pub fn parse_wall_iso(raw: &str) -> Option<NaiveDateTime> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S%.f") {
        return Some(dt);
    }
    if let Ok(dt) = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%d %H:%M:%S%.f") {
        return Some(dt);
    }
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(trimmed) {
        // Keep the wall-clock fields from the parsed RFC3339 timestamp (UTC components if +00:00).
        return Some(dt.naive_utc());
    }
    // Handle space-separated Postgres TIMESTAMPTZ like "2026-10-19 14:30:00+00" or "+00:00"
    let normalized = trimmed.replace(' ', "T");
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&normalized) {
        return Some(dt.naive_utc());
    }
    if normalized.ends_with("+00") {
        let with_mins = format!("{}:00", normalized);
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(&with_mins) {
            return Some(dt.naive_utc());
        }
    }
    if let Ok(d) = NaiveDate::parse_from_str(&trimmed[..trimmed.len().min(10)], "%Y-%m-%d") {
        return d.and_hms_opt(0, 0, 0);
    }
    None
}

/// Formats `YYYY-MM` key for subscription payment tracking.
pub fn subscription_month_key(date: NaiveDate) -> String {
    format!("{:04}-{:02}", date.year(), date.month())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CategoryItem {
    pub id: String,
    pub name: String,
    /// Material Symbols Rounded ligature name (e.g. "restaurant", "shopping_bag")
    pub icon: String,
    pub color: u32,
    pub tx_type: TransactionType,
}

impl CategoryItem {
    pub fn default_categories() -> Vec<CategoryItem> {
        vec![
            CategoryItem {
                id: "bank_transfer".into(),
                name: "Bank Transfer & Top-Up".into(),
                icon: "swap_horiz".into(),
                color: 0xFF00B4D8,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "withdrawal".into(),
                name: "Cash & Withdrawal".into(),
                icon: "money_off".into(),
                color: 0xFFFF922B,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "food".into(),
                name: "Food & Dining".into(),
                icon: "restaurant".into(),
                color: 0xFFFF6B6B,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "transport".into(),
                name: "Transport & Petrol".into(),
                icon: "directions_car".into(),
                color: 0xFF4D96FF,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "shopping".into(),
                name: "Shopping & E-Commerce".into(),
                icon: "shopping_bag".into(),
                color: 0xFFFF76AC,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "utilities".into(),
                name: "Bills & Utilities".into(),
                icon: "receipt_long".into(),
                color: 0xFF9D4EDD,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "entertainment".into(),
                name: "Entertainment & Subs".into(),
                icon: "play_circle".into(),
                color: 0xFF6C5CE7,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "groceries".into(),
                name: "Groceries & Market".into(),
                icon: "local_grocery_store".into(),
                color: 0xFFFFAA00,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "health".into(),
                name: "Health & Pharmacy".into(),
                icon: "local_hospital".into(),
                color: 0xFF00B894,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "loan_repay".into(),
                name: "ShopeePay & Loan Repayment".into(),
                icon: "payments".into(),
                color: 0xFFFF5252,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "investment_deposit".into(),
                name: "Investment & Savings".into(),
                icon: "savings".into(),
                color: 0xFF00E5FF,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "other_exp".into(),
                name: "Other Expense".into(),
                icon: "category".into(),
                color: 0xFF78909C,
                tx_type: TransactionType::Expense,
            },
            CategoryItem {
                id: "salary".into(),
                name: "Monthly Salary".into(),
                icon: "account_balance_wallet".into(),
                color: 0xFF00D09C,
                tx_type: TransactionType::Income,
            },
            CategoryItem {
                id: "freelance".into(),
                name: "Freelance & Side Hustle".into(),
                icon: "laptop_mac".into(),
                color: 0xFF00B4D8,
                tx_type: TransactionType::Income,
            },
            CategoryItem {
                id: "dividend".into(),
                name: "Investment & Dividends".into(),
                icon: "trending_up".into(),
                color: 0xFF55E6C1,
                tx_type: TransactionType::Income,
            },
            CategoryItem {
                id: "bonus".into(),
                name: "Bonus & Cashback".into(),
                icon: "card_giftcard".into(),
                color: 0xFFFFC048,
                tx_type: TransactionType::Income,
            },
        ]
    }

    pub fn fallback_general() -> CategoryItem {
        CategoryItem {
            id: "other".into(),
            name: "General".into(),
            icon: "category".into(),
            color: 0xFF9E9E9E,
            tx_type: TransactionType::Expense,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BankColorPreset {
    pub name: &'static str,
    pub color: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BankAccount {
    pub id: String,
    pub name: String,
    pub account_number: String,
    pub balance: f64,
    pub color: u32,
    pub icon: String,
}

impl BankAccount {
    pub const COLOR_PRESETS: &'static [BankColorPreset] = &[
        BankColorPreset { name: "Maybank Yellow", color: 0xFFFFC000 },
        BankColorPreset { name: "CIMB Red", color: 0xFFED1C24 },
        BankColorPreset { name: "Bank Islam Ruby", color: 0xFF991B1B },
        BankColorPreset { name: "RHB Royal Blue", color: 0xFF0067B1 },
        BankColorPreset { name: "GXBank Violet", color: 0xFF8B5CF6 },
        BankColorPreset { name: "Touch 'n Go Cyan", color: 0xFF0284C7 },
        BankColorPreset { name: "Aeon Electric Purple", color: 0xFF9333EA },
        BankColorPreset { name: "Public Bank Crimson", color: 0xFFDC2626 },
        BankColorPreset { name: "Hong Leong Cherry", color: 0xFFB91C1C },
        BankColorPreset { name: "AmBank Rose", color: 0xFFE11D48 },
        BankColorPreset { name: "Emerald Green", color: 0xFF10B981 },
        BankColorPreset { name: "Deep Teal", color: 0xFF0D9488 },
        BankColorPreset { name: "Amber Gold", color: 0xFFF59E0B },
        BankColorPreset { name: "Coral Rose", color: 0xFFF43F5E },
        BankColorPreset { name: "Electric Indigo", color: 0xFF6366F1 },
    ];

    pub fn guess_color(bank_name: &str) -> u32 {
        let lower = bank_name.to_lowercase();
        if lower.contains("maybank") || lower.contains("harimau") {
            0xFFFFC000
        } else if lower.contains("cimb") {
            0xFFED1C24
        } else if lower.contains("islam") || lower.contains("muamalat") {
            0xFF991B1B
        } else if lower.contains("rhb") {
            0xFF0067B1
        } else if lower.contains("gx") || lower.contains("gxbank") {
            0xFF8B5CF6
        } else if lower.contains("touch") || lower.contains("tng") {
            0xFF0284C7
        } else if lower.contains("aeon") {
            0xFF9333EA
        } else if lower.contains("public") {
            0xFFDC2626
        } else if lower.contains("hong leong") || lower.contains("hlb") {
            0xFFB91C1C
        } else if lower.contains("ambank") {
            0xFFE11D48
        } else if lower.contains("grab") {
            0xFF10B981
        } else if lower.contains("boost") {
            0xFFF43F5E
        } else if lower.contains("uob") {
            0xFF0284C7
        } else if lower.contains("ocbc") {
            0xFFDC2626
        } else if lower.contains("standard") || lower.contains("scb") {
            0xFF0D9488
        } else {
            0xFF10B981
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvestmentItem {
    pub id: String,
    pub name: String,
    pub institution: String,
    pub balance: f64,
    pub return_rate_annual: f64,
    pub notes: String,
    pub icon: String,
    pub color: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoanItem {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub total_loan: f64,
    pub remaining_balance: f64,
    pub monthly_installment: f64,
    pub due_day_of_month: u32,
    pub icon: String,
    pub color: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransactionItem {
    pub id: String,
    pub title: String,
    pub amount: f64,
    pub tx_type: TransactionType,
    pub category_id: String,
    pub date: NaiveDateTime,
    pub bank_account_id: String,
    pub note: Option<String>,
    pub is_transfer: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlannedExpense {
    pub id: String,
    pub title: String,
    pub amount: f64,
    pub category_id: String,
    pub date: NaiveDateTime,
    pub is_recurring: bool,
    pub is_paid: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecurringExpense {
    pub id: String,
    pub title: String,
    pub amount: f64,
    pub category_id: String,
    pub bank_account_id: String,
    pub day_of_month: u32,
    pub start_date: NaiveDateTime,
    pub is_active: bool,
    pub auto_post: bool,
    pub last_paid_month: Option<String>,
    pub last_transaction_id: Option<String>,
    pub note: Option<String>,
    pub created_at: NaiveDateTime,
}

impl RecurringExpense {
    /// Clamps `day_of_month` to the valid range of days for `month_ref`'s year & month.
    pub fn due_date_for(&self, month_ref: NaiveDate) -> NaiveDate {
        let max_day = days_in_month(month_ref.year(), month_ref.month());
        let day = self.day_of_month.clamp(1, max_day);
        NaiveDate::from_ymd_opt(month_ref.year(), month_ref.month(), day).unwrap_or(month_ref)
    }

    pub fn is_paid_for(&self, month_ref: NaiveDate) -> bool {
        self.last_paid_month.as_deref() == Some(subscription_month_key(month_ref).as_str())
    }

    pub fn started_by_date(&self, today: NaiveDate) -> bool {
        self.start_date.date() <= today
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WishlistItem {
    pub id: String,
    pub title: String,
    pub cost: f64,
    pub category_id: String,
    pub added_date: NaiveDateTime,
    pub ai_verdict: String,
    pub ai_reason: String,
    pub avoided: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DailyExpenseGroup {
    pub date: NaiveDateTime,
    pub total_expense: f64,
    pub items: Vec<TransactionItem>,
}

impl DailyExpenseGroup {
    pub fn label(&self, today: NaiveDate) -> String {
        let group_day = self.date.date();
        let diff = (today - group_day).num_days();
        if diff == 0 {
            "Today".to_string()
        } else if diff == 1 {
            "Yesterday".to_string()
        } else {
            let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
            let months = [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ];
            let dow = days[(group_day.weekday().num_days_from_monday() as usize).min(6)];
            let mon = months[((group_day.month().saturating_sub(1)) as usize).min(11)];
            format!("{}, {} {}", dow, group_day.day(), mon)
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WeeklyExpenseGroup {
    pub week_index: usize,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub total_expense: f64,
    /// Index 0 = Monday .. 6 = Sunday
    pub daily_spending: [f64; 7],
    pub items: Vec<TransactionItem>,
}

impl WeeklyExpenseGroup {
    pub fn label(&self) -> String {
        match self.week_index {
            0 => "This Week".to_string(),
            1 => "Last Week".to_string(),
            n => format!("{} Weeks Ago", n),
        }
    }

    pub fn date_range_formatted(&self) -> String {
        let months = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let sm = months[((self.start_date.month().saturating_sub(1)) as usize).min(11)];
        let em = months[((self.end_date.month().saturating_sub(1)) as usize).min(11)];
        format!(
            "{} {} \u{2013} {} {}",
            self.start_date.day(),
            sm,
            self.end_date.day(),
            em
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MonthlyExpenseGroup {
    pub year: i32,
    pub month: u32,
    pub total_expense: f64,
    pub category_breakdown: HashMap<String, f64>,
    pub items: Vec<TransactionItem>,
}

impl MonthlyExpenseGroup {
    pub fn label(&self) -> String {
        let months = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        let mon = months[((self.month.saturating_sub(1)) as usize).min(11)];
        format!("{} {}", mon, self.year)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AiFinancialDiagnosis {
    pub archetype: String,
    pub title: String,
    pub subtitle: String,
    pub confidence: String,
    pub diagnosis_summary: String,
    pub traits: Vec<String>,
    pub level_up_action: String,
    pub badge_color: u32,
    pub icon: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AiSafeToSpendRadar {
    pub safe_daily_allowance: f64,
    pub spent_today: f64,
    pub safe_buffer_remaining_today: f64,
    pub days_remaining_in_month: u32,
    pub upcoming_committed_spending: f64,
    pub uncommitted_liquid_pool: f64,
    pub zone: BurnRadarZone,
    pub projected_month_end_surplus: f64,
    pub status_headline: String,
    pub status_advice: String,
    pub zone_color: u32,
    pub zone_icon: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharacterAvatarPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub icon: &'static str,
    pub colors: [u32; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonogramGradient {
    pub name: &'static str,
    pub colors: [u32; 2],
}

pub const CHARACTER_AVATAR_PRESETS: &[CharacterAvatarPreset] = &[
    CharacterAvatarPreset {
        id: "dolphin",
        name: "Blupp Dolphin",
        subtitle: "Agile & Intelligent",
        icon: "bubble_chart",
        colors: [0xFF00E5FF, 0xFF00897B],
    },
    CharacterAvatarPreset {
        id: "shark",
        name: "Apex Shark",
        subtitle: "Market Predator",
        icon: "sailing",
        colors: [0xFF1E3A8A, 0xFF3B82F6],
    },
    CharacterAvatarPreset {
        id: "lion",
        name: "Wealth Lion",
        subtitle: "King of Capital",
        icon: "military_tech",
        colors: [0xFFF59E0B, 0xFFB45309],
    },
    CharacterAvatarPreset {
        id: "bull",
        name: "Market Bull",
        subtitle: "Unstoppable Momentum",
        icon: "trending_up",
        colors: [0xFF10B981, 0xFF047857],
    },
    CharacterAvatarPreset {
        id: "diamond",
        name: "Diamond Hands",
        subtitle: "Unwavering Conviction",
        icon: "diamond",
        colors: [0xFF06B6D4, 0xFF3B82F6],
    },
    CharacterAvatarPreset {
        id: "crown",
        name: "Financial Sovereign",
        subtitle: "Independent & Sovereign",
        icon: "workspace_premium",
        colors: [0xFFFFD700, 0xFFD97706],
    },
    CharacterAvatarPreset {
        id: "falcon",
        name: "Falcon Vision",
        subtitle: "Sharp Strategic Eyes",
        icon: "flight_takeoff",
        colors: [0xFF8B5CF6, 0xFF5B21B6],
    },
    CharacterAvatarPreset {
        id: "phoenix",
        name: "Fire Phoenix",
        subtitle: "Resilient Compounding",
        icon: "local_fire_department",
        colors: [0xFFFF5722, 0xFFBE123C],
    },
    CharacterAvatarPreset {
        id: "robot",
        name: "AI Cyborg",
        subtitle: "Algorithmic Precision",
        icon: "smart_toy",
        colors: [0xFF14B8A6, 0xFF4F46E5],
    },
    CharacterAvatarPreset {
        id: "fox",
        name: "Tactical Fox",
        subtitle: "Resourceful & Savvy",
        icon: "psychology",
        colors: [0xFFFB923C, 0xFFC2410C],
    },
    CharacterAvatarPreset {
        id: "owl",
        name: "Wise Owl",
        subtitle: "Long-term Thinker",
        icon: "visibility",
        colors: [0xFF6366F1, 0xFF312E81],
    },
    CharacterAvatarPreset {
        id: "rocket",
        name: "Crypto Pioneer",
        subtitle: "Hyper-Growth Hunter",
        icon: "rocket_launch",
        colors: [0xFFEC4899, 0xFF9D174D],
    },
];

pub const MONOGRAM_GRADIENTS: &[MonogramGradient] = &[
    MonogramGradient {
        name: "Emerald Mint",
        colors: [0xFF00D09C, 0xFF00897B],
    },
    MonogramGradient {
        name: "Electric Cyan",
        colors: [0xFF00E5FF, 0xFF0284C7],
    },
    MonogramGradient {
        name: "Cosmic Purple",
        colors: [0xFFA855F7, 0xFF6366F1],
    },
    MonogramGradient {
        name: "Sunset Amber",
        colors: [0xFFF59E0B, 0xFFEA580C],
    },
    MonogramGradient {
        name: "Neon Rose",
        colors: [0xFFF43F5E, 0xFFE11D48],
    },
    MonogramGradient {
        name: "Ocean Blue",
        colors: [0xFF3B82F6, 0xFF1D4ED8],
    },
    MonogramGradient {
        name: "Cyber Indigo",
        colors: [0xFF6366F1, 0xFF1E1B4B],
    },
    MonogramGradient {
        name: "Titanium Slate",
        colors: [0xFF475569, 0xFF0F172A],
    },
];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UserProfileRecord {
    pub id: String,
    pub full_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub profile_image: Option<String>,
    pub avatar_url: Option<String>,
    pub notifications_enabled: Option<bool>,
    pub biometrics_enabled: Option<bool>,
    pub monthly_budget: Option<f64>,
    pub category_budgets: Option<HashMap<String, f64>>,
}
