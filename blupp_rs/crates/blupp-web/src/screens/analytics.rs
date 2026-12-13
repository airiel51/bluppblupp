use crate::components::charts::{CategoryDonutChart, DonutSlice, SixMonthWaveChart};
use crate::components::ui::{AmountText, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal, ActiveOverlay};
use blupp_core::*;
use leptos::prelude::*;

fn to_sentence_case(raw: &str) -> String {
    let lower = raw.trim().to_lowercase();
    let mut chars = lower.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

/// Analytics and Insights Screen.
#[component]
pub fn AnalyticsScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let filter_idx = RwSignal::new(0usize); // 0=All, 1=Income, 2=Outcome, 3=Savings, 4=Insights

    let flow_points = Signal::derive(move || ctx.finance.with(build_six_month_flow));
    let callout_text = Signal::derive(move || {
        ctx.finance.with(|s| {
            if filter_idx.get() == 2 {
                s.format_currency(s.total_expenses_this_month())
            } else {
                s.format_currency(s.total_income_this_month())
            }
        })
    });

    view! {
        <div class="blupp-page-narrow">
            <div class="row-between gap-sm mb-md">
                <h1 style="font-size:var(--text-2xl);font-weight:700;letter-spacing:-0.025em;">"Analytics"</h1>
                <button
                    type="button"
                    class="btn-icon"
                    aria-label="Category budgets"
                    on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                >
                    <MatIcon name="tune" size=20 />
                </button>
            </div>

            // 5 Filter Tabs
            <div class="b-segmented mb-md" role="tablist" aria-label="Analytics view">
                {["All", "Income", "Outcome", "Savings", "Insights"].into_iter().enumerate().map(|(i, lbl)| view! {
                    <button
                        type="button"
                        role="tab"
                        aria-selected=move || filter_idx.get() == i
                        class=move || if filter_idx.get() == i { "b-seg-btn active" } else { "b-seg-btn" }
                        on:click=move |_| filter_idx.set(i)
                    >
                        {lbl}
                    </button>
                }).collect_view()}
            </div>

            {move || {
                let idx = filter_idx.get();
                ctx.finance.with(|s| {

                if idx == 4 {
                    let snap = build_insights_snapshot(s);
                    // INSIGHTS TAB
                    return view! {
                        <div class="col gap-lg">
                            // Monthly Pulse Hero Card (hairline stat strip, zero nested cards)
                            <div class="b-card-hero">
                                <div class="row-between mb-sm">
                                    <span class="b-pill b-pill--accent">
                                        <MatIcon name="auto_awesome" size=14 />
                                        <span>"Monthly pulse"</span>
                                    </span>
                                    <span class="text-muted" style="font-size:var(--text-xs);font-weight:600;">
                                        {format!("Day {} of {}", snap.elapsed_days, snap.days_in_month)}
                                    </span>
                                </div>
                                <h2 style="font-size:var(--text-xl);font-weight:700;line-height:1.25;">
                                    {snap.headline}
                                </h2>
                                <p class="text-sec mt-xs" style="font-size:var(--text-sm);max-width:60ch;">
                                    {snap.summary}
                                </p>

                                <div class="stat-strip-3">
                                    <div class="stat-cell">
                                        <div class="text-muted" style="font-size:var(--text-xs);">"Daily average"</div>
                                        <div class="tabular mt-xs" style="font-weight:700;font-size:var(--text-sm);">
                                            {s.format_currency(snap.avg_daily_spend)}
                                        </div>
                                    </div>
                                    <div class="stat-cell">
                                        <div class="text-muted" style="font-size:var(--text-xs);">"No-spend days"</div>
                                        <div class="tabular mt-xs" style="font-weight:700;font-size:var(--text-sm);">
                                            {format!("{} days", snap.no_spend_days)}
                                        </div>
                                    </div>
                                    <div class="stat-cell">
                                        <div class="text-muted" style="font-size:var(--text-xs);">"Saved"</div>
                                        <div class="tabular mt-xs" style="font-weight:700;font-size:var(--text-sm);">
                                            {match snap.savings_rate {
                                                Some(r) => format!("{:.0}%", r),
                                                None => "N/A".to_string(),
                                            }}
                                        </div>
                                    </div>
                                </div>
                            </div>

                            // Worth Noting (Dynamic Insights)
                            <section aria-label="Personal takeaways">
                                <div class="b-section-header">
                                    <h2 class="b-section-title">"Worth noting"</h2>
                                </div>
                                {if snap.insights.is_empty() {
                                    view! {
                                        <div class="b-card row gap-sm">
                                            <div class="b-icon-badge b-icon-badge--accent" style="width:40px;height:40px;">
                                                <MatIcon name="lightbulb" size=20 />
                                            </div>
                                            <div>
                                                <div style="font-weight:700;font-size:var(--text-md);">
                                                    "Your monthly takeaways will appear here"
                                                </div>
                                                <p class="text-muted mt-xs" style="font-size:var(--text-sm);">
                                                    "Log a few expenses this month to see weekday versus weekend trends and top categories."
                                                </p>
                                            </div>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div class="ios-group">
                                            {snap.insights.into_iter().map(|ins| {
                                                let hex = argb_to_css_hex(ins.accent);
                                                let clean_tag = to_sentence_case(&ins.tag);
                                                let clean_body = ins.body.replace('—', ", ");
                                                view! {
                                                    <div class="ios-row" style="display:block;">
                                                        <div class="row-between mb-xs">
                                                            <div class="row gap-xs">
                                                                <div class="b-icon-badge" style=format!("background:{};color:var(--color-ivory-on-dark);", hex)>
                                                                    <MatIcon name=ins.icon size=18 />
                                                                </div>
                                                                <span class="b-pill b-pill--muted">{clean_tag}</span>
                                                            </div>
                                                            <span class="tabular text-accent" style="font-weight:700;font-size:var(--text-sm);">
                                                                {ins.metric}
                                                            </span>
                                                        </div>
                                                        <div style="font-size:var(--text-md);font-weight:700;">{ins.title}</div>
                                                        <p class="text-sec mt-xs" style="font-size:var(--text-sm);max-width:60ch;">
                                                            {clean_body}
                                                        </p>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </section>

                            // Habit Notes
                            <section aria-label="Good habits">
                                <div class="b-section-header">
                                    <h2 class="b-section-title">"Good to keep in mind"</h2>
                                </div>
                                <div class="ios-group">
                                    {snap.general_notes.into_iter().map(|note| {
                                        let clean_body = note.body.replace('—', ". ");
                                        view! {
                                            <div class="ios-row" style="align-items:flex-start;">
                                                <div class="ios-row-lead" style="align-items:flex-start;">
                                                    <div class="b-icon-badge b-icon-badge--accent">
                                                        <MatIcon name=note.icon size=18 />
                                                    </div>
                                                    <div class="min-w-0">
                                                        <div class="row-between gap-xs">
                                                            <span class="ios-row-title">{note.title}</span>
                                                            <span class="text-muted" style="font-size:var(--text-xs);font-weight:600;flex-shrink:0;">
                                                                {note.metric}
                                                            </span>
                                                        </div>
                                                        <p class="ios-row-sub" style="max-width:60ch;">{clean_body}</p>
                                                    </div>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </section>
                        </div>
                    }.into_any();
                }

                // TABS 0..=3: ALL / INCOME / OUTCOME / SAVINGS (lightweight O(1) allowance math)
                let today = now_local().date();
                let dim = days_in_month(chrono::Datelike::year(&today), chrono::Datelike::month(&today));
                let elapsed = chrono::Datelike::day(&today).clamp(1, dim);
                let remaining_days = dim.saturating_sub(chrono::Datelike::day(&today)).clamp(1, 31);
                let total_exp = s.total_expenses_this_month();
                let budget = s.monthly_spending_budget;
                let spending_left = (budget - total_exp).max(0.0);
                let daily_allowance = spending_left / (remaining_days as f64);
                let on_track = budget <= 0.0
                    || (total_exp / budget) <= (elapsed as f64 / dim as f64) + 0.05;

                let (hero_lbl, hero_val) = match idx {
                    1 => ("Monthly income", s.total_income_this_month()),
                    2 => ("Monthly spending", total_exp),
                    3 => ("Monthly spending target", budget),
                    _ => ("Spending balance left", s.spending_balance_left()),
                };
                let hero_fmt = s.format_currency(hero_val);
                let ratio = if budget > 0.0 { (total_exp / budget).clamp(0.0, 1.0) } else { 0.0 };
                let pct_used = if budget > 0.0 {
                    (total_exp / budget * 100.0).clamp(0.0, 999.0)
                } else {
                    0.0
                };
                let is_over = budget > 0.0 && total_exp > budget;
                let avoided_cnt = s.fomo_wishlist.iter().filter(|w| w.avoided).count();

                let mut breakdown: Vec<(String, f64)> = s.category_expense_breakdown().into_iter().collect();
                breakdown.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

                let slices_vec: Vec<DonutSlice> = breakdown
                    .iter()
                    .map(|(cid, amt)| {
                        let c = s.get_category_by_id(cid);
                        DonutSlice {
                            label: c.name,
                            amount: *amt,
                            color: c.color,
                        }
                    })
                    .collect();
                let count_lbl = format!("{} categories", slices_vec.len());
                let exp_fmt = s.format_currency(total_exp);

                view! {
                    <div class="col gap-md">
                        // Hero Balance + 6-Month Wave Chart
                        <div>
                            <div class="row-between mb-xs">
                                <span class="text-sec" style="font-size:var(--text-sm);font-weight:600;">{hero_lbl}</span>
                                <span class="b-pill b-pill--accent">
                                    {format!("{} days left", remaining_days)}
                                </span>
                            </div>
                            <AmountText formatted=Signal::derive(move || hero_fmt.clone()) size=36 />
                            <SixMonthWaveChart
                                points=flow_points
                                filter_idx=Signal::derive(move || filter_idx.get())
                                callout_text=callout_text
                            />
                        </div>

                        // Safe Daily Allowance Banner
                        <button
                            type="button"
                            class="banner-copper row-between gap-sm"
                            on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                        >
                            <div class="min-w-0">
                                <div class="serif-num" style="font-size:22px;">
                                    {format!("{} per day", s.format_currency(daily_allowance))}
                                </div>
                                <div style="font-size:var(--text-sm);opacity:0.86;margin-top:2px;">
                                    {format!(
                                        "Safe daily allowance, {:.0}% of budget used ({})",
                                        pct_used,
                                        if on_track { "on track" } else { "tight pace" }
                                    )}
                                </div>
                            </div>
                            <MatIcon name="chevron_right" size=22 color="var(--color-espresso-ink)" />
                        </button>

                        // Monthly Budget vs Expenses Card
                        <button
                            type="button"
                            class="b-card b-card-lg b-card-interactive w-full"
                            style="text-align:left;"
                            on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                        >
                            <div class="row-between mb-sm">
                                <span style="font-size:var(--text-base);font-weight:700;">"Budget versus expenses"</span>
                                <span class=if is_over { "b-pill b-pill--expense" } else { "b-pill b-pill--accent" }>
                                    {if budget <= 0.0 {
                                        "No budget set".to_string()
                                    } else if is_over {
                                        format!("{:.0}%, over", pct_used)
                                    } else {
                                        format!("{:.0}% used", pct_used)
                                    }}
                                </span>
                            </div>
                            <div class="row-between mb-sm">
                                <div>
                                    <div class="text-muted" style="font-size:var(--text-xs);">"Expenses"</div>
                                    <div
                                        class=if is_over { "serif-num text-expense" } else { "serif-num" }
                                        style="font-size:22px;"
                                    >
                                        {s.format_currency(total_exp)}
                                    </div>
                                </div>
                                <div style="text-align:right;">
                                    <div class="text-muted" style="font-size:var(--text-xs);">"Monthly budget"</div>
                                    <div class="serif-num text-sec" style="font-size:22px;">{s.format_currency(budget)}</div>
                                </div>
                            </div>
                            <div class="b-progress-track mb-xs">
                                <div
                                    class=if is_over { "b-progress-fill b-progress-fill--expense" } else { "b-progress-fill" }
                                    style=format!("transform:scaleX({:.4});", ratio)
                                ></div>
                            </div>
                            <div class="row-between text-muted" style="font-size:var(--text-xs);">
                                <span>
                                    {if budget <= 0.0 {
                                        "Open budget settings to add a monthly target".to_string()
                                    } else if is_over {
                                        format!("Over budget by {}", s.format_currency(total_exp - budget))
                                    } else {
                                        format!("{} remaining this month", s.format_currency(budget - total_exp))
                                    }}
                                </span>
                                <MatIcon name="tune" size=16 />
                            </div>
                        </button>

                        // Check a Purchase Row
                        <div class="ios-group">
                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| ctx.open_overlay(ActiveOverlay::Fomo)
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge b-icon-badge--accent">
                                        <MatIcon name="psychology_alt" size=20 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Check a purchase"</div>
                                        <div class="ios-row-sub">
                                            {if avoided_cnt > 0 {
                                                format!("You avoided {} in impulse buys", s.format_currency(s.total_fomo_saved))
                                            } else {
                                                "Test how a purchase affects this month's budget".to_string()
                                            }}
                                        </div>
                                    </div>
                                </div>
                                <MatIcon name="chevron_right" size=20 color="var(--color-muted)" />
                            </button>
                        </div>

                        // Category Breakdown + Donut Chart
                        <section aria-label="Category breakdown">
                            <div class="b-section-header">
                                <h2 class="b-section-title">"Category breakdown"</h2>
                                <button
                                    type="button"
                                    class="btn-link"
                                    on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                                >
                                    "Budgets"
                                </button>
                            </div>
                            {if total_exp <= 0.0 || breakdown.is_empty() {
                                view! {
                                    <div class="b-card text-muted" style="text-align:center;padding:var(--space-lg);">
                                        "No expenses recorded this month yet."
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="col gap-md">
                                        <CategoryDonutChart
                                            slices=Signal::derive(move || slices_vec.clone())
                                            center_total=Signal::derive(move || exp_fmt.clone())
                                            count_label=Signal::derive(move || count_lbl.clone())
                                        />
                                        <div class="ios-group">
                                            {breakdown.into_iter().map(|(cid, amt)| {
                                                let c = s.get_category_by_id(&cid);
                                                let cat_b = s.get_category_budget(&cid);
                                                let cat_over = cat_b > 0.0 && amt > cat_b;
                                                let bar_ratio = if cat_b > 0.0 {
                                                    (amt / cat_b).clamp(0.0, 1.0)
                                                } else {
                                                    (amt / total_exp).clamp(0.0, 1.0)
                                                };
                                                let hex = argb_to_css_hex(c.color);
                                                view! {
                                                    <div class="ios-row" style="display:block;">
                                                        <div class="row-between gap-sm mb-xs">
                                                            <div class="ios-row-lead">
                                                                <div class="b-icon-badge" style=format!("background:{};color:var(--color-ivory-on-dark);", hex)>
                                                                    <MatIcon name=c.icon size=18 />
                                                                </div>
                                                                <div class="min-w-0">
                                                                    <div class="ios-row-title truncate">{c.name}</div>
                                                                    <div class=if cat_over { "ios-row-sub text-expense" } else { "ios-row-sub" }>
                                                                        {if cat_b > 0.0 && cat_over {
                                                                            format!("Over by {}", s.format_currency(amt - cat_b))
                                                                        } else if cat_b > 0.0 {
                                                                            format!("Budget {}, {} left", s.format_currency(cat_b), s.format_currency(cat_b - amt))
                                                                        } else {
                                                                            "No category limit".to_string()
                                                                        }}
                                                                    </div>
                                                                </div>
                                                            </div>
                                                            <div style="text-align:right;flex-shrink:0;">
                                                                <div class=if cat_over { "tabular text-expense" } else { "tabular" } style="font-weight:700;font-size:var(--text-sm);">
                                                                    {s.format_currency(amt)}
                                                                </div>
                                                                <span class="text-muted" style="font-size:var(--text-xs);">
                                                                    {if cat_b > 0.0 {
                                                                        format!("{:.0}% of limit", amt / cat_b * 100.0)
                                                                    } else {
                                                                        format!("{:.0}% share", amt / total_exp * 100.0)
                                                                    }}
                                                                </span>
                                                            </div>
                                                        </div>
                                                        <div class="b-progress-track">
                                                            <div
                                                                class="b-progress-fill"
                                                                style=format!("transform:scaleX({:.4});background:{};", bar_ratio, hex)
                                                            ></div>
                                                        </div>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                }.into_any()
                            }}
                        </section>
                    </div>
                }.into_any()
                })
            }}
        </div>
    }
}
