use crate::components::ui::{BluppLogo, MatIcon};
use crate::state_ctx::{use_app_ctx, AppTab};
use chrono::Datelike;
use leptos::prelude::*;

#[component]
pub fn NotFoundScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let year = blupp_core::now_local().year();
    let is_dark = Signal::derive(move || ctx.finance.with(|s| s.is_dark_mode()));

    view! {
        <div class="auth-shell">
            <div class="auth-panel col gap-md" style="align-items:center;text-align:center;">
                {move || view! { <BluppLogo size=46 icon_only=true is_dark=is_dark.get() /> }}
                <span class="b-pill b-pill--expense">
                    <MatIcon name="error_outline" size=15 />
                    <span>"404: Page not found"</span>
                </span>
                <h1 style="font-size:var(--text-2xl);font-weight:700;letter-spacing:-0.025em;">
                    "This page does not exist"
                </h1>
                <p class="text-sec" style="font-size:var(--text-sm);max-width:40ch;">
                    "The route you opened is not part of Blupp. Return home to view your accounts and transactions."
                </p>
                <button
                    type="button"
                    class="btn-accent w-full mt-xs"
                    on:click=move |_| ctx.open_tab(AppTab::Home)
                >
                    <MatIcon name="home" size=18 />
                    <span>"Back to home"</span>
                </button>
                <div class="text-muted mt-sm" style="font-size:var(--text-xs);">
                    {format!("© {} Blupp", year)}
                </div>
            </div>
        </div>
    }
}
