use crate::components::ui::MatIcon;
use crate::state_ctx::{use_app_ctx, ActiveModal};
use blupp_core::argb_to_css_hex;
use leptos::prelude::*;

#[component]
pub fn AiSafeToSpendCard() -> impl IntoView {
    let ctx = use_app_ctx();

    view! {
        {move || {
            let s = ctx.finance.get();
            let radar = s.ai_safe_to_spend_radar();
            let zone_hex = argb_to_css_hex(radar.zone_color);
            let allow_str = s.format_currency(radar.safe_daily_allowance);
            let right_str = if radar.safe_buffer_remaining_today >= 0.0 {
                format!("{} left", s.format_currency(radar.safe_buffer_remaining_today))
            } else {
                format!("Over {}", s.format_currency(radar.safe_buffer_remaining_today.abs()))
            };
            let pct = if radar.safe_daily_allowance > 0.0 {
                (radar.spent_today / radar.safe_daily_allowance * 100.0).clamp(0.0, 100.0)
            } else if radar.spent_today > 0.0 {
                100.0
            } else {
                0.0
            };

            view! {
                <div
                    class="b-card b-card-lg b-card-interactive mb-16"
                    on:click=move |_| ctx.open_modal(ActiveModal::SafeToSpendDiagnostics)
                >
                    <div class="row-between mb-8">
                        <div class="row gap-8">
                            <span style=format!("width:8px;height:8px;border-radius:50%;background:{};", zone_hex)></span>
                            <span style="font-size:12.5px;font-weight:700;">"Safe to spend today"</span>
                        </div>
                        <div class="row gap-6">
                            <span style=format!("font-size:11.5px;font-weight:700;color:{};", zone_hex)>
                                {radar.status_headline}
                            </span>
                            <MatIcon name="chevron_right" size=18 color="var(--text-muted)" />
                        </div>
                    </div>
                    <div class="row-between mb-12">
                        <div class="row gap-6" style="align-items:baseline;">
                            <span class="serif-num" style="font-size:24px;">{allow_str}</span>
                            <span class="text-muted" style="font-size:12px;">"/ day"</span>
                        </div>
                        <span
                            class="tabular"
                            style=format!("font-size:12.5px;font-weight:700;color:{};", zone_hex)
                        >
                            {right_str}
                        </span>
                    </div>
                    <div class="b-progress-track" style="height:5px;">
                        <div
                            class="b-progress-fill"
                            style=format!("width:{:.1}%;background:{};", pct, zone_hex)
                        ></div>
                    </div>
                </div>
            }
        }}
    }
}

#[component]
pub fn SafeToSpendDiagnosticsModal() -> impl IntoView {
    let ctx = use_app_ctx();

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                {move || {
                    let s = ctx.finance.get();
                    let radar = s.ai_safe_to_spend_radar();
                    let zone_hex = argb_to_css_hex(radar.zone_color);
                    let surplus_pos = radar.projected_month_end_surplus >= 0.0;

                    view! {
                        <div class="row-between mb-16">
                            <div>
                                <div style="font-size:20px;font-weight:800;">"Daily Spend Limit"</div>
                                <div style=format!("font-size:12px;font-weight:700;color:{};", zone_hex)>
                                    {radar.status_headline.clone()}
                                </div>
                            </div>
                            <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                                <MatIcon name="close" size=18 />
                            </button>
                        </div>

                        <div
                            class="b-card mb-16"
                            style=format!("border-color:{};background:var(--surface-light);", zone_hex)
                        >
                            <div class="row gap-8 mb-8">
                                <MatIcon name=radar.zone_icon.clone() size=18 color=zone_hex.clone() />
                                <span style="font-size:12px;font-weight:800;letter-spacing:0.06em;">"AI VELOCITY FORMULA"</span>
                            </div>
                            <div style="font-size:13px;line-height:1.5;">{radar.status_advice}</div>
                        </div>

                        <div class="grid-2 mb-16">
                            <div class="b-card" style="padding:14px;">
                                <div class="text-muted" style="font-size:11px;">"Safe Daily Ceiling"</div>
                                <div class="serif-num mt-8" style="font-size:20px;">
                                    {s.format_currency(radar.safe_daily_allowance)}
                                </div>
                            </div>
                            <div class="b-card" style="padding:14px;">
                                <div class="text-muted" style="font-size:11px;">"Spent Today"</div>
                                <div class="serif-num mt-8" style="font-size:20px;color:var(--expense);">
                                    {s.format_currency(radar.spent_today)}
                                </div>
                            </div>
                            <div class="b-card" style="padding:14px;">
                                <div class="text-muted" style="font-size:11px;">"Days Remaining"</div>
                                <div class="serif-num mt-8" style="font-size:20px;">
                                    {format!("{} days", radar.days_remaining_in_month)}
                                </div>
                            </div>
                            <div class="b-card" style="padding:14px;">
                                <div class="text-muted" style="font-size:11px;">"Locked Commitments"</div>
                                <div class="serif-num mt-8" style="font-size:20px;color:var(--warning);">
                                    {s.format_currency(radar.upcoming_committed_spending)}
                                </div>
                            </div>
                        </div>

                        <div class="b-card" style="padding:16px;">
                            <div class="row-between">
                                <span class="text-sec" style="font-size:12.5px;font-weight:600;">"Month-End Liquidity Projection"</span>
                                <span
                                    class="serif-num"
                                    style=if surplus_pos { "font-size:18px;color:var(--emerald);" } else { "font-size:18px;color:var(--expense);" }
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
                }}
            </div>
        </div>
    }
}
