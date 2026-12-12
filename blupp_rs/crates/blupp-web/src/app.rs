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
use crate::components::ui::{BluppCookieBanner, MatIcon, ToastHost};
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

    // Route unknown paths to 404 screen (matching onUnknownRoute in Flutter)
    #[cfg(target_arch = "wasm32")]
    if let Some(path) = web_sys::window().and_then(|w| w.location().pathname().ok()) {
        if !path.is_empty() && path != "/" && path != "/index.html" {
            ctx.open_overlay(ActiveOverlay::NotFound);
        }
    }

    // Inspect initial URL for Apple Shortcuts / WhatsApp deep links (?action=add or ?log=...)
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
                        source_label: "Apple Shortcut Automation".into(),
                    });
                }
            }
            ShortcutParseOutcome::None => {}
        }
    }

    // Bind global Ctrl+K / Cmd+K Search & Escape modal close on WASM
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
            let _ = win.add_event_listener_with_callback("keydown", on_key.as_ref().unchecked_ref());
            on_key.forget();
        }
    }

    view! {
        <div class="blupp-app">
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
    let scroll_pct = RwSignal::new(0.0_f64);
    let nav_hidden = RwSignal::new(false);

    // Track scroll progress bar + Safari-style auto-hide bottom bar
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::closure::Closure;
        use wasm_bindgen::JsCast;
        let last_y = std::rc::Rc::new(std::cell::Cell::new(0.0_f64));
        if let Some(win) = web_sys::window() {
            let win_c = win.clone();
            let on_scroll = Closure::<dyn FnMut(web_sys::Event)>::wrap(Box::new(move |_| {
                let y = win_c.scroll_y().unwrap_or(0.0);
                let prev = last_y.get();
                if y - prev > 8.0 && y > 48.0 {
                    nav_hidden.set(true);
                } else if prev - y > 6.0 || y <= 20.0 {
                    nav_hidden.set(false);
                }
                last_y.set(y);
                if let Some(doc) = win_c.document() {
                    if let Some(el) = doc.document_element() {
                        let max_scroll =
                            (el.scroll_height() as f64 - win_c.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0)).max(1.0);
                        scroll_pct.set((y / max_scroll * 100.0).clamp(0.0, 100.0));
                    }
                }
            }));
            let _ = win.add_event_listener_with_callback("scroll", on_scroll.as_ref().unchecked_ref());
            on_scroll.forget();
        }
    }

    let slider_style = move || match ctx.tab.get() {
        AppTab::Home => "transform:translateX(0%);opacity:1;",
        AppTab::Tracking => "transform:translateX(100%);opacity:1;",
        AppTab::Analytics => "transform:translateX(200%);opacity:1;",
        AppTab::Profile => "transform:translateX(0%);opacity:0;",
    };

    view! {
        <div>
            // Top 3px Scroll Progress Bar
            <Show when=move || { scroll_pct.get() > 1.0 }>
                <div class="scroll-progress-bar">
                    <div class="scroll-progress-fill" style=move || format!("width:{:.1}%;", scroll_pct.get())></div>
                </div>
            </Show>

            // Active Overlay or Tab Content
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

            // Cookie Consent Banner
            <BluppCookieBanner />

            // Floating Frosted Split-Pill Bottom Navbar + Detached Glowing '+' FAB (hidden on full-screen overlays)
            <Show when=move || ctx.overlay.get() == ActiveOverlay::None>
                <div class=move || if nav_hidden.get() { "floating-nav-wrap hidden" } else { "floating-nav-wrap" }>
                    <div class="floating-nav-inner">
                        <nav class="nav-pill" aria-label="Primary Navigation">
                            <div class="nav-pill-slider" style=slider_style></div>
                            <button
                                class=move || if ctx.tab.get() == AppTab::Home { "nav-tab-btn active" } else { "nav-tab-btn" }
                                title="Home"
                                on:click=move |_| { nav_hidden.set(false); ctx.open_tab(AppTab::Home); }
                            >
                                <MatIcon name="grid_view" size=22 />
                            </button>
                            <button
                                class=move || if ctx.tab.get() == AppTab::Tracking { "nav-tab-btn active" } else { "nav-tab-btn" }
                                title="Transaction"
                                on:click=move |_| { nav_hidden.set(false); ctx.open_tab(AppTab::Tracking); }
                            >
                                <MatIcon name="swap_vert" size=22 />
                            </button>
                            <button
                                class=move || if ctx.tab.get() == AppTab::Analytics { "nav-tab-btn active" } else { "nav-tab-btn" }
                                title="Analytics"
                                on:click=move |_| { nav_hidden.set(false); ctx.open_tab(AppTab::Analytics); }
                            >
                                <MatIcon name="pie_chart" size=22 />
                            </button>
                        </nav>

                        <button
                            class="nav-fab"
                            title="Add"
                            on:click=move |_| ctx.open_modal(ActiveModal::QuickAdd)
                        >
                            <MatIcon name="add" size=26 />
                        </button>
                    </div>
                </div>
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
