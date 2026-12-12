use crate::components::ui::{BluppLogo, MatIcon};
use crate::state_ctx::use_app_ctx;
use leptos::prelude::*;

#[component]
pub fn SplashScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let progress = RwSignal::new(15u32);

    #[cfg(target_arch = "wasm32")]
    {
        let show = ctx.show_splash;
        wasm_bindgen_futures::spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(180).await;
            progress.set(48);
            gloo_timers::future::TimeoutFuture::new(180).await;
            progress.set(82);
            gloo_timers::future::TimeoutFuture::new(180).await;
            progress.set(100);
            gloo_timers::future::TimeoutFuture::new(180).await;
            show.set(false);
        });
    }

    let status_text = move || match progress.get() {
        0..=29 => "Securing encrypted vault...",
        30..=64 => "Calibrating Safe-to-Spend radar...",
        65..=89 => "Syncing financial intelligence...",
        _ => "Ready",
    };

    view! {
        <div class="splash-root" on:click=move |_| ctx.show_splash.set(false)>
            <div class="splash-aura">
                <div style="width:94px;height:94px;border-radius:26px;background:rgba(20,20,24,0.88);border:1px solid rgba(16,185,129,0.35);display:flex;align-items:center;justify-content:center;box-shadow:0 12px 32px rgba(0,0,0,0.5);">
                    <BluppLogo size=54 icon_only=true is_dark=true />
                </div>
            </div>

            <div class="row gap-8 mt-20">
                <span style="font-size:40px;font-weight:800;letter-spacing:-0.04em;">"blupp"</span>
                <span style="padding:3px 8px;border-radius:7px;background:linear-gradient(135deg,#10B981,#06B6D4);font-size:11.5px;font-weight:800;color:#fff;">
                    "AI"
                </span>
            </div>
            <div style="font-size:11px;font-weight:600;letter-spacing:0.28em;color:#A1A1AA;margin-top:6px;">
                "INTELLIGENT WEALTH OS"
            </div>

            <div style="width:190px;height:5px;border-radius:999px;background:rgba(255,255,255,0.12);overflow:hidden;margin-top:34px;">
                <div style=move || format!(
                    "height:100%;width:{}%;background:linear-gradient(90deg,#10B981,#06B6D4);transition:width 180ms ease-out;",
                    progress.get()
                )></div>
            </div>

            <div class="row gap-6 mt-12" style="font-size:12.5px;color:#A1A1AA;">
                <MatIcon name="shield" size=15 color="#10B981" />
                <span>{status_text}</span>
            </div>

            <div style="position:absolute;bottom:28px;text-align:center;">
                <div class="row gap-6" style="justify-content:center;font-size:11.5px;color:#A1A1AA;">
                    <MatIcon name="lock" size=13 color="#10B981" />
                    <span>"256-Bit Encrypted • Privacy Shield Active"</span>
                </div>
                <div style="font-size:11px;color:#71717A;margin-top:6px;">
                    "v1.2.0 • "
                    <span style="color:var(--accent-ink);font-weight:700;">"Tap anywhere to skip"</span>
                </div>
            </div>
        </div>
    }
}
