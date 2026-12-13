use crate::components::add_tx_modal::AddTransactionModal;
use crate::components::ai_safe_to_spend::SafeToSpendDiagnosticsModal;
use crate::components::ai_sheets::{
    AiDevilsAdvocateSheet, AiQuickLogSheet, AiReceiptScannerSheet, ShortcutTransactionSheet,
};
use crate::components::dialogs::{
    AvatarCropModal, AvatarStudioModal, BluppMobileMenu, BluppSearchDialog, CategoryBudgetSheet,
    ContactSupportModal, EditProfileModal, GeminiApiKeyDialog, IosShortcutsGuideModal,
    LegalDocumentModal, NetWorthFormulaModal, QuickAddSheet, ScriptableWidgetModal,
};
use crate::components::ui::{BluppCookieBanner, BluppLogo, MatIcon, ToastHost};
use crate::screens::analytics::AnalyticsScreen;
use crate::screens::calendar::CalendarScreen;
use crate::screens::fomo::FomoScreen;
use crate::screens::home::{HomeScreen, WalletScreen};
use crate::screens::not_found::NotFoundScreen;
use crate::screens::profile::ProfileScreen;
use crate::screens::sign_in::{ForgotPasswordModal, SignInScreen, SignUpVerifyModal};
use crate::screens::splash::SplashScreen;
use crate::screens::subscriptions::SubscriptionsScreen;
use crate::screens::tracking::TrackingScreen;
use crate::state_ctx::{use_app_ctx, ActiveModal, ActiveOverlay, AppCtx, AppTab};
use blupp_core::{IosShortcutParser, ShortcutParseOutcome};
use blupp_services::web_bridge;
use leptos::prelude::*;

#[component]
pub fn BluppApp() -> impl IntoView {
    let ctx = AppCtx::init();
    provide_context(ctx);

    // Route unknown paths to 404 screen
    #[cfg(target_arch = "wasm32")]
    if let Some(path) = web_sys::window().and_then(|w| w.location().pathname().ok()) {
        if !path.is_empty() && path != "/" && path != "/index.html" {
            ctx.open_overlay(ActiveOverlay::NotFound);
        }
    }

    // Inspect initial URL for Apple Shortcuts / deep links (?action=add or ?log=...)
    let launch_url = web_bridge::current_window_url();
    if !launch_url.is_empty() {
        let outcome = ctx
            .finance
            .with_untracked(|s| IosShortcutParser::parse_url(&launch_url, s));
        match outcome {
            ShortcutParseOutcome::OpenQuickLog => {
                if ctx.finance.with_untracked(|s| s.is_authenticated) {
                    ctx.open_modal(ActiveModal::AiQuickLog);
                }
            }
            ShortcutParseOutcome::TransactionDetected { parsed, raw_text } => {
                if ctx.finance.with_untracked(|s| s.is_authenticated) {
                    ctx.open_modal(ActiveModal::ShortcutConfirm {
                        parsed,
                        raw_text,
                        source_label: "Apple Shortcut".into(),
                    });
                }
            }
            ShortcutParseOutcome::None => {}
        }
    }

    // Global Ctrl+K / Cmd+K search and Escape modal close
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::closure::Closure;
        use wasm_bindgen::JsCast;
        if let Some(win) = web_sys::window() {
            let on_key = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::wrap(Box::new(
                move |ev: web_sys::KeyboardEvent| {
                    let key = ev.key();
                    if (ev.ctrl_key() || ev.meta_key()) && key.eq_ignore_ascii_case("k") {
                        ev.prevent_default();
                        if ctx.finance.with_untracked(|s| s.is_authenticated) {
                            ctx.open_modal(ActiveModal::Search);
                        }
                    } else if key == "Escape" {
                        ctx.close_modal();
                    }
                },
            ));
            let _ =
                win.add_event_listener_with_callback("keydown", on_key.as_ref().unchecked_ref());
            on_key.forget();
        }
    }

    view! {
        <div class="blupp-app">
            <a class="skip-link" href="#main">"Skip to content"</a>
            <ToastHost />
            {move || {
                if ctx.show_splash.get() {
                    view! { <SplashScreen /> }.into_any()
                } else if ctx.finance.with(|s| s.is_authenticated) {
                    view! { <MainNavigationShell /> }.into_any()
                } else {
                    view! { <SignInScreen /> }.into_any()
                }
            }}
            <ModalHost />
        </div>
    }
}

#[component]
fn MainNavigationShell() -> impl IntoView {
    let ctx = use_app_ctx();
    let progress_ref = NodeRef::<leptos::html::Div>::new();
    let nav_hidden = RwSignal::new(false);

    // Passive, rAF-throttled scroll handler: zero Leptos signal churn during scroll
    #[cfg(target_arch = "wasm32")]
    {
        use std::cell::Cell;
        use std::rc::Rc;
        use wasm_bindgen::closure::Closure;
        use wasm_bindgen::JsCast;

        let last_y = Rc::new(Cell::new(0.0_f64));
        let raf_pending = Rc::new(Cell::new(false));
        if let Some(win) = web_sys::window() {
            let win_c = win.clone();
            let on_scroll = Closure::<dyn FnMut(web_sys::Event)>::wrap(Box::new(move |_| {
                if raf_pending.get() {
                    return;
                }
                raf_pending.set(true);
                let win_raf = win_c.clone();
                let last_y_raf = last_y.clone();
                let raf_flag = raf_pending.clone();
                let cb = Closure::once_into_js(move || {
                    raf_flag.set(false);
                    let y = win_raf.scroll_y().unwrap_or(0.0);
                    let prev = last_y_raf.get();
                    if y - prev > 12.0 && y > 64.0 {
                        if !nav_hidden.get_untracked() {
                            nav_hidden.set(true);
                        }
                    } else if (prev - y > 8.0 || y <= 24.0) && nav_hidden.get_untracked() {
                        nav_hidden.set(false);
                    }
                    last_y_raf.set(y);

                    if let Some(bar) = progress_ref.get_untracked() {
                        if let Some(doc) = win_raf.document() {
                            if let Some(el) = doc.document_element() {
                                let vh = win_raf
                                    .inner_height()
                                    .ok()
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(800.0);
                                let max_scroll = (el.scroll_height() as f64 - vh).max(1.0);
                                let ratio = (y / max_scroll).clamp(0.0, 1.0);
                                let style = web_sys::HtmlElement::style(&bar);
                                let _ = style.set_property("transform", &format!("scaleX({:.4})", ratio));
                                let _ = style.set_property("opacity", if ratio > 0.01 { "1" } else { "0" });
                            }
                        }
                    }
                });
                let _ = win_c.request_animation_frame(cb.unchecked_ref());
            }));
            let opts = web_sys::AddEventListenerOptions::new();
            opts.set_passive(true);
            let _ = win.add_event_listener_with_callback_and_add_event_listener_options(
                "scroll",
                on_scroll.as_ref().unchecked_ref(),
                &opts,
            );
            on_scroll.forget();
        }
    }

    let is_dark = Signal::derive(move || ctx.finance.with(|s| s.is_dark_mode()));

    let nav_home_active = move || {
        ctx.overlay.get() == ActiveOverlay::None && ctx.tab.get() == AppTab::Home
    };
    let nav_tracking_active = move || {
        ctx.overlay.get() == ActiveOverlay::None && ctx.tab.get() == AppTab::Tracking
    };
    let nav_analytics_active = move || {
        ctx.overlay.get() == ActiveOverlay::None && ctx.tab.get() == AppTab::Analytics
    };
    let nav_plan_active = move || ctx.overlay.get() == ActiveOverlay::Calendar;
    let nav_profile_active = move || {
        ctx.overlay.get() == ActiveOverlay::None && ctx.tab.get() == AppTab::Profile
    };

    view! {
        <div>
            // Top 3px Scroll Progress Indicator (direct GPU transform via NodeRef)
            <div class="scroll-progress-bar" aria-hidden="true">
                <div
                    node_ref=progress_ref
                    class="scroll-progress-fill"
                    style="transform:scaleX(0);opacity:0;"
                ></div>
            </div>

            // Persistent Desktop Top Bar (>= 960px)
            <header class="desktop-topbar">
                <div class="desktop-topbar-inner">
                    <button
                        type="button"
                        class="desktop-brand"
                        on:click=move |_| {
                            nav_hidden.set(false);
                            ctx.open_tab(AppTab::Home);
                        }
                    >
                        {move || view! { <BluppLogo size=26 icon_only=true is_dark=is_dark.get() /> }}
                        <span>"Blupp"</span>
                    </button>

                    <nav class="desktop-nav-links" aria-label="Primary navigation">
                        <button
                            type="button"
                            class=move || if nav_home_active() { "desktop-nav-btn active" } else { "desktop-nav-btn" }
                            aria-current=move || nav_home_active().then_some("page")
                            on:click=move |_| { nav_hidden.set(false); ctx.open_tab(AppTab::Home); }
                        >
                            "Home"
                        </button>
                        <button
                            type="button"
                            class=move || if nav_tracking_active() { "desktop-nav-btn active" } else { "desktop-nav-btn" }
                            aria-current=move || nav_tracking_active().then_some("page")
                            on:click=move |_| { nav_hidden.set(false); ctx.open_tab(AppTab::Tracking); }
                        >
                            "Transactions"
                        </button>
                        <button
                            type="button"
                            class=move || if nav_analytics_active() { "desktop-nav-btn active" } else { "desktop-nav-btn" }
                            aria-current=move || nav_analytics_active().then_some("page")
                            on:click=move |_| { nav_hidden.set(false); ctx.open_tab(AppTab::Analytics); }
                        >
                            "Analytics"
                        </button>
                        <button
                            type="button"
                            class=move || if nav_plan_active() { "desktop-nav-btn active" } else { "desktop-nav-btn" }
                            aria-current=move || nav_plan_active().then_some("page")
                            on:click=move |_| { nav_hidden.set(false); ctx.open_overlay(ActiveOverlay::Calendar); }
                        >
                            "Plan"
                        </button>
                        <button
                            type="button"
                            class=move || if nav_profile_active() { "desktop-nav-btn active" } else { "desktop-nav-btn" }
                            aria-current=move || nav_profile_active().then_some("page")
                            on:click=move |_| { nav_hidden.set(false); ctx.open_tab(AppTab::Profile); }
                        >
                            "Profile"
                        </button>
                    </nav>

                    <div class="desktop-topbar-actions">
                        <button
                            type="button"
                            class="btn-secondary btn-sm"
                            aria-label="Search transactions and accounts"
                            on:click=move |_| ctx.open_modal(ActiveModal::Search)
                        >
                            <MatIcon name="search" size=17 />
                            <span>"Search"</span>
                        </button>
                        <button
                            type="button"
                            class="btn-accent btn-sm"
                            on:click=move |_| ctx.open_modal(ActiveModal::QuickAdd)
                        >
                            <MatIcon name="add" size=18 />
                            <span>"Add"</span>
                        </button>
                    </div>
                </div>
            </header>

            // Active Overlay or Tab Content
            <main id="main">
                {move || match ctx.overlay.get() {
                    ActiveOverlay::Wallet => view! { <WalletScreen /> }.into_any(),
                    ActiveOverlay::Calendar => view! { <CalendarScreen /> }.into_any(),
                    ActiveOverlay::Fomo => view! { <FomoScreen /> }.into_any(),
                    ActiveOverlay::Subscriptions => view! { <SubscriptionsScreen /> }.into_any(),
                    ActiveOverlay::NotFound => view! { <NotFoundScreen /> }.into_any(),
                    ActiveOverlay::None => match ctx.tab.get() {
                        AppTab::Home => view! { <HomeScreen /> }.into_any(),
                        AppTab::Tracking => view! { <TrackingScreen /> }.into_any(),
                        AppTab::Analytics => view! { <AnalyticsScreen /> }.into_any(),
                        AppTab::Profile => view! { <ProfileScreen /> }.into_any(),
                    },
                }}
            </main>

            // Privacy Notice Banner
            <BluppCookieBanner />

            // Native iOS-Style Labeled Bottom Tab Bar (< 960px, hidden on full-screen overlays)
            <Show when=move || ctx.overlay.get() == ActiveOverlay::None>
                <nav
                    class=move || if nav_hidden.get() { "mobile-tabbar is-hidden" } else { "mobile-tabbar" }
                    aria-label="Primary navigation"
                >
                    <div class="mobile-tabbar-grid">
                        <button
                            type="button"
                            class=move || if nav_home_active() { "mobile-tab-btn active" } else { "mobile-tab-btn" }
                            aria-current=move || nav_home_active().then_some("page")
                            on:click=move |_| { nav_hidden.set(false); ctx.open_tab(AppTab::Home); }
                        >
                            <MatIcon name="grid_view" size=22 />
                            <span>"Home"</span>
                        </button>

                        <button
                            type="button"
                            class=move || if nav_tracking_active() { "mobile-tab-btn active" } else { "mobile-tab-btn" }
                            aria-current=move || nav_tracking_active().then_some("page")
                            on:click=move |_| { nav_hidden.set(false); ctx.open_tab(AppTab::Tracking); }
                        >
                            <MatIcon name="receipt_long" size=22 />
                            <span>"Activity"</span>
                        </button>

                        <button
                            type="button"
                            class="mobile-tab-add"
                            aria-label="Add transaction"
                            on:click=move |_| ctx.open_modal(ActiveModal::QuickAdd)
                        >
                            <MatIcon name="add" size=26 />
                        </button>

                        <button
                            type="button"
                            class=move || if nav_analytics_active() { "mobile-tab-btn active" } else { "mobile-tab-btn" }
                            aria-current=move || nav_analytics_active().then_some("page")
                            on:click=move |_| { nav_hidden.set(false); ctx.open_tab(AppTab::Analytics); }
                        >
                            <MatIcon name="pie_chart" size=22 />
                            <span>"Analytics"</span>
                        </button>

                        <button
                            type="button"
                            class=move || if nav_profile_active() { "mobile-tab-btn active" } else { "mobile-tab-btn" }
                            aria-current=move || nav_profile_active().then_some("page")
                            on:click=move |_| { nav_hidden.set(false); ctx.open_tab(AppTab::Profile); }
                        >
                            <MatIcon name="person" size=22 />
                            <span>"Profile"</span>
                        </button>
                    </div>
                </nav>
            </Show>
        </div>
    }
}

#[component]
fn ModalHost() -> impl IntoView {
    let ctx = use_app_ctx();

    view! {
        {move || match ctx.modal.get() {
            ActiveModal::None => ().into_any(),
            ActiveModal::QuickAdd => view! { <QuickAddSheet /> }.into_any(),
            ActiveModal::AddTransaction {
                preselected_date,
                existing_tx,
                initial_type,
            } => view! {
                <AddTransactionModal
                    preselected_date=preselected_date
                    existing_tx=existing_tx
                    initial_type=initial_type
                />
            }
            .into_any(),
            ActiveModal::AiQuickLog => view! { <AiQuickLogSheet /> }.into_any(),
            ActiveModal::AiReceiptScanner => view! { <AiReceiptScannerSheet /> }.into_any(),
            ActiveModal::AiDevilsAdvocate {
                initial_item,
                initial_price,
            } => view! {
                <AiDevilsAdvocateSheet
                    initial_item=initial_item
                    initial_price=initial_price
                />
            }
            .into_any(),
            ActiveModal::CategoryBudgets => view! { <CategoryBudgetSheet /> }.into_any(),
            ActiveModal::GeminiApiKey => view! { <GeminiApiKeyDialog /> }.into_any(),
            ActiveModal::Search => view! { <BluppSearchDialog /> }.into_any(),
            ActiveModal::MobileMenu => view! { <BluppMobileMenu /> }.into_any(),
            ActiveModal::ShortcutConfirm {
                parsed,
                raw_text,
                source_label,
            } => view! {
                <ShortcutTransactionSheet
                    parsed=parsed
                    raw_text=raw_text
                    source_label=source_label
                />
            }
            .into_any(),
            ActiveModal::Contact => view! { <ContactSupportModal /> }.into_any(),
            ActiveModal::Legal(doc) => view! { <LegalDocumentModal doc=doc /> }.into_any(),
            ActiveModal::SafeToSpendDiagnostics => {
                view! { <SafeToSpendDiagnosticsModal /> }.into_any()
            }
            ActiveModal::AvatarStudio => view! { <AvatarStudioModal /> }.into_any(),
            ActiveModal::AvatarCrop { data_url } => {
                view! { <AvatarCropModal data_url=data_url /> }.into_any()
            }
            ActiveModal::EditProfile => view! { <EditProfileModal /> }.into_any(),
            ActiveModal::ForgotPassword => view! { <ForgotPasswordModal /> }.into_any(),
            ActiveModal::SignUpVerify { email, name } => {
                view! { <SignUpVerifyModal email=email name=name /> }.into_any()
            }
            ActiveModal::ScriptableWidget => view! { <ScriptableWidgetModal /> }.into_any(),
            ActiveModal::IosShortcutsGuide => view! { <IosShortcutsGuideModal /> }.into_any(),
            ActiveModal::NetWorthFormula => view! { <NetWorthFormulaModal /> }.into_any(),
        }}
    }
}
