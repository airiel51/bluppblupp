use crate::components::ui::{BluppLogo, MatIcon};
use crate::state_ctx::{use_app_ctx, AppTab};
use chrono::Datelike;
use leptos::prelude::*;

#[component]
pub fn NotFoundScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let year = blupp_core::now_local().year();

    view! {
        <div class="col" style="min-height:100vh;align-items:center;justify-content:center;padding:32px 24px;text-align:center;">
            <div style="max-width:440px;width:100%;" class="col gap-16">
                <div style="display:flex;justify-content:center;">
                    <BluppLogo size=48 icon_only=true is_dark=ctx.finance.with(|s| s.is_dark_mode()) />
                </div>
                <div style="display:flex;justify-content:center;">
                    <span class="b-pill" style="background:rgba(224,102,82,0.16);color:var(--expense);border:1px solid rgba(224,102,82,0.32);">
                        <MatIcon name="error_outline" size=14 />"404 — Route Not Found"
                    </span>
                </div>
                <h1 style="margin:0;font-size:26px;font-weight:800;letter-spacing:-0.03em;">"Lost in Cash Flow?"</h1>
                <p class="text-sec" style="margin:0;font-size:14px;">
                    "The page or transaction record you are looking for does not exist or has been relocated."
                </p>
                <button
                    class="btn-accent w-full btn-pill mt-8"
                    on:click=move |_| ctx.open_tab(AppTab::Home)
                >
                    <MatIcon name="home" size=18 />
                    "Return to Dashboard"
                </button>
                <div class="text-muted" style="font-size:11px;margin-top:8px;">
                    {format!("© {} Blupp AI Inc. All rights reserved.", year)}
                </div>
            </div>
        </div>
    }
}
