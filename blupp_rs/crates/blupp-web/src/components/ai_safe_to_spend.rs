use crate::components::ui::MatIcon;
use crate::state_ctx::{use_app_ctx, ActiveModal};
use leptos::prelude::*;

fn zone_semantic_tokens(zone_color: u32) -> (&'static str, &'static str, &'static str) {
    // Map blupp-core zone color ARGB buckets to WCAG-verified theme tokens:
    // (text_var, fill_class, badge_class)
    match zone_color {
        0xFFEF4444 | 0xFFE53935 | 0xFFF43F5E => (
            "var(--color-expense)",
            "b-progress-fill b-progress-fill--expense",
            "b-pill b-pill--expense",
        ),
        0xFFF59E0B | 0xFFF0A24B | 0xFFEAB308 => (
            "var(--color-warning)",
            "b-progress-fill b-progress-fill--warning",
            "b-pill b-pill--warning",
        ),
        0xFF10B981 | 0xFF34D399 | 0xFF22C55E => (
            "var(--color-positive)",
            "b-progress-fill b-progress-fill--positive",
            "b-pill b-pill--positive",
        ),
        _ => (
            "var(--color-accent-text)",
            "b-progress-fill",
            "b-pill b-pill--accent",
        ),
    }
}

#[component]
pub fn AiSafeToSpendCard() -> impl IntoView {
    let ctx = use_app_ctx();

    view! {
        {move || ctx.finance.with(|s| {
            let radar = s.ai_safe_to_spend_radar();
            let (tone_color, fill_cls, pill_cls) = zone_semantic_tokens(radar.zone_color);
            let allow_str = s.format_currency(radar.safe_daily_allowance);
            let right_str = if radar.safe_buffer_remaining_today >= 0.0 {
                format!("{} left today", s.format_currency(radar.safe_buffer_remaining_today))
            } else {
                format!("Over by {}", s.format_currency(radar.safe_buffer_remaining_today.abs()))
            };
            let ratio = if radar.safe_daily_allowance > 0.0 {
                (radar.spent_today / radar.safe_daily_allowance).clamp(0.0, 1.0)
            } else if radar.spent_today > 0.0 {
                1.0
            } else {
                0.0
            };

            view! {
                <button
                    type="button"
                    class="b-card b-card-lg b-card-interactive w-full mb-md"
                    style="text-align:left;"
                    on:click=move |_| ctx.open_modal(ActiveModal::SafeToSpendDiagnostics)
                >
                    <div class="row-between mb-xs">
                        <span style="font-size:var(--text-sm);font-weight:700;color:var(--color-ink);">
                            "Safe to spend today"
                        </span>
                        <div class="row gap-xs">
                            <span class=pill_cls>{radar.status_headline}</span>
                            <MatIcon name="chevron_right" size=18 color="var(--color-muted)" />
                        </div>
                    </div>

                    <div class="row-between mb-sm">
                        <div class="row gap-2xs" style="align-items:baseline;">
                            <span class="serif-num" style="font-size:26px;">{allow_str}</span>
                            <span class="text-muted" style="font-size:var(--text-xs);">"per day"</span>
                        </div>
                        <span
                            class="tabular"
                            style=format!("font-size:var(--text-sm);font-weight:700;color:{};", tone_color)
                        >
                            {right_str}
                        </span>
                    </div>

                    <div class="b-progress-track">
                        <div
                            class=fill_cls
                            style=format!("transform:scaleX({:.4});", ratio)
                        ></div>
                    </div>
                </button>
            }
        })}
    }
}

#[component]
pub fn SafeToSpendDiagnosticsModal() -> impl IntoView {
    let ctx = use_app_ctx();

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Daily spending limit breakdown"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                {move || ctx.finance.with(|s| {
                    let radar = s.ai_safe_to_spend_radar();
                    let (tone_color, _, pill_cls) = zone_semantic_tokens(radar.zone_color);
                    let surplus_pos = radar.projected_month_end_surplus >= 0.0;

                    view! {
                        <div class="row-between mb-md">
                            <div>
                                <h2 style="font-size:var(--text-xl);font-weight:700;">"Daily spend limit"</h2>
                                <div class="mt-xs">
                                    <span class=pill_cls>{radar.status_headline.clone()}</span>
                                </div>
                            </div>
                            <button
                                type="button"
                                class="btn-icon"
                                aria-label="Close"
                                on:click=move |_| ctx.close_modal()
                            >
                                <MatIcon name="close" size=20 />
                            </button>
                        </div>

                        <div class="b-well mb-md">
                            <div class="row gap-xs mb-xs">
                                <MatIcon name=radar.zone_icon.clone() size=18 color=tone_color />
                                <span style="font-size:var(--text-sm);font-weight:700;">"How this limit is calculated"</span>
                            </div>
                            <p class="text-sec" style="font-size:var(--text-sm);line-height:1.5;">
                                {radar.status_advice}
                            </p>
                        </div>

                        <div class="grid-2 mb-md">
                            <div class="b-well">
                                <div class="text-muted" style="font-size:var(--text-xs);">"Daily limit"</div>
                                <div class="serif-num mt-xs" style="font-size:20px;">
                                    {s.format_currency(radar.safe_daily_allowance)}
                                </div>
                            </div>
                            <div class="b-well">
                                <div class="text-muted" style="font-size:var(--text-xs);">"Spent today"</div>
                                <div class="serif-num text-expense mt-xs" style="font-size:20px;">
                                    {s.format_currency(radar.spent_today)}
                                </div>
                            </div>
                            <div class="b-well">
                                <div class="text-muted" style="font-size:var(--text-xs);">"Days left in month"</div>
                                <div class="serif-num mt-xs" style="font-size:20px;">
                                    {format!("{} days", radar.days_remaining_in_month)}
                                </div>
                            </div>
                            <div class="b-well">
                                <div class="text-muted" style="font-size:var(--text-xs);">"Upcoming bills"</div>
                                <div class="serif-num text-warning mt-xs" style="font-size:20px;">
                                    {s.format_currency(radar.upcoming_committed_spending)}
                                </div>
                            </div>
                        </div>

                        <div class="b-well">
                            <div class="row-between">
                                <span class="text-sec" style="font-size:var(--text-sm);font-weight:600;">
                                    "Projected month-end balance"
                                </span>
                                <span
                                    class=if surplus_pos { "serif-num text-positive" } else { "serif-num text-expense" }
                                    style="font-size:18px;"
                                >
                                    {if surplus_pos {
                                        format!("+{}", s.format_currency(radar.projected_month_end_surplus))
                                    } else {
                                        s.format_currency(radar.projected_month_end_surplus)
                                    }}
                                </span>
                            </div>
                        </div>
                    }
                })}
            </div>
        </div>
    }
}
