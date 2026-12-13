use crate::components::ui::BluppLogo;
use crate::state_ctx::use_app_ctx;
use leptos::prelude::*;

#[component]
pub fn SplashScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let progress = RwSignal::new(20u32);

    #[cfg(target_arch = "wasm32")]
    {
        let show = ctx.show_splash;
        wasm_bindgen_futures::spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(160).await;
            progress.set(55);
            gloo_timers::future::TimeoutFuture::new(160).await;
            progress.set(90);
            gloo_timers::future::TimeoutFuture::new(140).await;
            progress.set(100);
            gloo_timers::future::TimeoutFuture::new(120).await;
            show.set(false);
        });
    }

    let status_text = move || match progress.get() {
        0..=45 => "Loading your accounts",
        46..=94 => "Preparing monthly summary",
        _ => "Ready",
    };

    view! {
        <div class="splash-root" on:click=move |_| ctx.show_splash.set(false)>
            <div class="splash-emblem">
                <BluppLogo size=54 icon_only=true is_dark=true />
            </div>

            <div class="mt-lg" style="font-family:var(--font-display);font-size:36px;font-weight:700;letter-spacing:-0.02em;">
                "Blupp"
            </div>
            <div class="mt-xs" style="font-size:var(--text-sm);color:var(--color-ivory-muted-on-dark);">
                "Personal finance and daily spending pace"
            </div>

            <div class="b-progress-track mt-lg" style="width:180px;">
                <div
                    class="b-progress-fill"
                    style=move || format!("transform:scaleX({:.2});", (progress.get() as f64) / 100.0)
                ></div>
            </div>

            <div class="mt-sm" style="font-size:var(--text-xs);color:var(--color-ivory-muted-on-dark);">
                {status_text}
            </div>

            <button
                type="button"
                class="mt-lg"
                style="font-size:var(--text-xs);color:var(--color-accent-text);font-weight:600;"
                on:click=move |_| ctx.show_splash.set(false)
            >
                "Tap to continue"
            </button>
        </div>
    }
}
