use crate::components::charts::{CategoryDonutChart, DonutSlice, SixMonthWaveChart};
use crate::components::ui::{AmountText, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal, ActiveOverlay};
use blupp_core::*;
use leptos::prelude::*;

/// Analytics & Insights Screen (`analytics_screen.dart`).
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
            <div class="row-between mb-16">
                <h1 style="margin:0;font-size:26px;font-weight:800;letter-spacing:-0.03em;">"Analytics"</h1>
                <button
                    class="btn-icon"
                    title="Category Budgets"
                    on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                >
                    <MatIcon name="tune" size=20 />
                </button>
            </div>

            // 5 Filter Tabs
            <div class="b-segmented mb-16">
                {["All", "Income", "Outcome", "Savings", "Insights"].into_iter().enumerate().map(|(i, lbl)| view! {
                    <button
                        class=move || if filter_idx.get() == i { "b-seg-btn active" } else { "b-seg-btn" }
                        on:click=move |_| filter_idx.set(i)
                    >
                        {lbl}
                    </button>
                }).collect_view()}
            </div>

            {move || {
                let s = ctx.finance.get();
                let snap = build_insights_snapshot(&s);
                let idx = filter_idx.get();

                if idx == 4 {
                    // =========================================================
                    // INSIGHTS TAB
                    // =========================================================
                    return view! {
                        <div class="col gap-16">
                            // Monthly Pulse Hero Card
                            <div class="b-card-hero">
                                <div class="row-between mb-10">
                                    <span class="b-pill" style="background:var(--accent-tint);color:var(--accent-ink);">
                                        <MatIcon name="auto_awesome" size=13 />"MONTHLY PULSE"
                                    </span>
                                    <span class="text-muted" style="font-size:12px;font-weight:600;">
                                        {format!("Day {} of {}", snap.elapsed_days, snap.days_in_month)}
                                    </span>
                                </div>
                                <div style="font-size:20px;font-weight:800;line-height:1.25;">{snap.headline}</div>
                                <div class="text-sec mt-8" style="font-size:13px;">{snap.summary}</div>

                                <div class="grid-3 mt-16">
                                    <div class="b-card" style="padding:10px 12px;">
                                        <div class="text-muted" style="font-size:11px;">"Daily avg"</div>
                                        <div class="tabular mt-6" style="font-weight:800;font-size:13.5px;">
                                            {s.format_currency(snap.avg_daily_spend)}
                                        </div>
                                    </div>
                                    <div class="b-card" style="padding:10px 12px;">
                                        <div class="text-muted" style="font-size:11px;">"No-spend days"</div>
                                        <div class="tabular mt-6" style="font-weight:800;font-size:13.5px;">
                                            {format!("{} day(s)", snap.no_spend_days)}
                                        </div>
                                    </div>
                                    <div class="b-card" style="padding:10px 12px;">
                                        <div class="text-muted" style="font-size:11px;">"Kept"</div>
                                        <div class="tabular mt-6" style="font-weight:800;font-size:13.5px;">
                                            {match snap.savings_rate {
                                                Some(r) => format!("{:.0}%", r),
                                                None => "—".to_string(),
                                            }}
                                        </div>
                                    </div>
                                </div>
                            </div>

                            // Worth Noting (Dynamic Insights)
                            <div>
                                <div class="b-section-header">
                                    <h2 class="b-section-title">"Worth Noting"</h2>
                                </div>
                                {if snap.insights.is_empty() {
                                    view! {
                                        <div class="b-card row gap-12" style="padding:18px;">
                                            <div class="b-icon-tile" style="width:40px;height:40px;background:var(--accent-tint);color:var(--accent-ink);">
                                                <MatIcon name="lightbulb" size=20 />
                                            </div>
                                            <div>
                                                <div style="font-weight:700;">"Your personal takeaways will appear here"</div>
                                                <div class="text-muted" style="font-size:12.5px;">
                                                    "Add a few transactions this month to uncover spending patterns and weekend vs weekday rhythms."
                                                </div>
                                            </div>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div class="col gap-10">
                                            {snap.insights.into_iter().map(|ins| {
                                                let hex = argb_to_css_hex(ins.accent);
                                                view! {
                                                    <div class="b-card" style="padding:16px;">
                                                        <div class="row-between mb-8">
                                                            <div class="row gap-8">
                                                                <div class="b-icon-tile" style=format!("width:34px;height:34px;background:{};color:#fff;", hex)>
                                                                    <MatIcon name=ins.icon size=18 />
                                                                </div>
                                                                <span class="b-pill" style=format!("background:{};color:#fff;", hex)>
                                                                    {ins.tag}
                                                                </span>
                                                            </div>
                                                            <span class="tabular" style=format!("font-weight:800;font-size:13.5px;color:{};", hex)>
                                                                {ins.metric}
                                                            </span>
                                                        </div>
                                                        <div style="font-size:15px;font-weight:700;margin-bottom:4px;">{ins.title}</div>
                                                        <div class="text-sec" style="font-size:12.5px;">{ins.body}</div>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            // Good to Keep in Mind (3 Timeless Habit Notes)
                            <div>
                                <div class="b-section-header">
                                    <h2 class="b-section-title">"Good to Keep in Mind"</h2>
                                </div>
                                <div class="b-card col gap-12" style="padding:16px;">
                                    {snap.general_notes.into_iter().map(|note| {
                                        let hex = argb_to_css_hex(note.accent);
                                        view! {
                                            <div class="row gap-12" style="align-items:flex-start;">
                                                <div class="b-icon-tile" style=format!("width:36px;height:36px;background:{};color:#fff;", hex)>
                                                    <MatIcon name=note.icon size=18 />
                                                </div>
                                                <div style="flex:1;">
                                                    <div class="row-between">
                                                        <span style="font-size:13.5px;font-weight:700;">{note.title}</span>
                                                        <span class="text-muted" style="font-size:11px;font-weight:700;">{note.metric}</span>
                                                    </div>
                                                    <div class="text-sec" style="font-size:12px;margin-top:2px;">{note.body}</div>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        </div>
                    }.into_any();
                }

                // =============================================================
                // TABS 0..=3: ALL / INCOME / OUTCOME / SAVINGS
                // =============================================================
                let (hero_lbl, hero_val) = match idx {
                    1 => ("TOTAL INCOME THIS MONTH", s.total_income_this_month()),
                    2 => ("TOTAL SPENT THIS MONTH", s.total_expenses_this_month()),
                    3 => ("MONTHLY SPENDING TARGET", s.monthly_spending_budget),
                    _ => ("TOTAL SPENDING BALANCE LEFT", s.spending_balance_left()),
                };
                let hero_fmt = s.format_currency(hero_val);
                let total_exp = s.total_expenses_this_month();
                let budget = s.monthly_spending_budget;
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
                    <div class="col gap-16">
                        // Hero Balance + 6-Month Wave Chart
                        <div>
                            <div class="row-between mb-6">
                                <span class="text-sec" style="font-size:11px;font-weight:700;letter-spacing:0.06em;">{hero_lbl}</span>
                                <span class="b-pill" style="background:var(--accent-tint);color:var(--accent-ink);">
                                    {format!("{} days left", snap.remaining_days_analytics)}
                                </span>
                            </div>
                            <AmountText formatted=Signal::derive(move || hero_fmt.clone()) size=36 />
                            <SixMonthWaveChart
                                points=flow_points
                                filter_idx=Signal::derive(move || filter_idx.get())
                                callout_text=callout_text
                            />
                        </div>

                        // Safe Daily Allowance Gradient Banner
                        <div
                            class="row-between"
                            style="background:linear-gradient(135deg,#C46B5C,#E88B42);border-radius:22px;padding:18px 20px;color:#fff;cursor:pointer;box-shadow:0 8px 22px rgba(232,139,66,0.28);"
                            on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                        >
                            <div>
                                <div class="serif-num" style="font-size:20px;">
                                    {format!("{} / day", s.format_currency(snap.daily_allowance))}
                                </div>
                                <div style="font-size:12px;opacity:0.86;margin-top:2px;">
                                    {format!(
                                        "Safe daily allowance · {:.0}% of budget used ({})",
                                        pct_used,
                                        if snap.on_track { "On track" } else { "Tight budget" }
                                    )}
                                </div>
                            </div>
                            <MatIcon name="chevron_right" size=22 color="#ffffff" />
                        </div>

                        // Monthly Budget vs Expenses Card
                        <div
                            class="b-card b-card-lg b-card-interactive"
                            on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                        >
                            <div class="row-between mb-10">
                                <span style="font-size:14.5px;font-weight:700;">"Monthly Budget vs Expenses"</span>
                                <span
                                    class="b-pill"
                                    style=if is_over {
                                        "background:rgba(224,102,82,0.16);color:var(--expense);"
                                    } else {
                                        "background:var(--accent-tint);color:var(--accent-ink);"
                                    }
                                >
                                    {if budget <= 0.0 {
                                        "No budget set".to_string()
                                    } else if is_over {
                                        format!("{:.0}% · Over", pct_used)
                                    } else {
                                        format!("{:.0}% used", pct_used)
                                    }}
                                </span>
                            </div>
                            <div class="row-between mb-10">
                                <div>
                                    <div class="text-muted" style="font-size:11.5px;">"Expenses"</div>
                                    <div
                                        class="serif-num"
                                        style=if is_over { "font-size:20px;color:var(--expense);" } else { "font-size:20px;" }
                                    >
                                        {s.format_currency(total_exp)}
                                    </div>
                                </div>
                                <div style="text-align:right;">
                                    <div class="text-muted" style="font-size:11.5px;">"Monthly Budget"</div>
                                    <div class="serif-num text-sec" style="font-size:20px;">{s.format_currency(budget)}</div>
                                </div>
                            </div>
                            <div class="b-progress-track mb-8">
                                <div
                                    class="b-progress-fill"
                                    style=format!(
                                        "width:{:.1}%;background:{};",
                                        pct_used.min(100.0),
                                        if is_over { "var(--expense)" } else { "var(--accent)" }
                                    )
                                ></div>
                            </div>
                            <div class="row-between text-muted" style="font-size:12px;">
                                <span>
                                    {if budget <= 0.0 {
                                        "Tap to set monthly category budgets".to_string()
                                    } else if is_over {
                                        format!("Over budget by {}", s.format_currency(total_exp - budget))
                                    } else {
                                        format!("{} remaining this month", s.format_currency(budget - total_exp))
                                    }}
                                </span>
                                <MatIcon name="tune" size=15 />
                            </div>
                        </div>

                        // Check a Purchase Card (opens Kamalia FomoScreen)
                        <div
                            class="b-card b-card-interactive row-between"
                            style="padding:14px 16px;"
                            on:click=move |_| ctx.open_overlay(ActiveOverlay::Fomo)
                        >
                            <div class="row gap-12">
                                <div class="b-icon-tile" style="width:42px;height:42px;border-radius:50%;background:var(--accent-tint);color:var(--accent-ink);">
                                    <MatIcon name="psychology_alt" size=20 />
                                </div>
                                <div>
                                    <div style="font-weight:700;">"Check a purchase"</div>
                                    <div class="text-muted" style="font-size:12px;">
                                        {if avoided_cnt > 0 {
                                            format!("You avoided {} in impulse buys", s.format_currency(s.total_fomo_saved))
                                        } else {
                                            "See how a purchase affects this month".to_string()
                                        }}
                                    </div>
                                </div>
                            </div>
                            <MatIcon name="chevron_right" size=20 color="var(--text-muted)" />
                        </div>

                        // Category Breakdown + Donut Chart
                        <div>
                            <div class="b-section-header">
                                <h2 class="b-section-title">"Category Breakdown"</h2>
                                <button
                                    class="text-accent"
                                    style="font-size:13px;font-weight:700;"
                                    on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                                >
                                    "Budgets"
                                </button>
                            </div>
                            {if total_exp <= 0.0 || breakdown.is_empty() {
                                view! {
                                    <div class="b-card text-muted" style="text-align:center;padding:28px;">
                                        "No expenses recorded this month yet. Log transactions to see your live breakdown."
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="col gap-12">
                                        <CategoryDonutChart
                                            slices=Signal::derive(move || slices_vec.clone())
                                            center_total=Signal::derive(move || exp_fmt.clone())
                                            count_label=Signal::derive(move || count_lbl.clone())
                                        />
                                        {breakdown.into_iter().map(|(cid, amt)| {
                                            let c = s.get_category_by_id(&cid);
                                            let cat_b = s.get_category_budget(&cid);
                                            let cat_over = cat_b > 0.0 && amt > cat_b;
                                            let bar_pct = if cat_b > 0.0 {
                                                (amt / cat_b * 100.0).clamp(0.0, 100.0)
                                            } else {
                                                (amt / total_exp * 100.0).clamp(0.0, 100.0)
                                            };
                                            let hex = argb_to_css_hex(c.color);
                                            view! {
                                                <div class="b-card" style="padding:14px;">
                                                    <div class="row-between gap-10 mb-10">
                                                        <div class="row gap-10">
                                                            <div class="b-icon-tile" style=format!("width:38px;height:38px;background:{};color:#fff;", hex)>
                                                                <MatIcon name=c.icon size=19 />
                                                            </div>
                                                            <div>
                                                                <div style="font-weight:700;font-size:14px;">{c.name}</div>
                                                                <div class=if cat_over { "text-expense" } else { "text-muted" } style="font-size:11.5px;">
                                                                    {if cat_b > 0.0 && cat_over {
                                                                        format!("Over budget by {}", s.format_currency(amt - cat_b))
                                                                    } else if cat_b > 0.0 {
                                                                        format!("Budget: {} ({} left)", s.format_currency(cat_b), s.format_currency(cat_b - amt))
                                                                    } else {
                                                                        "No budget set".to_string()
                                                                    }}
                                                                </div>
                                                            </div>
                                                        </div>
                                                        <div style="text-align:right;">
                                                            <div class=if cat_over { "tabular text-expense" } else { "tabular" } style="font-weight:800;">
                                                                {s.format_currency(amt)}
                                                            </div>
                                                            <span class="text-muted" style="font-size:11px;">
                                                                {if cat_b > 0.0 {
                                                                    format!("{:.0}% of budget", amt / cat_b * 100.0)
                                                                } else {
                                                                    format!("{:.0}% share", amt / total_exp * 100.0)
                                                                }}
                                                            </span>
                                                        </div>
                                                    </div>
                                                    <div class="b-progress-track" style="height:6px;">
                                                        <div class="b-progress-fill" style=format!("width:{:.1}%;background:{};", bar_pct, hex)></div>
                                                    </div>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    </div>
                }.into_any()
            }}
        </div>
    }
}
