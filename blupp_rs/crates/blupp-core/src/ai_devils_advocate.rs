use crate::models::days_in_month;
use crate::now_local;
use crate::state::FinanceState;
use chrono::{Datelike, Duration};
use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DevilsAdvocateCardData {
    pub price: f64,
    pub work_hours: String,
    pub future_value: f64,
    pub allowance_drop: String,
    pub new_daily: f64,
    pub item: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DevilsAdvocateResponse {
    pub text: String,
    pub current_price: f64,
    pub current_item: String,
    pub card_data: DevilsAdvocateCardData,
    pub suggested_chips: Vec<String>,
    pub is_real_ai: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatHistoryTurn {
    pub is_user: bool,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeminiFomoRecommendation {
    pub title: String,
    pub tag: String,
    pub desc: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeminiFomoEvaluationResult {
    pub verdict_title: String,
    pub verdict_type: String, // "danger" | "warning" | "safe"
    pub advice_text: String,
    pub why_not_need: String,
    pub regret_score: i32,
    pub recommendations: Vec<GeminiFomoRecommendation>,
    pub is_real_ai: bool,
}

pub struct AiDevilsAdvocateEngine;

impl AiDevilsAdvocateEngine {
    /// Extracts `(item, price, work_hours, future_value_10yr, allowance_drop_pct, new_daily)` for any message.
    pub fn analyze_metrics(
        user_message: &str,
        state: &FinanceState,
        current_item: Option<&str>,
        current_price: Option<f64>,
    ) -> DevilsAdvocateCardData {
        let lower = user_message.to_lowercase();
        let balance_left = state.spending_balance_left();
        let monthly_income = if state.total_income_this_month() > 0.0 {
            state.total_income_this_month()
        } else {
            4500.0
        };
        let hourly_wage = (monthly_income / 160.0).clamp(15.0, 500.0);

        let mut price = current_price.unwrap_or(150.0);
        let price_re =
            Regex::new(r"(?i)(?:rm|\$)?\s*([0-9]+(?:[.,][0-9]{1,2})?)\s*(?:rm|ringgit|myr|k)?")
                .unwrap();
        if let Some(caps) = price_re.captures(&lower) {
            if let Some(m) = caps.get(1) {
                if let Ok(parsed) = m.as_str().replace(',', ".").parse::<f64>() {
                    if parsed > 0.0 {
                        price = parsed;
                        if lower.contains('k') && price < 100.0 {
                            price *= 1000.0;
                        }
                    }
                }
            }
        }

        let mut item = current_item
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("this item")
            .to_string();

        if item == "this item" {
            let item_re = Regex::new(
                r"(?i)(?:buy|get|purchase|want|craving)\s+(?:a|an|the)?\s*([a-zA-Z0-9\s\-]+?)(?:\s+for|\s+at|\s+rm|\s+\$|\s+cost|\?|\.|$)",
            )
            .unwrap();
            if let Some(caps) = item_re.captures(user_message) {
                if let Some(m) = caps.get(1) {
                    let candidate = m.as_str().trim();
                    if !candidate.is_empty() && candidate.len() < 40 {
                        item = candidate.to_string();
                    }
                }
            }
        }

        let work_hours = format!("{:.1}", price / hourly_wage);
        let future_value = price * 1.08_f64.powi(10);
        let allowance_drop = if state.monthly_spending_budget > 0.0 {
            format!("{:.1}", (price / state.monthly_spending_budget) * 100.0)
        } else {
            "25.0".to_string()
        };
        let remaining_days = state.days_remaining_in_month();
        let new_daily = if balance_left > price && remaining_days > 0 {
            (balance_left - price) / (remaining_days as f64)
        } else {
            0.0
        };

        DevilsAdvocateCardData {
            price,
            work_hours,
            future_value,
            allowance_drop,
            new_daily,
            item,
        }
    }

    /// Pure-Rust 8-branch offline Devil's Advocate response generator (exact parity with `ai_devils_advocate_engine.dart`).
    pub fn generate_response(
        user_message: &str,
        state: &FinanceState,
        current_item: Option<&str>,
        current_price: Option<f64>,
    ) -> DevilsAdvocateResponse {
        let lower = user_message.to_lowercase();
        let name = if state.user_name.trim().is_empty() {
            "man"
        } else {
            state.user_name.trim()
        };
        let balance_left = state.spending_balance_left();
        let daily_allowance = state.ai_safe_to_spend_radar().safe_daily_allowance;
        let remaining_days = state.days_remaining_in_month();
        let card = Self::analyze_metrics(user_message, state, current_item, current_price);
        let price = card.price;
        let item = card.item.clone();
        let fmt = |v: f64| state.format_currency(v);

        let (text, suggested_chips) = if [
            "spaylater",
            "paylater",
            "installment",
            "atome",
            "bulan",
            "monthly payment",
            "split payment",
            "0%",
        ]
        .iter()
        .any(|k| lower.contains(k))
        {
            let monthly_slice = price / 6.0;
            (
                format!(
                    "⚠️ **The BNPL Trap Alert, {}!**\n\nSplitting {} into {} / month doesn't make '{}' cheaper—it just locks your future paychecks into dead weight before you even earn them.\n\n• **Hidden Cost:** One missed cycle triggers late penalties and eats into your {} daily runway.\n• **Real Test:** If it hurts to pay {} upfront today, BNPL is disguising an unaffordable purchase.",
                    name,
                    fmt(price),
                    fmt(monthly_slice),
                    item,
                    fmt(daily_allowance),
                    fmt(price)
                ),
                vec![
                    "What if I buy second-hand instead?".into(),
                    "I'll wait for next paycheck".into(),
                    "Fine, put it on 30-day cooldown".into(),
                    "Is there a zero-cost alternative?".into(),
                ],
            )
        } else if [
            "sale",
            "discount",
            "promo",
            "voucher",
            "off",
            "murah",
            "deal",
            "ending soon",
            "tamat",
        ]
        .iter()
        .any(|k| lower.contains(k))
        {
            (
                format!(
                    "⏳ **The Marketer's Scarcity Illusion!**\n\nFlash sales, payday vouchers, and countdown timers are engineered to hijack your prefrontal cortex before you do the math.\n\n• **Cold Truth:** Spending {} on something you didn't plan to buy yesterday isn't 'saving money'—it's losing **{}** today.\n• **Fact:** Shopee/Lazada run 4.4, 5.5, and Payday promos every single month. This deal will return.",
                    fmt(price),
                    fmt(price)
                ),
                vec![
                    "I actually need it for work/study".into(),
                    "Can I afford it with my current balance?".into(),
                    "Alright, add to 30-day wishlist".into(),
                    "What would this grow to if invested?".into(),
                ],
            )
        } else if [
            "work",
            "productivity",
            "kerja",
            "study",
            "career",
            "invest in myself",
            "office",
            "laptop",
            "need it for",
        ]
        .iter()
        .any(|k| lower.contains(k))
        {
            let roi_target = price * 1.5;
            (
                format!(
                    "💼 **The 'Productivity Rationalization' Test!**\n\nCalling '{}' a work upgrade feels responsible, so let's test it like a CFO:\n\n• **90-Day ROI Bar:** Will this directly generate at least **{}** in new income or save 20+ billable hours within 90 days?\n• **Time Trade:** Right now it costs **{} hours** of your real working life.",
                    item,
                    fmt(roi_target),
                    card.work_hours
                ),
                vec![
                    "What if I find a cheaper alternative?".into(),
                    "Can I split the cost with someone?".into(),
                    "I'll put it on 30-day cooldown".into(),
                    "How bad is my remaining allowance?".into(),
                ],
            )
        } else if [
            "stress",
            "deserve",
            "penat",
            "tired",
            "treat",
            "reward",
            "bad day",
            "self care",
            "healing",
        ]
        .iter()
        .any(|k| lower.contains(k))
        {
            (
                format!(
                    "🫂 **I Hear You, {} — But Retail Therapy is a Scam!**\n\nYou've been carrying a heavy load, and wanting relief makes total sense. Still, checkout dopamine fades in 15 minutes—while dropping your daily allowance to **{} / day** creates real stress for the next {} days.\n\n• **Better Reward:** Take a real walk, call a friend, or enjoy a small guilt-free treat instead of burning **{}**.",
                    name,
                    fmt(card.new_daily),
                    remaining_days,
                    fmt(price)
                ),
                vec![
                    "You're right, I was just stressed".into(),
                    "Add to 30-day cooldown instead".into(),
                    "What if I spend only RM 30 on food?".into(),
                    "Show me my investment growth instead".into(),
                ],
            )
        } else if [
            "maggi",
            "skip meal",
            "cut food",
            "puasa",
            "save next week",
            "eat less",
            "diet",
        ]
        .iter()
        .any(|k| lower.contains(k))
        {
            (
                format!(
                    "🍜 **Don't Do The 'Maggi Diet' Bargain, {}!**\n\nTrading real meals and health for '{}' is a classic impulse trap. Your body needs nourishment more than a shiny box.\n\n• **Opportunity Cost:** Investing that **{}** at 8% grows to **{}** in 10 years—zero instant noodles required.",
                    name,
                    item,
                    fmt(price),
                    fmt(card.future_value)
                ),
                vec![
                    "Haha guilty as charged! Put in cooldown".into(),
                    "What if I buy second-hand?".into(),
                    "How much would this earn in ASNB?".into(),
                    "Okay, let me wait 30 days".into(),
                ],
            )
        } else if [
            "second hand",
            "used",
            "carousell",
            "refurbished",
            "terpakai",
            "cheaper",
        ]
        .iter()
        .any(|k| lower.contains(k))
        {
            let discounted = price * 0.55;
            let savings = price - discounted;
            let monthly_income = if state.total_income_this_month() > 0.0 {
                state.total_income_this_month()
            } else {
                4500.0
            };
            let hourly_wage = (monthly_income / 160.0).clamp(15.0, 500.0);
            let reduced_hours = discounted / hourly_wage;
            (
                format!(
                    "🔍 **Smart Shift! Second-Hand Evaluation:**\n\nBuying '{}' pre-loved around **{}** saves you **{}** immediately and cuts the work cost down to **{:.1} hours**.\n\n• **72-Hour Rule:** Bookmark the listing and sleep on it for 3 days—if you still genuinely need it, you win twice.",
                    item,
                    fmt(discounted),
                    fmt(savings),
                    reduced_hours
                ),
                vec![
                    "Deal! Put in 72-hour cooldown".into(),
                    "Add to 30-Day Wishlist".into(),
                    "How does this affect my daily budget?".into(),
                ],
            )
        } else if [
            "fine", "okay", "ok", "you win", "cooldown", "wishlist", "agree", "betul", "setuju",
            "wait", "cancel",
        ]
        .iter()
        .any(|k| lower.contains(k))
        {
            (
                format!(
                    "🎉 **Victory! You Just Defeated Retail FOMO, {}!**\n\nWalking away from '{}' just protected **{}** in your account and preserved **{}** of 10-year compounding potential.\n\n• Tap below to lock it into your 30-Day Cooldown chamber.",
                    name,
                    item,
                    fmt(price),
                    fmt(card.future_value)
                ),
                vec![
                    "🛡️ Lock into 30-Day Cooldown".into(),
                    "Evaluate another temptation".into(),
                    "Show my Safe-to-Spend runway".into(),
                ],
            )
        } else if price > balance_left && balance_left > 0.0 {
            let overdraft = price - balance_left;
            (
                format!(
                    "🚨 **STOP! Balance Sheet Overdraft Warning!**\n\nBuying '{}' ({}) exceeds your remaining monthly budget ({}) by **{}** with **{} days** still left in the month.\n\n• **Work Cost:** **{} hours** of your time.\n• **Compounding Loss:** Invested at 8%, this becomes **{}** in 10 years.",
                    item,
                    fmt(price),
                    fmt(balance_left),
                    fmt(overdraft),
                    remaining_days,
                    card.work_hours,
                    fmt(card.future_value)
                ),
                vec![
                    "It's on a limited-time flash sale!".into(),
                    "Can I buy it using SPayLater?".into(),
                    "I need this for work productivity".into(),
                    "I had a stressful day, I deserve it".into(),
                ],
            )
        } else if price >= 300.0 {
            (
                format!(
                    "🥊 **Hold up {}! Let's Talk Facts About '{}':**\n\n• **Budget Hit:** {} consumes **{}%** of your monthly budget and drops your daily allowance from **{}** to **{} / day**.\n• **Life Energy:** That's **{} hours** of work.\n• **10-Year Compounding (8% ASNB/EPF):** **{}**.",
                    name,
                    item,
                    fmt(price),
                    card.allowance_drop,
                    fmt(daily_allowance),
                    fmt(card.new_daily),
                    card.work_hours,
                    fmt(card.future_value)
                ),
                vec![
                    "It's on a limited-time flash sale!".into(),
                    "Can I buy it using SPayLater?".into(),
                    "I need this for work productivity".into(),
                    "I had a stressful day, I deserve it".into(),
                ],
            )
        } else {
            (
                format!(
                    "🧐 **Let's Reality-Check '{}' ({}):**\n\nSmall impulse buys feel harmless individually, yet they create death by a thousand papercuts.\n\n• **Work Cost:** **{} hours** of your time.\n• **10-Year Growth @ 8%:** **{}**.\n• **Remaining Daily Runway:** **{} / day** if you buy it.",
                    item,
                    fmt(price),
                    card.work_hours,
                    fmt(card.future_value),
                    fmt(card.new_daily)
                ),
                vec![
                    "It's on a limited-time flash sale!".into(),
                    "Can I buy it using SPayLater?".into(),
                    "I need this for work productivity".into(),
                    "I had a stressful day, I deserve it".into(),
                ],
            )
        };

        DevilsAdvocateResponse {
            text,
            current_price: price,
            current_item: item,
            card_data: card,
            suggested_chips,
            is_real_ai: false,
        }
    }

    /// Builds system + user prompts for live Gemini Devil's Advocate / Kamalia chat.
    pub fn build_chat_prompts(
        user_message: &str,
        state: &FinanceState,
        card: &DevilsAdvocateCardData,
        history: &[ChatHistoryTurn],
    ) -> (String, String) {
        let user_name = if state.user_name.trim().is_empty() {
            "friend"
        } else {
            state.user_name.trim()
        };
        let balance_left = state.spending_balance_left();
        let days_remaining = state.days_remaining_in_month();
        let daily_allowance = state.ai_safe_to_spend_radar().safe_daily_allowance;
        let fmt = |v: f64| state.format_currency(v);

        let system_instruction = format!(
            "You are Blupp's 'ANTI-FOMO AI Devil's Advocate'. Help {user_name} pause before impulse spending using empathy and crisp financial math.\n\
            LIVE USER FINANCIAL FACTS:\n\
            - Discretionary spending balance left: {bal}\n\
            - Days remaining in month: {days}\n\
            - Current safe daily allowance: {daily}\n\
            - Item under discussion: {item} ({price})\n\
            - Equivalent work hours: {hrs} hrs\n\
            - 10-year 8% investment opportunity cost: {fv}\n\
            - Projected new daily allowance if bought: {new_daily}\n\
            FORMATTING RULES:\n\
            - Keep response concise (2-3 short paragraphs), NO markdown ### headers, use • bullets and **bold** for key figures.\n\
            - At the very end of your response, include exactly 4 short follow-up chips inside:\n\
            <<<CHIPS\n\
            [\"Option 1\", \"Option 2\", \"Option 3\", \"Option 4\"]\n\
            CHIPS>>>",
            user_name = user_name,
            bal = fmt(balance_left),
            days = days_remaining,
            daily = fmt(daily_allowance),
            item = card.item,
            price = fmt(card.price),
            hrs = card.work_hours,
            fv = fmt(card.future_value),
            new_daily = fmt(card.new_daily),
        );

        let mut prompt = String::new();
        let start = history.len().saturating_sub(6);
        for turn in &history[start..] {
            if turn.is_user {
                prompt.push_str("User: ");
            } else {
                prompt.push_str("AI Devil's Advocate: ");
            }
            prompt.push_str(&turn.text);
            prompt.push('\n');
        }
        prompt.push_str("User: ");
        prompt.push_str(user_message);
        prompt.push_str("\nAI Devil's Advocate:");

        (system_instruction, prompt)
    }

    /// Parses a raw Gemini chat reply, extracting `<<<CHIPS [...] CHIPS>>>` and stripping markdown headings.
    pub fn parse_gemini_chat_reply(
        raw_reply: &str,
        card: DevilsAdvocateCardData,
    ) -> DevilsAdvocateResponse {
        let chips_re = Regex::new(r"(?s)<<<CHIPS\s*(\[.*?\])\s*CHIPS>>>").unwrap();
        let mut suggested_chips: Vec<String> = Vec::new();
        let mut cleaned_text = raw_reply.to_string();

        if let Some(caps) = chips_re.captures(raw_reply) {
            if let Some(json_part) = caps.get(1) {
                if let Ok(parsed) = serde_json::from_str::<Vec<String>>(json_part.as_str()) {
                    suggested_chips = parsed.into_iter().take(4).collect();
                }
            }
            cleaned_text = chips_re.replace_all(raw_reply, "").trim().to_string();
        }

        if suggested_chips.is_empty() {
            suggested_chips = vec![
                "What if I find a cheaper option?".into(),
                "I'll put it on 30-day cooldown".into(),
                "Can I buy it using installment?".into(),
                "Fine, you win! I'll skip it".into(),
            ];
        }

        let heading_re = Regex::new(r"(?m)^#{1,6}\s+").unwrap();
        cleaned_text = heading_re.replace_all(&cleaned_text, "").trim().to_string();

        DevilsAdvocateResponse {
            text: cleaned_text,
            current_price: card.price,
            current_item: card.item.clone(),
            card_data: card,
            suggested_chips,
            is_real_ai: true,
        }
    }

    /// Offline deterministic FOMO purchase evaluation (1:1 parity with `GeminiService.evaluateFomoPurchase` fallback).
    pub fn evaluate_fomo_offline(
        item_name: &str,
        entered_cost: f64,
        urgency_option: &str,
        state: &FinanceState,
    ) -> GeminiFomoEvaluationResult {
        let user_name = if state.user_name.trim().is_empty() {
            "Saver"
        } else {
            state.user_name.trim()
        };
        let now = now_local();
        let dim = days_in_month(now.year(), now.month());
        let remaining_days = dim.saturating_sub(now.day()).clamp(1, 31);
        let current_balance = state.spending_balance_left();
        let projected_balance = current_balance - entered_cost;
        let old_daily = if current_balance > 0.0 {
            current_balance / (remaining_days as f64)
        } else {
            0.0
        };
        let new_daily = if projected_balance > 0.0 {
            projected_balance / (remaining_days as f64)
        } else {
            0.0
        };
        let monthly_income = if state.total_income_this_month() > 0.0 {
            state.total_income_this_month()
        } else {
            4500.0
        };
        let hourly_wage = (monthly_income / 160.0).clamp(15.0, 500.0);
        let work_hours = entered_cost / hourly_wage;
        let ten_year_compound = entered_cost * 1.08_f64.powi(10);
        let fmt = |v: f64| state.format_currency(v);

        let (verdict_type, verdict_title, advice_text) = if projected_balance < 0.0 {
            (
                "danger".to_string(),
                "🛑 CRITICAL OVER-BUDGET ALERT!".to_string(),
                format!(
                    "{}, buying '{}' ({}) puts you {} over your monthly spending budget with {} days still remaining.",
                    user_name,
                    item_name,
                    fmt(entered_cost),
                    fmt(projected_balance.abs()),
                    remaining_days
                ),
            )
        } else if entered_cost > current_balance * 0.35 || new_daily < 25.0 {
            (
                "warning".to_string(),
                "⚠️ HEAVY DENT IN DAILY ALLOWANCE".to_string(),
                format!(
                    "{}, '{}' cuts your daily allowance from {} to {} / day for the next {} days.",
                    user_name,
                    item_name,
                    fmt(old_daily),
                    fmt(new_daily),
                    remaining_days
                ),
            )
        } else {
            (
                "safe".to_string(),
                "✅ WITHIN BUDGET: APPROVED".to_string(),
                format!(
                    "{}, '{}' fits inside your budget, leaving {} / day across the remaining {} days.",
                    user_name,
                    item_name,
                    fmt(new_daily),
                    remaining_days
                ),
            )
        };

        let mut regret_score = 70;
        if urgency_option.contains("TikTok") {
            regret_score = 88;
        }
        if urgency_option.contains("Flash Sale") {
            regret_score = 84;
        }
        if urgency_option.contains("Friends") {
            regret_score = 79;
        }
        if urgency_option.contains("Stressed") {
            regret_score = 74;
        }
        if urgency_option.contains("Actually Need") {
            regret_score = 24;
        }

        let why_not_need = format!(
            "• **Life Energy:** Costs {:.1} hours of your working time.\n• **Opportunity Cost:** Invested at 8% for 10 years, {} becomes {}.\n• **Trigger Check:** '{}' often peaks within 24 hours and fades after 72 hours.",
            work_hours,
            fmt(entered_cost),
            fmt(ten_year_compound),
            urgency_option
        );

        let recommendations = vec![
            GeminiFomoRecommendation {
                title: "72-Hour Anti-FOMO Cooling Chamber".into(),
                tag: "Neuroscience Protocol".into(),
                desc: "Park this item on your 30-day wishlist for 72 hours before deciding.".into(),
            },
            GeminiFomoRecommendation {
                title: "Smart & Cheaper Alternatives".into(),
                tag: "Value Optimization".into(),
                desc: format!(
                    "Look for a pre-loved or 50% cheaper option near {} to keep your runway intact.",
                    fmt(entered_cost * 0.5)
                ),
            },
        ];

        GeminiFomoEvaluationResult {
            verdict_title,
            verdict_type,
            advice_text,
            why_not_need,
            regret_score,
            recommendations,
            is_real_ai: false,
        }
    }

    /// Builds system + user prompts for `GeminiService::evaluate_fomo_purchase`.
    pub fn build_fomo_eval_prompts(
        item_name: &str,
        entered_cost: f64,
        urgency_option: &str,
        state: &FinanceState,
    ) -> (String, String) {
        let user_name = if state.user_name.trim().is_empty() {
            "Saver"
        } else {
            state.user_name.trim()
        };
        let now = now_local();
        let dim = days_in_month(now.year(), now.month());
        let remaining_days = dim.saturating_sub(now.day()).clamp(1, 31);
        let current_balance = state.spending_balance_left();
        let projected_balance = current_balance - entered_cost;
        let old_daily = if current_balance > 0.0 {
            current_balance / (remaining_days as f64)
        } else {
            0.0
        };
        let new_daily = if projected_balance > 0.0 {
            projected_balance / (remaining_days as f64)
        } else {
            0.0
        };
        let monthly_income = if state.total_income_this_month() > 0.0 {
            state.total_income_this_month()
        } else {
            4500.0
        };
        let hourly_wage = (monthly_income / 160.0).clamp(15.0, 500.0);
        let work_hours = entered_cost / hourly_wage;
        let ten_year_compound = entered_cost * 1.08_f64.powi(10);
        let upcoming_planned: f64 = state
            .planned_expenses
            .iter()
            .filter(|p| !p.is_paid && p.date > now - Duration::days(1))
            .map(|p| p.amount)
            .sum();
        let monthly_loans: f64 = state.loans.iter().map(|l| l.monthly_installment).sum();
        let fmt = |v: f64| state.format_currency(v);

        let system = "You are Blupp's Real Anti-FOMO AI Intelligence Engine. Return STRICT raw JSON with NO markdown code fences:\n\
        {\"verdictTitle\": \"emoji + title\", \"verdictType\": \"danger\"|\"warning\"|\"safe\", \"adviceText\": \"2-3 sentences addressing user by name\", \"whyNotNeed\": \"bulleted markdown points\", \"regretScore\": 10-99, \"recommendations\": [{\"title\": \"...\", \"tag\": \"...\", \"desc\": \"...\"}]}".to_string();

        let user = format!(
            "User: {user_name}\nBase Currency: {cur}\nItem Temptation: {item}\nCost: {cost}\nUrgency Trigger: {urg}\n\
            Current Discretionary Spending Balance: {bal}\nProjected Balance if Bought: {proj}\nDays Remaining in Month: {days}\n\
            Daily Allowance Drop: {old_d} -> {new_d}\nMonthly Committed Loans: {loans}\nUpcoming Calendar Bills: {planned}\n\
            Equivalent Work Hours: {hrs:.1} hrs\n10-Year Opportunity Cost @ 8%: {fv}",
            user_name = user_name,
            cur = state.base_currency,
            item = item_name,
            cost = fmt(entered_cost),
            urg = urgency_option,
            bal = fmt(current_balance),
            proj = fmt(projected_balance),
            days = remaining_days,
            old_d = fmt(old_daily),
            new_d = fmt(new_daily),
            loans = fmt(monthly_loans),
            planned = fmt(upcoming_planned),
            hrs = work_hours,
            fv = fmt(ten_year_compound),
        );

        (system, user)
    }

    /// Parses raw JSON returned by Gemini for FOMO evaluation (strips optional markdown fences).
    pub fn parse_fomo_eval_json(raw: &str) -> Option<GeminiFomoEvaluationResult> {
        let mut cleaned = raw.trim().to_string();
        if cleaned.starts_with("```") {
            if let Some(first_nl) = cleaned.find('\n') {
                cleaned = cleaned[first_nl + 1..].to_string();
            }
        }
        if cleaned.ends_with("```") {
            cleaned = cleaned[..cleaned.len() - 3].trim().to_string();
        }
        let val: serde_json::Value = serde_json::from_str(&cleaned).ok()?;
        let verdict_title = val
            .get("verdictTitle")
            .and_then(|v| v.as_str())
            .unwrap_or("⚠️ IMPULSE CHECK")
            .to_string();
        let verdict_type = val
            .get("verdictType")
            .and_then(|v| v.as_str())
            .unwrap_or("warning")
            .to_string();
        let advice_text = val
            .get("adviceText")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let why_not_need = val
            .get("whyNotNeed")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let regret_score = val
            .get("regretScore")
            .and_then(|v| v.as_i64())
            .unwrap_or(75)
            .clamp(10, 99) as i32;
        let recommendations = val
            .get("recommendations")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .map(|item| GeminiFomoRecommendation {
                        title: item
                            .get("title")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Cooling Period")
                            .to_string(),
                        tag: item
                            .get("tag")
                            .and_then(|v| v.as_str())
                            .unwrap_or("Psychological Protocol")
                            .to_string(),
                        desc: item
                            .get("desc")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default();

        Some(GeminiFomoEvaluationResult {
            verdict_title,
            verdict_type,
            advice_text,
            why_not_need,
            regret_score,
            recommendations,
            is_real_ai: true,
        })
    }
}
