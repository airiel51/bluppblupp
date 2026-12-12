pub mod ai_config;
pub mod ai_devils_advocate;
pub mod ai_nlp;
pub mod ai_receipt;
pub mod analytics;
pub mod currency;
pub mod formatted_text;
pub mod models;
pub mod shortcuts;
pub mod state;

pub use ai_config::AiConfig;
pub use ai_devils_advocate::{
    AiDevilsAdvocateEngine, ChatHistoryTurn, DevilsAdvocateCardData, DevilsAdvocateResponse,
    GeminiFomoEvaluationResult, GeminiFomoRecommendation,
};
pub use ai_nlp::{AiNlpService, ParsedQuickLog};
pub use ai_receipt::{AiReceiptScannerService, ScannedReceiptResult};
pub use analytics::{
    build_insights_snapshot, build_six_month_flow, general_notes, AnalyticsInsight,
    InsightsSnapshot, MonthlyFlowPoint,
};
pub use currency::{CurrencyInfo, CurrencyManager};
pub use formatted_text::{
    parse_formatted_blocks, strip_markdown, FormattedBlock, FormattedSpan,
};
pub use models::*;
pub use shortcuts::{IosShortcutParser, ShortcutParseOutcome};
pub use state::FinanceState;

use chrono::{Local, NaiveDateTime};

/// Current local wall-clock NaiveDateTime (works on both native and wasm32 via chrono wasmbind).
pub fn now_local() -> NaiveDateTime {
    Local::now().naive_local()
}

/// Current epoch milliseconds (for generating unique IDs matching Dart's millisecondsSinceEpoch).
pub fn now_epoch_millis() -> i64 {
    Local::now().timestamp_millis()
}
