use blupp_core::*;
use blupp_services::*;
use chrono::NaiveDateTime;
use leptos::prelude::*;
use std::sync::atomic::{AtomicU64, Ordering};

static TOAST_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTab {
    Home,
    Tracking,
    Analytics,
    Profile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveOverlay {
    None,
    Wallet,
    Calendar,
    Fomo,
    Subscriptions,
    NotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegalDoc {
    Privacy,
    Terms,
    Security,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ActiveModal {
    None,
    QuickAdd,
    AddTransaction {
        preselected_date: Option<NaiveDateTime>,
        existing_tx: Option<TransactionItem>,
        initial_type: Option<TransactionType>,
    },
    AiQuickLog,
    AiReceiptScanner,
    AiDevilsAdvocate {
        initial_item: Option<String>,
        initial_price: Option<f64>,
    },
    CategoryBudgets,
    GeminiApiKey,
    Search,
    MobileMenu,
    ShortcutConfirm {
        parsed: ParsedQuickLog,
        raw_text: String,
        source_label: String,
    },
    Contact,
    Legal(LegalDoc),
    SafeToSpendDiagnostics,
    AvatarStudio,
    AvatarCrop {
        data_url: String,
    },
    EditProfile,
    ForgotPassword,
    SignUpVerify {
        email: String,
        name: String,
    },
    ScriptableWidget,
    IosShortcutsGuide,
    NetWorthFormula,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ToastMessage {
    pub id: u64,
    pub text: String,
    pub kind: ToastKind,
}

#[derive(Clone, Copy)]
pub struct AppCtx {
    pub finance: RwSignal<FinanceState>,
    pub tab: RwSignal<AppTab>,
    pub overlay: RwSignal<ActiveOverlay>,
    pub modal: RwSignal<ActiveModal>,
    pub toasts: RwSignal<Vec<ToastMessage>>,
    pub show_splash: RwSignal<bool>,
    pub gemini_version: RwSignal<u64>,
    pub supabase: StoredValue<SupabaseClient>,
}

impl AppCtx {
    pub fn init() -> Self {
        let supabase_client = SupabaseClient::default();
        let mut initial = FinanceState::new();

        // Restore persisted user preferences
        initial.theme_mode = LocalStore::load_theme_mode();
        initial.base_currency = LocalStore::load_base_currency();
        initial.category_budgets = LocalStore::load_category_budgets();
        web_bridge::set_document_theme(initial.is_dark_mode());

        // Restore active Supabase session if present
        if let Some(session) = supabase_client.load_session() {
            initial.is_authenticated = true;
            initial.is_demo_account = false;
            initial.user_id = Some(session.user.id.clone());
            let email = session.user.email.clone().unwrap_or_default();
            initial.user_name = session.user.full_name().unwrap_or_else(|| {
                email
                    .split('@')
                    .next()
                    .unwrap_or("Member")
                    .to_string()
            });
            initial.user_email = email.clone();
            if let Some(img) = session
                .user
                .profile_image()
                .or_else(|| LocalStore::load_profile_image(&email))
            {
                initial.profile_image_base64 = Some(img);
            }
        } else if let Some(img) = LocalStore::load_profile_image("") {
            initial.profile_image_base64 = Some(img);
        }

        let ctx = Self {
            finance: RwSignal::new(initial),
            tab: RwSignal::new(AppTab::Home),
            overlay: RwSignal::new(ActiveOverlay::None),
            modal: RwSignal::new(ActiveModal::None),
            toasts: RwSignal::new(Vec::new()),
            show_splash: RwSignal::new(false),
            gemini_version: RwSignal::new(0),
            supabase: StoredValue::new(supabase_client),
        };

        // Trigger initial Supabase sync if authenticated
        if ctx.finance.with_untracked(|s| s.is_authenticated && !s.is_demo_account) {
            ctx.sync_from_supabase();
        }

        ctx
    }

    pub fn push_toast(&self, text: impl Into<String>, kind: ToastKind) {
        let id = TOAST_ID.fetch_add(1, Ordering::Relaxed);
        let msg = ToastMessage {
            id,
            text: text.into(),
            kind,
        };
        self.toasts.update(|list| list.push(msg));
        let toasts = self.toasts;
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(3400).await;
            toasts.update(|list| list.retain(|t| t.id != id));
        });
        #[cfg(not(target_arch = "wasm32"))]
        let _ = toasts;
    }

    pub fn toast_success(&self, text: impl Into<String>) {
        self.push_toast(text, ToastKind::Success);
    }

    pub fn toast_error(&self, text: impl Into<String>) {
        self.push_toast(text, ToastKind::Error);
    }

    pub fn toast_info(&self, text: impl Into<String>) {
        self.push_toast(text, ToastKind::Info);
    }

    pub fn open_tab(&self, t: AppTab) {
        self.overlay.set(ActiveOverlay::None);
        self.tab.set(t);
    }

    pub fn open_overlay(&self, ov: ActiveOverlay) {
        self.overlay.set(ov);
    }

    pub fn close_overlay(&self) {
        self.overlay.set(ActiveOverlay::None);
    }

    pub fn open_modal(&self, m: ActiveModal) {
        self.modal.set(m);
    }

    pub fn close_modal(&self) {
        self.modal.set(ActiveModal::None);
    }

    pub fn active_user_id(&self) -> String {
        self.finance
            .with_untracked(|s| s.user_id.clone())
            .unwrap_or_else(|| self.supabase.with_value(|c| c.active_user_id()))
    }

    pub fn should_sync(&self) -> bool {
        self.finance
            .with_untracked(|s| s.is_authenticated && !s.is_demo_account)
            && self.supabase.with_value(|c| c.is_configured())
    }

    pub fn set_theme(&self, mode: ThemeMode) {
        self.finance.update(|s| s.set_theme_mode(mode));
        LocalStore::save_theme_mode(mode);
        web_bridge::set_document_theme(mode == ThemeMode::Dark);
    }

    pub fn set_currency(&self, code: &str) {
        self.finance.update(|s| s.set_base_currency(code));
        LocalStore::save_base_currency(code);
    }

    pub fn sync_from_supabase(&self) {
        #[cfg(target_arch = "wasm32")]
        {
            if !self.should_sync() {
                return;
            }
            let client = self.supabase.get_value();
            let finance = self.finance;
            finance.update(|s| {
                s.is_loading_from_supabase = true;
                s.is_refreshing = true;
            });
            let ctx = *self;
            wasm_bindgen_futures::spawn_local(async move {
                let snap = client.sync_all_sequential().await;
                let mut auto_posted = Vec::new();
                finance.update(|s| {
                    if let Some(p) = snap.profile {
                        if let Some(name) = p.full_name.filter(|x| !x.is_empty()) {
                            s.user_name = name;
                        }
                        if let Some(email) = p.email.filter(|x| !x.is_empty()) {
                            s.user_email = email;
                        }
                        if let Some(phone) = p.phone {
                            s.user_phone = phone;
                        }
                        if let Some(img) = p
                            .profile_image
                            .filter(|x| !x.is_empty())
                            .or_else(|| p.avatar_url.filter(|x| !x.is_empty()))
                        {
                            LocalStore::save_profile_image(&s.user_email, &img);
                            s.profile_image_base64 = Some(img);
                        }
                        if let Some(n) = p.notifications_enabled {
                            s.notifications_enabled = n;
                        }
                        if let Some(b) = p.biometrics_enabled {
                            s.biometrics_enabled = b;
                        }
                        if let Some(mb) = p.monthly_budget {
                            s.monthly_spending_budget = mb;
                        }
                        if let Some(cb) = p.category_budgets {
                            s.category_budgets = cb;
                        }
                    }
                    if let Some(mut banks) = snap.bank_accounts {
                        for b in &mut banks {
                            if let Some(saved) = LocalStore::load_bank_color(&b.id) {
                                b.color = saved;
                            }
                        }
                        s.bank_accounts = banks;
                    }
                    if let Some(txs) = snap.transactions {
                        s.transactions = txs;
                    }
                    if let Some(invs) = snap.investments {
                        s.investments = invs;
                    }
                    if let Some(loans) = snap.loans {
                        s.loans = loans;
                    }
                    if let Some(plans) = snap.planned_expenses {
                        s.planned_expenses = plans;
                    }
                    if let Some(wish) = snap.wishlist {
                        s.total_fomo_saved = wish
                            .iter()
                            .filter(|w| w.avoided)
                            .map(|w| w.cost)
                            .sum();
                        s.fomo_wishlist = wish;
                    }
                    if let Some(subs) = snap.recurring_expenses {
                        s.recurring_expenses = subs;
                        auto_posted = s.run_subscription_automation();
                    }
                    s.is_loading_from_supabase = false;
                    s.is_refreshing = false;
                    s.is_initial_sync_done = true;
                    s.last_synced_at = now_local();
                });

                for (bill, tx, bank_upd) in auto_posted {
                    ctx.sync_sub_upsert(bill);
                    ctx.sync_tx_upsert(tx);
                    if let Some((bid, bal)) = bank_upd {
                        ctx.sync_bank_balance(bid, bal);
                    }
                }
            });
        }
    }

    pub fn sync_tx_upsert(&self, tx: TransactionItem) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.upsert_transaction(&tx).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = tx;
    }

    pub fn sync_tx_delete(&self, id: String) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.delete_transaction(&id).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = id;
    }

    pub fn sync_bank_upsert(&self, bank: BankAccount) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.upsert_bank_account(&bank).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = bank;
    }

    pub fn sync_bank_balance(&self, bank_id: String, balance: f64) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.update_bank_balance(&bank_id, balance).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (bank_id, balance);
    }

    pub fn sync_bank_color(&self, bank_id: String, color: u32) {
        LocalStore::save_bank_color(&bank_id, color);
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.update_bank_account_color(&bank_id, color).await;
            });
        }
    }

    pub fn sync_bank_delete(&self, bank_id: String) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.delete_bank_account(&bank_id).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = bank_id;
    }

    pub fn sync_inv_upsert(&self, item: InvestmentItem) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.upsert_investment(&item).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = item;
    }

    pub fn sync_inv_balance(&self, id: String, bal: f64) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.update_investment_balance(&id, bal).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (id, bal);
    }

    pub fn sync_inv_delete(&self, id: String) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.delete_investment(&id).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = id;
    }

    pub fn sync_loan_upsert(&self, loan: LoanItem) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.upsert_loan(&loan).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = loan;
    }

    pub fn sync_loan_balance(&self, id: String, rem: f64) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.update_loan_balance(&id, rem).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (id, rem);
    }

    pub fn sync_loan_delete(&self, id: String) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.delete_loan(&id).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = id;
    }

    pub fn sync_plan_upsert(&self, plan: PlannedExpense) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.upsert_planned_expense(&plan).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = plan;
    }

    pub fn sync_plan_delete(&self, id: String) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.delete_planned_expense(&id).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = id;
    }

    pub fn sync_sub_upsert(&self, bill: RecurringExpense) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.upsert_recurring_expense(&bill).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = bill;
    }

    pub fn sync_sub_delete(&self, id: String) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.delete_recurring_expense(&id).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = id;
    }

    pub fn sync_wish_upsert(&self, item: WishlistItem) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.upsert_wishlist_item(&item).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = item;
    }

    pub fn sync_wish_delete(&self, id: String) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.delete_wishlist_item(&id).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = id;
    }

    pub fn sync_profile(&self) {
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            let (name, email, phone, notif, bio, budget) = self.finance.with_untracked(|s| {
                (
                    s.user_name.clone(),
                    s.user_email.clone(),
                    s.user_phone.clone(),
                    s.notifications_enabled,
                    s.biometrics_enabled,
                    s.monthly_spending_budget,
                )
            });
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c
                    .update_user_profile(&name, &email, Some(&phone), notif, bio, budget)
                    .await;
            });
        }
    }

    pub fn sync_budgets(&self) {
        let (budget, cats) = self
            .finance
            .with_untracked(|s| (s.monthly_spending_budget, s.category_budgets.clone()));
        LocalStore::save_category_budgets(&cats);
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.update_monthly_budget(budget).await;
                let _ = c.update_category_budgets(&cats).await;
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = budget;
    }

    pub fn sync_profile_image(&self, b64: Option<String>) {
        let email = self.finance.with_untracked(|s| s.user_email.clone());
        match &b64 {
            Some(img) if !img.is_empty() => LocalStore::save_profile_image(&email, img),
            _ => LocalStore::clear_profile_image(&email),
        }
        #[cfg(target_arch = "wasm32")]
        if self.should_sync() {
            let c = self.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = c.update_user_profile_image(b64.as_deref()).await;
            });
        }
    }
}

pub fn use_app_ctx() -> AppCtx {
    expect_context::<AppCtx>()
}
