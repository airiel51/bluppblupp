use crate::models::{days_in_month, TransactionType};
use crate::now_local;
use crate::state::FinanceState;
use chrono::{Datelike, NaiveDate, Weekday};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub struct MonthlyFlowPoint {
    pub label: String,
    pub year: i32,
    pub month: u32,
    pub income: f64,
    pub outcome: f64,
    pub is_current: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnalyticsInsight {
    pub tag: String,
    pub title: String,
    pub body: String,
    pub metric: String,
    pub icon: String,
    pub accent: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InsightsSnapshot {
    pub elapsed_days: u32,
    pub days_in_month: u32,
    pub remaining_days_analytics: u32,
    pub daily_allowance: f64,
    pub on_track: bool,
    pub avg_daily_spend: f64,
    pub no_spend_days: u32,
    pub savings_rate: Option<f64>,
    pub headline: String,
    pub summary: String,
    pub insights: Vec<AnalyticsInsight>,
    pub general_notes: Vec<AnalyticsInsight>,
}

fn shift_month(year: i32, month: u32, offset_back: u32) -> (i32, u32) {
    let total = year * 12 + (month as i32 - 1) - (offset_back as i32);
    let new_year = total.div_euclid(12);
    let new_month = (total.rem_euclid(12) + 1) as u32;
    (new_year, new_month)
}

/// Builds the 6-month income/outcome cashflow wave series (oldest -> current month).
pub fn build_six_month_flow(state: &FinanceState) -> Vec<MonthlyFlowPoint> {
    build_six_month_flow_at(state, now_local().date())
}

pub fn build_six_month_flow_at(state: &FinanceState, today: NaiveDate) -> Vec<MonthlyFlowPoint> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut points = Vec::with_capacity(6);
    for offset in (0..=5u32).rev() {
        let (y, m) = shift_month(today.year(), today.month(), offset);
        let ref_date = NaiveDate::from_ymd_opt(y, m, 1).unwrap_or(today);
        let income = state.total_income_for_month(ref_date);
        let outcome = state.total_expenses_for_month(ref_date);
        points.push(MonthlyFlowPoint {
            label: MONTHS[((m.saturating_sub(1)) as usize).min(11)].to_string(),
            year: y,
            month: m,
            income,
            outcome,
            is_current: offset == 0,
        });
    }
    points
}

/// The 3 timeless habit notes shown at the bottom of the Analytics > Insights tab.
pub fn general_notes() -> Vec<AnalyticsInsight> {
    vec![
        AnalyticsInsight {
            tag: "EVERYDAY HABIT".into(),
            title: "Try the 24-hour pause on non-essentials".into(),
            body: "Waiting a day before checking out filters out most impulse buys without feeling restrictive.".into(),
            metric: "24h rule".into(),
            icon: "hourglass_bottom".into(),
            accent: 0xFFE58545,
        },
        AnalyticsInsight {
            tag: "QUIET LEAKS".into(),
            title: "Review recurring bills once a quarter".into(),
            body: "Small monthly subscriptions add up silently. Pausing one unused service compounds all year.".into(),
            metric: "Quick win".into(),
            icon: "autorenew".into(),
            accent: 0xFFC87860,
        },
        AnalyticsInsight {
            tag: "BUFFER".into(),
            title: "Expect a few irregular weeks each month".into(),
            body: "Car servicing, annual renewals, and gifts cluster unpredictably—keeping a light monthly cushion prevents budget stress.".into(),
            metric: "Stay steady".into(),
            icon: "shield".into(),
            accent: 0xFFF0A24B,
        },
    ]
}

/// Computes the complete Analytics > Insights tab snapshot (1:1 parity with `analytics_screen.dart`).
pub fn build_insights_snapshot(state: &FinanceState) -> InsightsSnapshot {
    build_insights_snapshot_at(state, now_local().date())
}

pub fn build_insights_snapshot_at(state: &FinanceState, today: NaiveDate) -> InsightsSnapshot {
    let dim = days_in_month(today.year(), today.month());
    let elapsed_days = today.day().clamp(1, dim);
    let remaining_days_analytics = dim.saturating_sub(today.day()).clamp(1, 31);
    let total_expense = state.total_expenses_for_month(today);
    let total_income = state.total_income_for_month(today);
    let budget = state.monthly_spending_budget;
    let spending_left = (budget - total_expense).max(0.0);
    let daily_allowance = spending_left / (remaining_days_analytics as f64);
    let on_track = daily_allowance > 40.0;

    let month_expenses: Vec<_> = state
        .transactions
        .iter()
        .filter(|t| {
            t.tx_type == TransactionType::Expense
                && !state.is_transfer_or_top_up(t)
                && t.date.year() == today.year()
                && t.date.month() == today.month()
        })
        .collect();

    let active_spend_days: HashSet<u32> = month_expenses.iter().map(|t| t.date.day()).collect();
    let no_spend_days = elapsed_days.saturating_sub(active_spend_days.len() as u32);
    let avg_daily_spend = total_expense / (elapsed_days as f64);
    let savings_rate = if total_income > 0.0 {
        Some((((total_income - total_expense) / total_income) * 100.0).clamp(-999.0, 100.0))
    } else {
        None
    };

    let (headline, summary) = if total_expense <= 0.0 && total_income <= 0.0 {
        (
            "A clean slate for the month".to_string(),
            "Log your first expense or income to unlock live pacing and personalized takeaways."
                .to_string(),
        )
    } else if budget > 0.0 {
        let used_pct = (total_expense / budget) * 100.0;
        let month_progress_pct = ((elapsed_days as f64 / dim as f64) * 100.0).round();
        if used_pct > 100.0 {
            (
                "Running a bit above your monthly plan".to_string(),
                format!(
                    "You've used {:.0}% of your {} monthly budget on day {} of {}.",
                    used_pct,
                    state.format_currency(budget),
                    elapsed_days,
                    dim
                ),
            )
        } else if used_pct <= month_progress_pct + 5.0 {
            (
                "Your pace is looking steady".to_string(),
                format!(
                    "You've used {:.0}% of your budget with {} days left—well aligned with the calendar.",
                    used_pct, remaining_days_analytics
                ),
            )
        } else {
            (
                "Spending is slightly ahead of the calendar".to_string(),
                format!(
                    "You're at {:.0}% of your budget while {:.0}% through the month. Lighter days ahead will rebalance cleanly.",
                    used_pct, month_progress_pct
                ),
            )
        }
    } else if savings_rate.map(|r| r >= 20.0).unwrap_or(false) {
        (
            "Healthy breathing room this month".to_string(),
            format!(
                "You're keeping {:.0}% of this month's income after expenses.",
                savings_rate.unwrap_or(0.0)
            ),
        )
    } else {
        (
            "Your monthly snapshot at a glance".to_string(),
            format!(
                "You've spent {} across {} expense entries this month.",
                state.format_currency(total_expense),
                month_expenses.len()
            ),
        )
    };

    let flow_points = build_six_month_flow_at(state, today);
    let mut insights = Vec::new();

    // 1. TOP DRIVER
    let mut breakdown: Vec<(String, f64)> = state.category_expense_breakdown().into_iter().collect();
    breakdown.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    if total_expense > 0.0 {
        if let Some((cat_id, amount)) = breakdown.first() {
            let cat = state.get_category_by_id(cat_id);
            let share_pct = (amount / total_expense) * 100.0;
            let (title, body) = if share_pct >= 40.0 {
                (
                    format!("{} leads your month", cat.name),
                    format!(
                        "{} accounts for {:.0}% ({}) of this month's spending. Trimming even 10% here moves the needle most.",
                        cat.name,
                        share_pct,
                        state.format_currency(*amount)
                    ),
                )
            } else {
                (
                    format!("Balanced mix, led by {}", cat.name),
                    format!(
                        "Your top category is {} at {:.0}% ({}), showing a healthy spread across categories.",
                        cat.name,
                        share_pct,
                        state.format_currency(*amount)
                    ),
                )
            };
            insights.push(AnalyticsInsight {
                tag: "TOP DRIVER".into(),
                title,
                body,
                metric: format!("{:.0}%", share_pct),
                icon: cat.icon,
                accent: cat.color,
            });
        }
    }

    // 2. RHYTHM (Weekend vs Weekday)
    if month_expenses.len() >= 2 {
        let mut weekend_days = 0u32;
        let mut weekday_days = 0u32;
        for d in 1..=elapsed_days {
            if let Some(date) = NaiveDate::from_ymd_opt(today.year(), today.month(), d) {
                if matches!(date.weekday(), Weekday::Sat | Weekday::Sun) {
                    weekend_days += 1;
                } else {
                    weekday_days += 1;
                }
            }
        }
        let weekend_spend: f64 = month_expenses
            .iter()
            .filter(|t| matches!(t.date.weekday(), Weekday::Sat | Weekday::Sun))
            .map(|t| t.amount)
            .sum();
        let weekday_spend: f64 = month_expenses
            .iter()
            .filter(|t| !matches!(t.date.weekday(), Weekday::Sat | Weekday::Sun))
            .map(|t| t.amount)
            .sum();
        if weekend_days > 0 && weekday_days > 0 {
            let avg_wknd = weekend_spend / (weekend_days as f64);
            let avg_wkdy = weekday_spend / (weekday_days as f64);
            if avg_wknd > 0.0 && avg_wkdy > 0.0 {
                let ratio = avg_wknd / avg_wkdy;
                if ratio >= 1.25 {
                    insights.push(AnalyticsInsight {
                        tag: "RHYTHM".into(),
                        title: "Weekends cost noticeably more".into(),
                        body: format!(
                            "You average {} on weekend days vs {} on weekdays—a {:.1}x weekend lift.",
                            state.format_currency(avg_wknd),
                            state.format_currency(avg_wkdy),
                            ratio
                        ),
                        metric: format!("{:.1}x wknd", ratio),
                        icon: "weekend".into(),
                        accent: 0xFFC87860,
                    });
                } else if ratio <= 0.75 {
                    insights.push(AnalyticsInsight {
                        tag: "RHYTHM".into(),
                        title: "Weekdays carry most of your spend".into(),
                        body: format!(
                            "Your weekday average ({}) outpaces weekends ({})—likely commute, lunches, or work bills.",
                            state.format_currency(avg_wkdy),
                            state.format_currency(avg_wknd)
                        ),
                        metric: format!("{:.1}x wkdy", 1.0 / ratio),
                        icon: "work_outline".into(),
                        accent: 0xFFE58545,
                    });
                }
            }
        }
    }

    // 3. HABIT (No-Spend Days)
    if elapsed_days >= 3 && no_spend_days > 0 && !month_expenses.is_empty() {
        let pct_no_spend = ((no_spend_days as f64 / elapsed_days as f64) * 100.0).round() as u32;
        let (title, body) = if pct_no_spend >= 35 {
            (
                format!("{} no-spend days logged", no_spend_days),
                format!(
                    "You kept spending at zero on {}% of days so far—a strong habit for staying effortlessly under budget.",
                    pct_no_spend
                ),
            )
        } else {
            (
                format!("{} quiet no-spend days so far", no_spend_days),
                "Adding even one extra zero-spend day per week noticeably widens your end-of-month surplus.".into(),
            )
        };
        insights.push(AnalyticsInsight {
            tag: "HABIT".into(),
            title,
            body,
            metric: format!("{}d", no_spend_days),
            icon: "spa".into(),
            accent: 0xFFE58545,
        });
    }

    // 4. LITTLE THINGS (Small Purchases)
    if month_expenses.len() >= 4 && total_expense > 0.0 {
        let avg_tx = total_expense / (month_expenses.len() as f64);
        let small_threshold = (avg_tx * 0.75).max(15.0).min(50.0);
        let small_txs: Vec<_> = month_expenses
            .iter()
            .filter(|t| t.amount > 0.0 && t.amount <= small_threshold)
            .collect();
        if small_txs.len() >= 3 {
            let small_sum: f64 = small_txs.iter().map(|t| t.amount).sum();
            insights.push(AnalyticsInsight {
                tag: "LITTLE THINGS".into(),
                title: format!("{} small purchases added up", small_txs.len()),
                body: format!(
                    "Purchases under {} quietly totaled {} ({:.0}% of your monthly spend).",
                    state.format_currency(small_threshold),
                    state.format_currency(small_sum),
                    (small_sum / total_expense) * 100.0
                ),
                metric: state.format_currency(small_sum),
                icon: "local_cafe".into(),
                accent: 0xFFF0A24B,
            });
        }
    }

    // 5. STANDOUT (Biggest Single Purchase)
    if month_expenses.len() >= 2 && total_expense > 0.0 {
        if let Some(largest) = month_expenses.iter().reduce(|a, b| {
            if a.amount >= b.amount {
                a
            } else {
                b
            }
        }) {
            let pct = (largest.amount / total_expense) * 100.0;
            if pct >= 20.0 {
                insights.push(AnalyticsInsight {
                    tag: "STANDOUT".into(),
                    title: format!("Largest purchase: {}", largest.title),
                    body: format!(
                        "This single entry makes up {:.0}% ({}) of your monthly spending so far.",
                        pct,
                        state.format_currency(largest.amount)
                    ),
                    metric: state.format_currency(largest.amount),
                    icon: "star".into(),
                    accent: 0xFFC87860,
                });
            }
        }
    }

    // 6. TREND (Month-over-Month)
    if flow_points.len() >= 2 {
        let prev = &flow_points[flow_points.len() - 2];
        if prev.outcome > 0.0 && total_expense > 0.0 {
            let projected = (total_expense / (elapsed_days as f64)) * (dim as f64);
            let diff_pct = ((projected - prev.outcome) / prev.outcome) * 100.0;
            if diff_pct.abs() >= 8.0 {
                let lower = diff_pct < 0.0;
                insights.push(AnalyticsInsight {
                    tag: "TREND".into(),
                    title: if lower {
                        format!("Pacing lower than {}", prev.label)
                    } else {
                        format!("Pacing higher than {}", prev.label)
                    },
                    body: format!(
                        "At your current daily rate, this month projects to {} vs {} in {}.",
                        state.format_currency(projected),
                        state.format_currency(prev.outcome),
                        prev.label
                    ),
                    metric: format!("{:+.0}%", diff_pct),
                    icon: if lower {
                        "trending_down".into()
                    } else {
                        "trending_up".into()
                    },
                    accent: if lower { 0xFFE58545 } else { 0xFFE06652 },
                });
            }
        }
    }

    // 7. FIXED COSTS (Recurring Bills)
    let recurring_total = state.monthly_recurring_total();
    if recurring_total > 0.0 {
        let baseline = if budget > 0.0 {
            budget
        } else if total_income > 0.0 {
            total_income
        } else {
            total_expense
        };
        let share_str = if baseline > 0.0 {
            let pct = ((recurring_total / baseline) * 100.0).clamp(0.0, 999.0);
            format!("{:.0}%", pct)
        } else {
            state.format_currency(recurring_total)
        };
        insights.push(AnalyticsInsight {
            tag: "FIXED COSTS".into(),
            title: format!("{} in active monthly bills", state.format_currency(recurring_total)),
            body: format!(
                "{} recurring subscriptions commit {} of your monthly baseline automatically.",
                state.active_recurring_expenses().len(),
                share_str
            ),
            metric: share_str,
            icon: "event_repeat".into(),
            accent: 0xFFC87860,
        });
    }

    // 8. WIN (Impulse Saves)
    let avoided_count = state.fomo_wishlist.iter().filter(|w| w.avoided).count();
    if avoided_count > 0 && state.total_fomo_saved > 0.0 {
        insights.push(AnalyticsInsight {
            tag: "WIN".into(),
            title: format!("Saved {} from impulse buys", state.format_currency(state.total_fomo_saved)),
            body: format!(
                "You paused and resisted {} tempting purchases with Kamalia—money kept directly in your net worth.",
                avoided_count
            ),
            metric: state.format_currency(state.total_fomo_saved),
            icon: "verified".into(),
            accent: 0xFFE58545,
        });
    }

    InsightsSnapshot {
        elapsed_days,
        days_in_month: dim,
        remaining_days_analytics,
        daily_allowance,
        on_track,
        avg_daily_spend,
        no_spend_days,
        savings_rate,
        headline,
        summary,
        insights,
        general_notes: general_notes(),
    }
}
