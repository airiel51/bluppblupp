use crate::currency::CurrencyManager;
use crate::models::*;
use crate::{now_epoch_millis, now_local};
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};
use std::collections::{BTreeMap, HashMap};

/// Central financial domain state (1:1 port of `blupp/lib/models/finance_state.dart`).
#[derive(Debug, Clone)]
pub struct FinanceState {
    // Auth & Profile
    pub is_authenticated: bool,
    pub is_demo_account: bool,
    pub user_id: Option<String>,
    pub user_name: String,
    pub user_email: String,
    pub user_phone: String,
    pub is_verified: bool,
    pub notifications_enabled: bool,
    pub biometrics_enabled: bool,
    pub is_auth_loading: bool,
    pub auth_error: Option<String>,
    pub requires_sign_up_verification: bool,
    pub pending_sign_up_email: String,

    // UI & Privacy
    pub is_full_screen_layout: bool,
    pub is_net_worth_hidden: bool,
    pub selected_bank_id: Option<String>,
    pub profile_image_base64: Option<String>,
    pub avatar_type: String,
    pub avatar_preset_index: usize,
    pub monogram_color_index: usize,

    // Sync & Settings
    pub is_refreshing: bool,
    pub is_loading_from_supabase: bool,
    pub is_initial_sync_done: bool,
    pub last_synced_at: NaiveDateTime,
    pub theme_mode: ThemeMode,
    pub base_currency: String,

    // Financial Data
    pub monthly_spending_budget: f64,
    pub category_budgets: HashMap<String, f64>,
    pub bank_accounts: Vec<BankAccount>,
    pub investments: Vec<InvestmentItem>,
    pub loans: Vec<LoanItem>,
    pub categories: Vec<CategoryItem>,
    pub transactions: Vec<TransactionItem>,
    pub planned_expenses: Vec<PlannedExpense>,
    pub recurring_expenses: Vec<RecurringExpense>,
    pub fomo_wishlist: Vec<WishlistItem>,
    pub total_fomo_saved: f64,
}

impl Default for FinanceState {
    fn default() -> Self {
        Self::new()
    }
}

impl FinanceState {
    /// Clean-slate unauthenticated state (matches `FinanceState(initialAuthenticated: false)`).
    pub fn new() -> Self {
        Self {
            is_authenticated: false,
            is_demo_account: false,
            user_id: None,
            user_name: String::new(),
            user_email: String::new(),
            user_phone: String::new(),
            is_verified: true,
            notifications_enabled: true,
            biometrics_enabled: true,
            is_auth_loading: false,
            auth_error: None,
            requires_sign_up_verification: false,
            pending_sign_up_email: String::new(),

            is_full_screen_layout: true,
            is_net_worth_hidden: true,
            selected_bank_id: None,
            profile_image_base64: None,
            avatar_type: "preset".to_string(),
            avatar_preset_index: 0,
            monogram_color_index: 0,

            is_refreshing: false,
            is_loading_from_supabase: false,
            is_initial_sync_done: false,
            last_synced_at: now_local(),
            theme_mode: ThemeMode::Dark,
            base_currency: "MYR".to_string(),

            monthly_spending_budget: 0.0,
            category_budgets: HashMap::new(),
            bank_accounts: Vec::new(),
            investments: Vec::new(),
            loans: Vec::new(),
            categories: CategoryItem::default_categories(),
            transactions: Vec::new(),
            planned_expenses: Vec::new(),
            recurring_expenses: Vec::new(),
            fomo_wishlist: Vec::new(),
            total_fomo_saved: 0.0,
        }
    }

    /// Demo authenticated state pre-seeded with Malaysian sample finances (`initialAuthenticated: true`).
    pub fn new_demo() -> Self {
        let mut s = Self::new();
        s.sign_in_demo();
        s
    }

    pub fn format_currency(&self, amount: f64) -> String {
        CurrencyManager::format(amount, &self.base_currency)
    }

    pub fn is_dark_mode(&self) -> bool {
        self.theme_mode == ThemeMode::Dark
    }

    pub fn has_custom_profile_image(&self) -> bool {
        self.profile_image_base64
            .as_deref()
            .map(|s| !s.is_empty())
            .unwrap_or(false)
    }

    pub fn effective_avatar_type(&self) -> &str {
        if self.has_custom_profile_image() {
            "image"
        } else {
            &self.avatar_type
        }
    }

    pub fn clear_all_data(&mut self, preserve_profile_image: bool) {
        self.bank_accounts.clear();
        self.investments.clear();
        self.loans.clear();
        self.transactions.clear();
        self.planned_expenses.clear();
        self.recurring_expenses.clear();
        self.fomo_wishlist.clear();
        self.total_fomo_saved = 0.0;
        self.monthly_spending_budget = 0.0;
        self.category_budgets.clear();
        if !preserve_profile_image {
            self.profile_image_base64 = None;
        }
    }

    pub fn load_demo_data(&mut self) {
        self.load_demo_data_at(now_local());
    }

    pub fn load_demo_data_at(&mut self, now: NaiveDateTime) {
        self.user_name = "man".to_string();
        self.user_email = "man@blupp.ai".to_string();
        self.user_phone = "+60 12-000 0000".to_string();
        self.monthly_spending_budget = 3200.0;

        self.category_budgets = HashMap::from([
            ("food".to_string(), 900.0),
            ("transport".to_string(), 350.0),
            ("groceries".to_string(), 600.0),
            ("utilities".to_string(), 450.0),
            ("entertainment".to_string(), 250.0),
            ("shopping".to_string(), 400.0),
            ("health".to_string(), 150.0),
            ("other_exp".to_string(), 100.0),
        ]);

        self.bank_accounts = vec![
            BankAccount {
                id: "mb_1".into(),
                name: "Maybank".into(),
                account_number: "•••• 8921".into(),
                balance: 4250.00,
                color: 0xFFFFB800,
                icon: "account_balance".into(),
            },
            BankAccount {
                id: "cimb_1".into(),
                name: "CIMB Bank".into(),
                account_number: "•••• 4310".into(),
                balance: 2180.50,
                color: 0xFFE53935,
                icon: "account_balance".into(),
            },
            BankAccount {
                id: "bi_1".into(),
                name: "Bank Islam".into(),
                account_number: "•••• 6742".into(),
                balance: 1450.00,
                color: 0xFF991B1B,
                icon: "account_balance".into(),
            },
        ];

        self.investments = vec![
            InvestmentItem {
                id: "asnb_1".into(),
                name: "ASNB (Amanah Saham Bumiputera)".into(),
                institution: "Permodalan Nasional Berhad".into(),
                balance: 15400.00,
                return_rate_annual: 5.25,
                notes: "Monthly auto-deduct RM 300".into(),
                icon: "savings".into(),
                color: 0xFF00C48C,
            },
            InvestmentItem {
                id: "stash_1".into(),
                name: "StashAway General Investing".into(),
                institution: "StashAway Malaysia".into(),
                balance: 3850.00,
                return_rate_annual: 7.40,
                notes: "High growth portfolio".into(),
                icon: "trending_up".into(),
                color: 0xFF7C4DFF,
            },
            InvestmentItem {
                id: "th_1".into(),
                name: "Tabung Haji Savings".into(),
                institution: "Lembaga Tabung Haji".into(),
                balance: 4500.00,
                return_rate_annual: 3.10,
                notes: "Emergency reserve fund".into(),
                icon: "shield".into(),
                color: 0xFF009688,
            },
        ];

        self.loans = vec![
            LoanItem {
                id: "spay_1".into(),
                name: "ShopeePay Later (SPayLater)".into(),
                provider: "SeaMoney Malaysia".into(),
                total_loan: 650.00,
                remaining_balance: 390.00,
                monthly_installment: 130.00,
                due_day_of_month: 10,
                icon: "shopping_bag".into(),
                color: 0xFFEE4D2D,
            },
            LoanItem {
                id: "car_1".into(),
                name: "Transport / Car Loan".into(),
                provider: "Maybank Hire Purchase".into(),
                total_loan: 36000.00,
                remaining_balance: 16800.00,
                monthly_installment: 520.00,
                due_day_of_month: 5,
                icon: "directions_car".into(),
                color: 0xFF3B82F6,
            },
            LoanItem {
                id: "grab_1".into(),
                name: "Grab PayLater".into(),
                provider: "Grab Financial Services".into(),
                total_loan: 320.00,
                remaining_balance: 180.00,
                monthly_installment: 90.00,
                due_day_of_month: 18,
                icon: "electric_scooter".into(),
                color: 0xFF00B14F,
            },
        ];

        let netflix_day = NaiveDate::from_ymd_opt(now.year(), now.month(), 5)
            .unwrap_or_else(|| now.date())
            .and_hms_opt(9, 0, 0)
            .unwrap();

        self.transactions = vec![
            TransactionItem {
                id: "tx_1".into(),
                title: "Groceries at Jaya Grocer".into(),
                amount: 145.80,
                tx_type: TransactionType::Expense,
                category_id: "groceries".into(),
                date: now - Duration::hours(4),
                bank_account_id: "mb_1".into(),
                note: Some("Weekly essentials & fresh veggies".into()),
                is_transfer: false,
            },
            TransactionItem {
                id: "tx_2".into(),
                title: "Shell Fuel V-Power".into(),
                amount: 65.00,
                tx_type: TransactionType::Expense,
                category_id: "transport".into(),
                date: now - Duration::days(1),
                bank_account_id: "mb_1".into(),
                note: Some("Full tank".into()),
                is_transfer: false,
            },
            TransactionItem {
                id: "tx_3".into(),
                title: "ShopeePay SPayLater Installment".into(),
                amount: 130.00,
                tx_type: TransactionType::Expense,
                category_id: "loan_repay".into(),
                date: now - Duration::days(2),
                bank_account_id: "cimb_1".into(),
                note: Some("Monthly gadget installment".into()),
                is_transfer: false,
            },
            TransactionItem {
                id: "tx_4".into(),
                title: "Nasi Lemak & Kopi Tealive".into(),
                amount: 28.50,
                tx_type: TransactionType::Expense,
                category_id: "food".into(),
                date: now - Duration::days(2) - Duration::hours(3),
                bank_account_id: "cimb_1".into(),
                note: Some("Lunch with colleagues".into()),
                is_transfer: false,
            },
            TransactionItem {
                id: "tx_5".into(),
                title: "Uniqlo Airism T-Shirts".into(),
                amount: 119.00,
                tx_type: TransactionType::Expense,
                category_id: "shopping".into(),
                date: now - Duration::days(3),
                bank_account_id: "bi_1".into(),
                note: Some("Weekend shopping".into()),
                is_transfer: false,
            },
            TransactionItem {
                id: "tx_6".into(),
                title: "Freelance UI Design Project".into(),
                amount: 850.00,
                tx_type: TransactionType::Income,
                category_id: "freelance".into(),
                date: now - Duration::days(4),
                bank_account_id: "mb_1".into(),
                note: Some("Milestone 2 payment".into()),
                is_transfer: false,
            },
            TransactionItem {
                id: "tx_7".into(),
                title: "Netflix & Spotify Subs".into(),
                amount: 68.00,
                tx_type: TransactionType::Expense,
                category_id: "entertainment".into(),
                date: now - Duration::days(5),
                bank_account_id: "cimb_1".into(),
                note: Some("Family plan auto-debit".into()),
                is_transfer: false,
            },
            TransactionItem {
                id: "tx_8".into(),
                title: "TNB Electric & Air Selangor".into(),
                amount: 142.30,
                tx_type: TransactionType::Expense,
                category_id: "utilities".into(),
                date: now - Duration::days(6),
                bank_account_id: "mb_1".into(),
                note: Some("Monthly condo utility bills".into()),
                is_transfer: false,
            },
            TransactionItem {
                id: "tx_sub_sub_netflix".into(),
                title: "Netflix Premium".into(),
                amount: 45.90,
                tx_type: TransactionType::Expense,
                category_id: "entertainment".into(),
                date: netflix_day,
                bank_account_id: "mb_1".into(),
                note: Some("Monthly subscription · 4K family plan".into()),
                is_transfer: false,
            },
        ];
        self.transactions.sort_by(|a, b| b.date.cmp(&a.date));

        self.planned_expenses = vec![
            PlannedExpense {
                id: "plan_1".into(),
                title: "Car Service & Engine Oil".into(),
                amount: 280.00,
                category_id: "transport".into(),
                date: now + Duration::days(2),
                is_recurring: false,
                is_paid: false,
                note: Some("10,000km scheduled maintenance".into()),
            },
            PlannedExpense {
                id: "plan_2".into(),
                title: "Shopee 10.10 Wishlist Checkout".into(),
                amount: 150.00,
                category_id: "shopping".into(),
                date: now + Duration::days(4),
                is_recurring: false,
                is_paid: false,
                note: Some("Voucher sales checkout".into()),
            },
            PlannedExpense {
                id: "plan_3".into(),
                title: "Car Loan EMI Monthly".into(),
                amount: 520.00,
                category_id: "loan_repay".into(),
                date: now + Duration::days(6),
                is_recurring: true,
                is_paid: false,
                note: Some("Auto debit Maybank HP".into()),
            },
            PlannedExpense {
                id: "plan_4".into(),
                title: "Unifi High Speed Wifi Bill".into(),
                amount: 139.00,
                category_id: "utilities".into(),
                date: now + Duration::days(9),
                is_recurring: false,
                is_paid: false,
                note: Some("Monthly internet bill".into()),
            },
            PlannedExpense {
                id: "plan_5".into(),
                title: "Weekend Groceries at Village Grocer".into(),
                amount: 180.00,
                category_id: "groceries".into(),
                date: now + Duration::days(12),
                is_recurring: false,
                is_paid: false,
                note: Some("Pantry restocking".into()),
            },
        ];

        let sub_start = NaiveDate::from_ymd_opt(now.year() - 1, 3, 1)
            .unwrap_or_else(|| now.date())
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let this_month_key = subscription_month_key(now.date());

        self.recurring_expenses = vec![
            RecurringExpense {
                id: "sub_rent".into(),
                title: "Apartment Rent".into(),
                amount: 950.00,
                category_id: "utilities".into(),
                bank_account_id: "mb_1".into(),
                day_of_month: 1,
                start_date: sub_start,
                is_active: true,
                auto_post: true,
                last_paid_month: None,
                last_transaction_id: None,
                note: None,
                created_at: sub_start,
            },
            RecurringExpense {
                id: "sub_netflix".into(),
                title: "Netflix Premium".into(),
                amount: 45.90,
                category_id: "entertainment".into(),
                bank_account_id: "mb_1".into(),
                day_of_month: 5,
                start_date: sub_start,
                is_active: true,
                auto_post: true,
                last_paid_month: Some(this_month_key),
                last_transaction_id: Some("tx_sub_sub_netflix".into()),
                note: Some("4K family plan".into()),
                created_at: sub_start,
            },
            RecurringExpense {
                id: "sub_spotify".into(),
                title: "Spotify Family".into(),
                amount: 21.90,
                category_id: "entertainment".into(),
                bank_account_id: "mb_1".into(),
                day_of_month: 12,
                start_date: sub_start,
                is_active: true,
                auto_post: true,
                last_paid_month: None,
                last_transaction_id: None,
                note: None,
                created_at: sub_start,
            },
            RecurringExpense {
                id: "sub_gym".into(),
                title: "Fitness First Membership".into(),
                amount: 129.00,
                category_id: "health".into(),
                bank_account_id: "mb_1".into(),
                day_of_month: 20,
                start_date: sub_start,
                is_active: true,
                auto_post: true,
                last_paid_month: None,
                last_transaction_id: None,
                note: None,
                created_at: sub_start,
            },
            RecurringExpense {
                id: "sub_icloud".into(),
                title: "iCloud+ 2TB".into(),
                amount: 11.90,
                category_id: "other_exp".into(),
                bank_account_id: "mb_1".into(),
                day_of_month: 28,
                start_date: sub_start,
                is_active: true,
                auto_post: true,
                last_paid_month: None,
                last_transaction_id: None,
                note: None,
                created_at: sub_start,
            },
        ];

        self.fomo_wishlist = vec![
            WishlistItem {
                id: "fomo_1".into(),
                title: "Sony WH-1000XM5 Wireless Headphones".into(),
                cost: 1399.00,
                category_id: "shopping".into(),
                added_date: now - Duration::days(8),
                ai_verdict: "FOMO Alert: You already have working earbuds!".into(),
                ai_reason: "Spending RM 1,399 drops your daily allowance from RM 58 to RM 12/day. Put in 30-day cooldown instead.".into(),
                avoided: true,
            },
            WishlistItem {
                id: "fomo_2".into(),
                title: "Mechanical Custom Keyboard Kit".into(),
                cost: 450.00,
                category_id: "shopping".into(),
                added_date: now - Duration::days(3),
                ai_verdict: "Impulse Detected: High hype factor".into(),
                ai_reason: "Waiting 30 days gives your ASNB account RM 23.60 extra compound interest instead.".into(),
                avoided: true,
            },
        ];
        self.total_fomo_saved = 1849.00;
    }

    pub fn sign_in_demo(&mut self) {
        self.clear_all_data(true);
        self.is_authenticated = true;
        self.is_demo_account = true;
        self.user_id = Some("demo-user".to_string());
        self.auth_error = None;
        self.load_demo_data();
    }

    pub fn sign_out_local(&mut self) {
        self.clear_all_data(false);
        self.is_authenticated = false;
        self.is_demo_account = false;
        self.user_id = None;
        self.user_name.clear();
        self.user_email.clear();
        self.user_phone.clear();
        self.auth_error = None;
    }

    // =========================================================================
    // COMPUTED PROPERTIES & FORMULAS
    // =========================================================================

    pub fn total_bank_balance(&self) -> f64 {
        self.bank_accounts.iter().map(|b| b.balance).sum()
    }

    pub fn total_investments_and_savings(&self) -> f64 {
        self.investments.iter().map(|i| i.balance).sum()
    }

    pub fn total_loans(&self) -> f64 {
        self.loans.iter().map(|l| l.remaining_balance).sum()
    }

    pub fn total_net_worth(&self) -> f64 {
        (self.total_bank_balance() + self.total_investments_and_savings()) - self.total_loans()
    }

    /// Exact parity with `FinanceState.isTransferOrTopUp` and Scriptable widget exclusion rules.
    /// Uses zero-allocation ASCII case-insensitive matching so repeated scans never allocate on WASM.
    pub fn is_transfer_or_top_up(&self, t: &TransactionItem) -> bool {
        fn has_icase(haystack: &str, needle: &str) -> bool {
            let h = haystack.as_bytes();
            let n = needle.as_bytes();
            if n.is_empty() {
                return true;
            }
            if n.len() > h.len() {
                return false;
            }
            h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
        }

        if t.is_transfer
            || matches!(
                t.category_id.as_str(),
                "bank_transfer" | "investment_deposit" | "investment" | "savings"
            )
        {
            return true;
        }
        let title = t.title.as_str();
        let note = t.note.as_deref().unwrap_or("");
        let has_any = |kw: &str| has_icase(title, kw) || has_icase(note, kw);

        const INVEST_KEYWORDS: &[&str] = &[
            "investment",
            "asnb",
            "tabung haji",
            "versa",
            "stashaway",
            "initial deposit",
            "deposit into",
            "funding for",
            "invest",
        ];
        if INVEST_KEYWORDS.iter().any(|k| has_any(k)) {
            return true;
        }
        let has_transfer_word = ["transfer", "topup", "top up", "top-up"]
            .iter()
            .any(|k| has_any(k));
        if !has_transfer_word {
            return false;
        }
        if has_any("bank islam") {
            return true;
        }
        const BANK_TARGETS: &[&str] = &[
            "from bank",
            "to bank",
            "bank to bank",
            "interbank",
            "inter-bank",
            "cimb",
            "maybank",
            "islam",
            "another bank",
            "internal",
        ];
        BANK_TARGETS.iter().any(|k| has_any(k))
    }

    pub fn total_transfers_this_month(&self) -> f64 {
        self.total_transfers_for_month(now_local().date())
    }

    pub fn total_transfers_for_month(&self, ref_date: NaiveDate) -> f64 {
        self.transactions
            .iter()
            .filter(|t| {
                t.date.year() == ref_date.year()
                    && t.date.month() == ref_date.month()
                    && self.is_transfer_or_top_up(t)
            })
            .map(|t| t.amount)
            .sum()
    }

    pub fn total_expenses_this_month(&self) -> f64 {
        self.total_expenses_for_month(now_local().date())
    }

    pub fn total_expenses_for_month(&self, ref_date: NaiveDate) -> f64 {
        self.transactions
            .iter()
            .filter(|t| {
                t.tx_type == TransactionType::Expense
                    && !self.is_transfer_or_top_up(t)
                    && t.date.year() == ref_date.year()
                    && t.date.month() == ref_date.month()
            })
            .map(|t| t.amount)
            .sum()
    }

    pub fn total_income_this_month(&self) -> f64 {
        self.total_income_for_month(now_local().date())
    }

    pub fn total_income_for_month(&self, ref_date: NaiveDate) -> f64 {
        self.transactions
            .iter()
            .filter(|t| {
                t.tx_type == TransactionType::Income
                    && !self.is_transfer_or_top_up(t)
                    && t.date.year() == ref_date.year()
                    && t.date.month() == ref_date.month()
            })
            .map(|t| t.amount)
            .sum()
    }

    pub fn spending_balance_left(&self) -> f64 {
        let rem = self.monthly_spending_budget - self.total_expenses_this_month();
        if rem > 0.0 {
            rem
        } else {
            0.0
        }
    }

    pub fn category_expense_breakdown(&self) -> HashMap<String, f64> {
        let today = now_local().date();
        let mut map = HashMap::new();
        for t in &self.transactions {
            if t.tx_type == TransactionType::Expense
                && !self.is_transfer_or_top_up(t)
                && t.date.year() == today.year()
                && t.date.month() == today.month()
            {
                *map.entry(t.category_id.clone()).or_insert(0.0) += t.amount;
            }
        }
        map
    }

    pub fn get_category_budget(&self, category_id: &str) -> f64 {
        self.category_budgets.get(category_id).copied().unwrap_or(0.0)
    }

    pub fn total_category_budgets_sum(&self) -> f64 {
        self.category_budgets.values().sum()
    }

    pub fn get_category_spent_this_month(&self, category_id: &str) -> f64 {
        let today = now_local().date();
        self.transactions
            .iter()
            .filter(|t| {
                t.tx_type == TransactionType::Expense
                    && t.category_id == category_id
                    && !self.is_transfer_or_top_up(t)
                    && t.date.year() == today.year()
                    && t.date.month() == today.month()
            })
            .map(|t| t.amount)
            .sum()
    }

    pub fn get_category_budget_remaining(&self, category_id: &str) -> f64 {
        let budget = self.get_category_budget(category_id);
        if budget <= 0.0 {
            return 0.0;
        }
        budget - self.get_category_spent_this_month(category_id)
    }

    pub fn get_category_budget_progress(&self, category_id: &str) -> f64 {
        let budget = self.get_category_budget(category_id);
        if budget <= 0.0 {
            return 0.0;
        }
        (self.get_category_spent_this_month(category_id) / budget).clamp(0.0, 2.0)
    }

    // --- Financial Health Score & Ratios ---

    pub fn financial_health_score(&self) -> i32 {
        let total_assets = self.total_bank_balance() + self.total_investments_and_savings();
        let total_debt = self.total_loans();
        let mut score = 0;

        if total_debt <= 0.0 {
            score += 35;
        } else {
            let ratio = total_assets / total_debt;
            score += if ratio >= 3.0 {
                35
            } else if ratio >= 2.0 {
                28
            } else if ratio >= 1.2 {
                20
            } else {
                10
            };
        }

        if self.monthly_spending_budget > 0.0 {
            let rem_ratio = self.spending_balance_left() / self.monthly_spending_budget;
            score += if rem_ratio >= 0.5 {
                35
            } else if rem_ratio >= 0.25 {
                26
            } else if rem_ratio > 0.0 {
                18
            } else {
                5
            };
        } else {
            score += 30;
        }

        let buffer = if self.monthly_spending_budget > 0.0 {
            total_assets / self.monthly_spending_budget
        } else {
            total_assets / 1000.0
        };
        score += if buffer >= 5.0 {
            30
        } else if buffer >= 2.5 {
            22
        } else if buffer >= 1.0 {
            15
        } else {
            8
        };

        score.clamp(0, 100)
    }

    pub fn financial_health_grade(&self) -> &'static str {
        match self.financial_health_score() {
            90..=100 => "A+ Sovereign",
            80..=89 => "A Excellent",
            70..=79 => "B+ Strong",
            60..=69 => "B Steady",
            _ => "C Focused",
        }
    }

    pub fn savings_rate_percentage(&self) -> f64 {
        let inc = self.total_income_this_month();
        if inc <= 0.0 {
            return 0.0;
        }
        (((inc - self.total_expenses_this_month()) / inc) * 100.0).clamp(0.0, 100.0)
    }

    pub fn budget_used_percentage(&self) -> f64 {
        if self.monthly_spending_budget <= 0.0 {
            return 0.0;
        }
        ((self.total_expenses_this_month() / self.monthly_spending_budget) * 100.0)
            .clamp(0.0, 100.0)
    }

    pub fn asset_to_debt_ratio(&self) -> f64 {
        let loans = self.total_loans();
        if loans <= 0.0 {
            return 99.9;
        }
        (self.total_bank_balance() + self.total_investments_and_savings()) / loans
    }

    // --- Safe-to-Spend Radar ---

    pub fn days_remaining_in_month(&self) -> u32 {
        let today = now_local().date();
        let last_day = days_in_month(today.year(), today.month());
        (last_day.saturating_sub(today.day()) + 1).clamp(1, 31)
    }

    pub fn upcoming_committed_expenses_this_month(&self) -> f64 {
        let today = now_local().date();
        let tomorrow = today + Duration::days(1);
        let last_day = days_in_month(today.year(), today.month());
        let end_of_month = NaiveDate::from_ymd_opt(today.year(), today.month(), last_day)
            .unwrap_or(today)
            .and_hms_opt(23, 59, 59)
            .unwrap();
        let tomorrow_start = tomorrow.and_hms_opt(0, 0, 0).unwrap();

        self.planned_expenses
            .iter()
            .filter(|p| !p.is_paid && p.date >= tomorrow_start && p.date <= end_of_month)
            .map(|p| p.amount)
            .sum()
    }

    pub fn ai_safe_to_spend_radar(&self) -> AiSafeToSpendRadar {
        let now = now_local();
        let days = self.days_remaining_in_month();
        let committed = self.upcoming_committed_expenses_this_month();
        let liquid_pool = (self.spending_balance_left() - committed).max(0.0);
        let safe_daily = if days > 0 {
            liquid_pool / (days as f64)
        } else {
            0.0
        };
        let spent_today = self.today_expense_total();
        let buffer_remaining = safe_daily - spent_today;
        let days_passed = now.day();
        let avg_daily_burn = if days_passed > 0 {
            self.total_expenses_this_month() / (days_passed as f64)
        } else {
            safe_daily
        };
        let projected_surplus =
            (self.monthly_spending_budget - (avg_daily_burn * 30.0)).max(-999_999.0);

        let (zone, zone_color, zone_icon, status_headline, status_advice) =
            if buffer_remaining > safe_daily * 0.25 || (safe_daily == 0.0 && spent_today == 0.0) {
                (
                    BurnRadarZone::Safe,
                    0xFF10B981,
                    "shield".to_string(),
                    "Smooth Sailing".to_string(),
                    format!(
                        "You have {} safe buffer left for today. Keep this pace to finish with a liquid surplus.",
                        self.format_currency(buffer_remaining.max(0.0))
                    ),
                )
            } else if buffer_remaining >= 0.0 {
                (
                    BurnRadarZone::Caution,
                    0xFFF59E0B,
                    "speed".to_string(),
                    "Caution".to_string(),
                    format!(
                        "Only {} buffer remaining today. Delay non-essential purchases until tomorrow.",
                        self.format_currency(buffer_remaining)
                    ),
                )
            } else {
                (
                    BurnRadarZone::Over,
                    0xFFEF4444,
                    "local_fire_department".to_string(),
                    "Burn Overdrive".to_string(),
                    format!(
                        "Today's spending surpassed radar by {}. AI recommends a zero-spend day tomorrow to rebalance your runway.",
                        self.format_currency(buffer_remaining.abs())
                    ),
                )
            };

        AiSafeToSpendRadar {
            safe_daily_allowance: safe_daily,
            spent_today,
            safe_buffer_remaining_today: buffer_remaining,
            days_remaining_in_month: days,
            upcoming_committed_spending: committed,
            uncommitted_liquid_pool: liquid_pool,
            zone,
            projected_month_end_surplus: projected_surplus,
            status_headline,
            status_advice,
            zone_color,
            zone_icon,
        }
    }

    // --- AI Financial Diagnosis ---

    pub fn ai_diagnosis(&self) -> AiFinancialDiagnosis {
        let savings = self.savings_rate_percentage();
        let budget_used = self.budget_used_percentage();
        let has_investments = !self.investments.is_empty();
        let total_inv = self.total_investments_and_savings();
        let total_debt = self.total_loans();
        let fomo_count = self.fomo_wishlist.iter().filter(|w| w.avoided).count();
        let net_worth = self.total_net_worth();

        if savings >= 35.0 && has_investments && total_debt == 0.0 {
            AiFinancialDiagnosis {
                archetype: "⚡ High-Yield Wealth Accelerator".into(),
                title: "High-Yield Wealth Accelerator".into(),
                subtitle: "Aggressive compounding with zero debt drag".into(),
                confidence: "96% AI Match".into(),
                diagnosis_summary: format!(
                    "You retain {:.0}% of your income with active compounding assets and zero debt drag.",
                    savings
                ),
                traits: vec![
                    "High savings velocity".into(),
                    "Debt-free balance sheet".into(),
                    "Active investment allocation".into(),
                ],
                level_up_action: "Automate monthly contributions to maximize long-term compounding."
                    .into(),
                badge_color: 0xFF10B981,
                icon: "bolt".into(),
            }
        } else if fomo_count >= 2 && budget_used <= 75.0 {
            AiFinancialDiagnosis {
                archetype: "🛡️ Disciplined Saver & FOMO Shield".into(),
                title: "Disciplined Saver & FOMO Shield".into(),
                subtitle: "Immune to impulse triggers and flash sales".into(),
                confidence: "94% AI Match".into(),
                diagnosis_summary: format!(
                    "You intercepted {} impulse purchases saving {} while keeping budget usage at {:.0}%.",
                    fomo_count,
                    self.format_currency(self.total_fomo_saved),
                    budget_used
                ),
                traits: vec![
                    "Impulse resistant".into(),
                    "Budget disciplined".into(),
                    "Intentional spender".into(),
                ],
                level_up_action: "Channel your avoided FOMO savings directly into ASNB or ETFs."
                    .into(),
                badge_color: 0xFF00E5FF,
                icon: "shield".into(),
            }
        } else if has_investments && total_inv >= net_worth * 0.35 && net_worth > 1000.0 {
            AiFinancialDiagnosis {
                archetype: "💎 Diamond Hands Compounding Sovereign".into(),
                title: "Diamond Hands Compounding Sovereign".into(),
                subtitle: "Long-term capital builder".into(),
                confidence: "95% AI Match".into(),
                diagnosis_summary: format!(
                    "Over 35% of your net worth ({}) is working in investments & savings.",
                    self.format_currency(total_inv)
                ),
                traits: vec![
                    "Asset-heavy net worth".into(),
                    "Long-term focus".into(),
                    "Compounding discipline".into(),
                ],
                level_up_action: "Rebalance high-yield positions annually to lock in gains.".into(),
                badge_color: 0xFF8B5CF6,
                icon: "diamond".into(),
            }
        } else if budget_used <= 60.0 && self.total_expenses_this_month() > 0.0 {
            AiFinancialDiagnosis {
                archetype: "🌿 Mindful Minimalist & Cash Optimizer".into(),
                title: "Mindful Minimalist & Cash Optimizer".into(),
                subtitle: "Lean monthly burn with ample runway".into(),
                confidence: "92% AI Match".into(),
                diagnosis_summary: format!(
                    "Only {:.0}% of your monthly spending target has been used so far.",
                    budget_used
                ),
                traits: vec![
                    "Controlled burn rate".into(),
                    "Healthy cash buffer".into(),
                    "Mindful spending".into(),
                ],
                level_up_action: "Move surplus monthly cash into a high-yield reserve.".into(),
                badge_color: 0xFF14B8A6,
                icon: "spa".into(),
            }
        } else if total_debt > 0.0 {
            AiFinancialDiagnosis {
                archetype: "🎯 Tactical Debt Eliminator & Rebuilder".into(),
                title: "Tactical Debt Eliminator & Rebuilder".into(),
                subtitle: "Systematically reducing liabilities".into(),
                confidence: "91% AI Match".into(),
                diagnosis_summary: format!(
                    "You're actively managing {} in liabilities while tracking cashflow.",
                    self.format_currency(total_debt)
                ),
                traits: vec![
                    "Debt aware".into(),
                    "Structured repayment".into(),
                    "Rebuilding net worth".into(),
                ],
                level_up_action:
                    "Target the smallest or highest-interest liability first for quick momentum."
                        .into(),
                badge_color: 0xFFF59E0B,
                icon: "track_changes".into(),
            }
        } else {
            AiFinancialDiagnosis {
                archetype: "🌱 Foundation Wealth Builder".into(),
                title: "Foundation Wealth Builder".into(),
                subtitle: "Building clarity across accounts and habits".into(),
                confidence: "89% AI Match".into(),
                diagnosis_summary:
                    "You are establishing strong financial visibility and monthly routines.".into(),
                traits: vec![
                    "Building visibility".into(),
                    "Fresh momentum".into(),
                    "Goal oriented".into(),
                ],
                level_up_action: "Set a monthly budget and link your main bank wallet.".into(),
                badge_color: 0xFF38BDF8,
                icon: "eco".into(),
            }
        }
    }

    pub fn user_persona(&self) -> String {
        self.ai_diagnosis().archetype
    }

    // --- Calendar & Planned Expenses ---

    pub fn next_week_planned_spending(&self) -> f64 {
        let today = now_local().date();
        let start_of_today = today.and_hms_opt(0, 0, 0).unwrap();
        let end_of_week = start_of_today + Duration::days(7) + Duration::hours(23) + Duration::minutes(59);
        self.planned_expenses
            .iter()
            .filter(|p| !p.is_paid && p.date >= start_of_today && p.date < end_of_week)
            .map(|p| p.amount)
            .sum()
    }

    pub fn get_planned_expenses_for_date(&self, date: NaiveDate) -> Vec<&PlannedExpense> {
        self.planned_expenses
            .iter()
            .filter(|p| p.date.date() == date)
            .collect()
    }

    pub fn get_planned_total_for_date(&self, date: NaiveDate) -> f64 {
        self.planned_expenses
            .iter()
            .filter(|p| !p.is_paid && p.date.date() == date)
            .map(|p| p.amount)
            .sum()
    }

    pub fn get_transactions_for_date(&self, date: NaiveDate) -> Vec<&TransactionItem> {
        self.transactions
            .iter()
            .filter(|t| t.date.date() == date)
            .collect()
    }

    pub fn get_transactions_total_for_date(
        &self,
        date: NaiveDate,
        tx_type: TransactionType,
    ) -> f64 {
        self.transactions
            .iter()
            .filter(|t| {
                t.date.date() == date && t.tx_type == tx_type && !self.is_transfer_or_top_up(t)
            })
            .map(|t| t.amount)
            .sum()
    }

    // --- Expense History Aggregations ---

    pub fn today_expense_total(&self) -> f64 {
        self.get_transactions_total_for_date(now_local().date(), TransactionType::Expense)
    }

    pub fn yesterday_expense_total(&self) -> f64 {
        let yesterday = now_local().date() - Duration::days(1);
        self.get_transactions_total_for_date(yesterday, TransactionType::Expense)
    }

    pub fn daily_expense_history(&self) -> Vec<DailyExpenseGroup> {
        let mut expenses: Vec<TransactionItem> = self
            .transactions
            .iter()
            .filter(|t| t.tx_type == TransactionType::Expense && !self.is_transfer_or_top_up(t))
            .cloned()
            .collect();
        expenses.sort_by(|a, b| b.date.cmp(&a.date));

        let mut grouped: BTreeMap<NaiveDate, Vec<TransactionItem>> = BTreeMap::new();
        for tx in expenses {
            grouped.entry(tx.date.date()).or_default().push(tx);
        }

        grouped
            .into_iter()
            .rev()
            .map(|(_, items)| {
                let total_expense = items.iter().map(|t| t.amount).sum();
                let date = items[0].date;
                DailyExpenseGroup {
                    date,
                    total_expense,
                    items,
                }
            })
            .collect()
    }

    pub fn weekly_expense_history(&self) -> Vec<WeeklyExpenseGroup> {
        let today = now_local().date();
        let days_from_mon = today.weekday().num_days_from_monday() as i64;
        let current_monday = today - Duration::days(days_from_mon);

        let mut groups = Vec::new();
        for w in 0..=8usize {
            let week_start = current_monday - Duration::days((w * 7) as i64);
            let week_end = week_start + Duration::days(6);
            let start_dt = week_start.and_hms_opt(0, 0, 0).unwrap();
            let end_dt = week_end.and_hms_opt(23, 59, 59).unwrap();

            let mut week_items: Vec<TransactionItem> = self
                .transactions
                .iter()
                .filter(|t| {
                    t.tx_type == TransactionType::Expense
                        && !self.is_transfer_or_top_up(t)
                        && t.date >= start_dt
                        && t.date <= end_dt
                })
                .cloned()
                .collect();
            week_items.sort_by(|a, b| b.date.cmp(&a.date));

            if week_items.is_empty() && w >= 2 {
                continue;
            }

            let mut daily_spending = [0.0_f64; 7];
            let mut total_expense = 0.0;
            for tx in &week_items {
                let idx = (tx.date.weekday().num_days_from_monday() as usize).min(6);
                daily_spending[idx] += tx.amount;
                total_expense += tx.amount;
            }

            groups.push(WeeklyExpenseGroup {
                week_index: w,
                start_date: week_start,
                end_date: week_end,
                total_expense,
                daily_spending,
                items: week_items,
            });
        }
        groups
    }

    pub fn this_week_expense_total(&self) -> f64 {
        self.weekly_expense_history()
            .first()
            .map(|g| g.total_expense)
            .unwrap_or(0.0)
    }

    pub fn last_week_expense_total(&self) -> f64 {
        let hist = self.weekly_expense_history();
        hist.get(1).map(|g| g.total_expense).unwrap_or(0.0)
    }

    pub fn monthly_expense_history(&self) -> Vec<MonthlyExpenseGroup> {
        let today = now_local().date();
        let mut grouped: BTreeMap<(i32, u32), Vec<TransactionItem>> = BTreeMap::new();
        grouped.entry((today.year(), today.month())).or_default();

        for tx in &self.transactions {
            if tx.tx_type == TransactionType::Expense && !self.is_transfer_or_top_up(tx) {
                grouped
                    .entry((tx.date.year(), tx.date.month()))
                    .or_default()
                    .push(tx.clone());
            }
        }

        grouped
            .into_iter()
            .rev()
            .map(|((year, month), mut items)| {
                items.sort_by(|a, b| b.date.cmp(&a.date));
                let mut total_expense = 0.0;
                let mut category_breakdown = HashMap::new();
                for tx in &items {
                    total_expense += tx.amount;
                    *category_breakdown
                        .entry(tx.category_id.clone())
                        .or_insert(0.0) += tx.amount;
                }
                MonthlyExpenseGroup {
                    year,
                    month,
                    total_expense,
                    category_breakdown,
                    items,
                }
            })
            .collect()
    }

    // --- Recurring Expenses / Subscriptions ---

    pub fn active_recurring_expenses(&self) -> Vec<&RecurringExpense> {
        self.recurring_expenses
            .iter()
            .filter(|r| r.is_active)
            .collect()
    }

    pub fn get_recurring_by_id(&self, id: &str) -> Option<&RecurringExpense> {
        self.recurring_expenses.iter().find(|r| r.id == id)
    }

    pub fn monthly_recurring_total(&self) -> f64 {
        self.recurring_expenses
            .iter()
            .filter(|r| r.is_active)
            .map(|r| r.amount)
            .sum()
    }

    pub fn recurring_due_this_month(&self) -> Vec<&RecurringExpense> {
        let today = now_local().date();
        let mut due: Vec<&RecurringExpense> = self
            .recurring_expenses
            .iter()
            .filter(|r| {
                r.is_active
                    && r.started_by_date(today)
                    && !r.is_paid_for(today)
                    && r.due_date_for(today) <= today
            })
            .collect();
        due.sort_by_key(|r| r.due_date_for(today));
        due
    }

    pub fn recurring_due_total(&self) -> f64 {
        self.recurring_due_this_month()
            .iter()
            .map(|r| r.amount)
            .sum()
    }

    pub fn recurring_paid_count_this_month(&self) -> usize {
        let today = now_local().date();
        self.recurring_expenses
            .iter()
            .filter(|r| r.is_active && r.is_paid_for(today))
            .count()
    }

    pub fn recurring_paid_total_this_month(&self) -> f64 {
        let today = now_local().date();
        self.recurring_expenses
            .iter()
            .filter(|r| r.is_active && r.is_paid_for(today))
            .map(|r| r.amount)
            .sum()
    }

    pub fn next_recurring_due(&self) -> Option<&RecurringExpense> {
        let today = now_local().date();
        let mut unpaid: Vec<&RecurringExpense> = self
            .recurring_expenses
            .iter()
            .filter(|r| r.is_active && !r.is_paid_for(today))
            .collect();
        unpaid.sort_by_key(|r| r.due_date_for(today));
        unpaid.into_iter().next()
    }

    // --- Lookups ---

    pub fn get_category_by_id(&self, id: &str) -> CategoryItem {
        self.categories
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .unwrap_or_else(CategoryItem::fallback_general)
    }

    /// Finds bank by ID; matches Dart quirk by falling back to first bank if not found.
    pub fn get_bank_by_id(&self, id: &str) -> Option<&BankAccount> {
        self.bank_accounts
            .iter()
            .find(|b| b.id == id)
            .or_else(|| self.bank_accounts.first())
    }

    pub fn get_bank_by_id_exact(&self, id: &str) -> Option<&BankAccount> {
        self.bank_accounts.iter().find(|b| b.id == id)
    }

    fn get_bank_index_with_fallback(&self, id: &str) -> Option<usize> {
        self.bank_accounts
            .iter()
            .position(|b| b.id == id)
            .or_else(|| if self.bank_accounts.is_empty() { None } else { Some(0) })
    }

    pub fn get_investment_by_id(&self, id: &str) -> Option<&InvestmentItem> {
        self.investments.iter().find(|i| i.id == id)
    }

    pub fn get_loan_by_id(&self, id: &str) -> Option<&LoanItem> {
        self.loans.iter().find(|l| l.id == id)
    }

    pub fn last_synced_formatted(&self) -> String {
        let diff = now_local() - self.last_synced_at;
        let secs = diff.num_seconds();
        if secs < 45 {
            "Just now".to_string()
        } else if secs < 3600 {
            format!("{}m ago", diff.num_minutes().max(1))
        } else if secs < 86400 {
            format!("{}h ago", diff.num_hours().max(1))
        } else {
            format!(
                "{}/{}/{}",
                self.last_synced_at.day(),
                self.last_synced_at.month(),
                self.last_synced_at.year()
            )
        }
    }

    /// Generates the unique Scriptable widget raw GitHub URL for this account.
    pub fn scriptable_widget_url(active_user_id: &str) -> String {
        format!(
            "https://raw.githubusercontent.com/airiel51/bluppblupp/main/scriptable/blupp_daily_limit_widget.js?uid={}",
            urlencoding::encode(active_user_id)
        )
    }

    /// Generates the 3-line Scriptable JS loader snippet for this account.
    pub fn scriptable_loader_code(active_user_id: &str) -> String {
        let script_url = Self::scriptable_widget_url(active_user_id);
        format!(
            "globalThis.BLUPP_USER_ID = \"{}\";\nconst code = await new Request(\"{}&t=\" + Date.now()).loadString();\nawait eval(`(async () => {{ ${{code}} }})()`);",
            active_user_id, script_url
        )
    }

    // =========================================================================
    // MUTATIONS
    // =========================================================================

    pub fn set_monthly_budget(&mut self, new_budget: f64) {
        self.monthly_spending_budget = new_budget.max(0.0);
    }

    pub fn set_category_budget(
        &mut self,
        category_id: &str,
        amount: f64,
        sync_overall_budget: bool,
    ) {
        if amount <= 0.0 {
            self.category_budgets.remove(category_id);
        } else {
            self.category_budgets.insert(category_id.to_string(), amount);
        }
        if sync_overall_budget && !self.category_budgets.is_empty() {
            self.monthly_spending_budget = self.total_category_budgets_sum();
        }
    }

    pub fn set_all_category_budgets(
        &mut self,
        budgets: HashMap<String, f64>,
        sync_overall_budget: bool,
    ) {
        self.category_budgets = budgets.into_iter().filter(|(_, v)| *v > 0.0).collect();
        if sync_overall_budget && !self.category_budgets.is_empty() {
            self.monthly_spending_budget = self.total_category_budgets_sum();
        }
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.theme_mode = mode;
    }

    pub fn set_base_currency(&mut self, code: &str) {
        self.base_currency = CurrencyManager::get_currency(code).code.to_string();
    }

    pub fn set_profile_image(&mut self, base64_img: String) {
        self.profile_image_base64 = Some(base64_img);
        self.avatar_type = "image".to_string();
    }

    pub fn remove_profile_picture(&mut self) {
        self.profile_image_base64 = None;
        self.avatar_type = "preset".to_string();
    }

    pub fn set_avatar_preset(&mut self, index: usize) {
        self.profile_image_base64 = None;
        self.avatar_type = "preset".to_string();
        self.avatar_preset_index = index % CHARACTER_AVATAR_PRESETS.len();
    }

    pub fn set_monogram_color(&mut self, index: usize) {
        self.profile_image_base64 = None;
        self.avatar_type = "monogram".to_string();
        self.monogram_color_index = index % MONOGRAM_GRADIENTS.len();
    }

    pub fn update_profile(&mut self, name: &str, email: &str, phone: Option<&str>) {
        self.user_name = name.trim().to_string();
        self.user_email = email.trim().to_string();
        if let Some(p) = phone {
            if !p.trim().is_empty() {
                self.user_phone = p.trim().to_string();
            }
        }
    }

    pub fn toggle_notifications(&mut self, val: bool) {
        self.notifications_enabled = val;
    }

    pub fn toggle_biometrics(&mut self, val: bool) {
        self.biometrics_enabled = val;
    }

    /// Adds a transaction, sorts chronologically descending, and optionally adjusts the bank balance.
    /// Returns the updated bank `(bank_id, new_balance)` if a bank balance was changed.
    pub fn add_transaction(
        &mut self,
        tx: TransactionItem,
        update_bank_balance: bool,
    ) -> Option<(String, f64)> {
        let mut updated_bank = None;
        if update_bank_balance {
            if let Some(idx) = self.get_bank_index_with_fallback(&tx.bank_account_id) {
                let bank = &mut self.bank_accounts[idx];
                match tx.tx_type {
                    TransactionType::Expense => {
                        bank.balance = (bank.balance - tx.amount).max(0.0);
                    }
                    TransactionType::Income => {
                        bank.balance += tx.amount;
                    }
                }
                updated_bank = Some((bank.id.clone(), bank.balance));
            }
        }
        self.transactions.push(tx);
        self.transactions.sort_by(|a, b| b.date.cmp(&a.date));
        updated_bank
    }

    /// Edits an existing transaction and reconciles bank balances if requested.
    /// Returns all affected `(bank_id, new_balance)` pairs.
    pub fn update_transaction(
        &mut self,
        old_tx: &TransactionItem,
        new_tx: TransactionItem,
        update_bank_balance: bool,
    ) -> Vec<(String, f64)> {
        let mut updated_banks = Vec::new();
        let Some(pos) = self.transactions.iter().position(|t| t.id == old_tx.id) else {
            return updated_banks;
        };

        if update_bank_balance {
            if let Some(old_idx) = self.get_bank_index_with_fallback(&old_tx.bank_account_id) {
                let bank = &mut self.bank_accounts[old_idx];
                match old_tx.tx_type {
                    TransactionType::Expense => bank.balance += old_tx.amount,
                    TransactionType::Income => bank.balance = (bank.balance - old_tx.amount).max(0.0),
                }
                updated_banks.push((bank.id.clone(), bank.balance));
            }
            if let Some(new_idx) = self.get_bank_index_with_fallback(&new_tx.bank_account_id) {
                let bank = &mut self.bank_accounts[new_idx];
                match new_tx.tx_type {
                    TransactionType::Expense => bank.balance = (bank.balance - new_tx.amount).max(0.0),
                    TransactionType::Income => bank.balance += new_tx.amount,
                }
                if let Some(existing) = updated_banks.iter_mut().find(|(id, _)| *id == bank.id) {
                    existing.1 = bank.balance;
                } else {
                    updated_banks.push((bank.id.clone(), bank.balance));
                }
            }
        }

        self.transactions[pos] = new_tx;
        self.transactions.sort_by(|a, b| b.date.cmp(&a.date));
        updated_banks
    }

    /// Deletes a transaction and reverses its bank balance impact.
    pub fn delete_transaction(&mut self, id: &str) -> Option<(TransactionItem, Option<(String, f64)>)> {
        let pos = self.transactions.iter().position(|t| t.id == id)?;
        let tx = self.transactions.remove(pos);
        let mut updated_bank = None;
        if let Some(idx) = self.get_bank_index_with_fallback(&tx.bank_account_id) {
            let bank = &mut self.bank_accounts[idx];
            match tx.tx_type {
                TransactionType::Expense => bank.balance += tx.amount,
                TransactionType::Income => bank.balance = (bank.balance - tx.amount).max(0.0),
            }
            updated_bank = Some((bank.id.clone(), bank.balance));
        }
        Some((tx, updated_bank))
    }

    // --- Banks ---

    pub fn add_bank_account(
        &mut self,
        name: String,
        account_number: String,
        initial_balance: f64,
        color: u32,
    ) -> BankAccount {
        let bank = BankAccount {
            id: format!("bank_{}", now_epoch_millis()),
            name,
            account_number,
            balance: initial_balance,
            color,
            icon: "account_balance".into(),
        };
        self.bank_accounts.push(bank.clone());
        bank
    }

    pub fn delete_bank_account(&mut self, id: &str) -> bool {
        let before = self.bank_accounts.len();
        self.bank_accounts.retain(|b| b.id != id);
        self.bank_accounts.len() != before
    }

    pub fn update_bank_account_color(&mut self, id: &str, new_color: u32) -> bool {
        if let Some(bank) = self.bank_accounts.iter_mut().find(|b| b.id == id) {
            bank.color = new_color;
            true
        } else {
            false
        }
    }

    pub fn set_bank_balance(&mut self, bank_id: &str, new_balance: f64) -> Option<(String, f64)> {
        let idx = self.get_bank_index_with_fallback(bank_id)?;
        self.bank_accounts[idx].balance = new_balance;
        Some((self.bank_accounts[idx].id.clone(), new_balance))
    }

    /// Moves money between two banks without affecting living expenses.
    /// Returns `(from_bank_bal, to_bank_bal, out_tx, in_tx)` on success.
    pub fn transfer_between_banks(
        &mut self,
        from_bank_id: &str,
        to_bank_id: &str,
        amount: f64,
        note: Option<String>,
    ) -> Option<((String, f64), (String, f64), TransactionItem, TransactionItem)> {
        if from_bank_id == to_bank_id || amount <= 0.0 {
            return None;
        }
        let from_idx = self.bank_accounts.iter().position(|b| b.id == from_bank_id)?;
        let to_idx = self.bank_accounts.iter().position(|b| b.id == to_bank_id)?;
        if self.bank_accounts[from_idx].balance < amount {
            return None;
        }

        self.bank_accounts[from_idx].balance -= amount;
        self.bank_accounts[to_idx].balance += amount;

        let from_name = self.bank_accounts[from_idx].name.clone();
        let to_name = self.bank_accounts[to_idx].name.clone();
        let from_bal = (self.bank_accounts[from_idx].id.clone(), self.bank_accounts[from_idx].balance);
        let to_bal = (self.bank_accounts[to_idx].id.clone(), self.bank_accounts[to_idx].balance);

        let now = now_local();
        let ms = now_epoch_millis();

        let out_tx = TransactionItem {
            id: format!("tx_tf_out_{}", ms),
            title: format!("Transfer to {}", to_name),
            amount,
            tx_type: TransactionType::Expense,
            category_id: "bank_transfer".into(),
            date: now,
            bank_account_id: from_bank_id.to_string(),
            note: Some(
                note.clone()
                    .unwrap_or_else(|| format!("Transfer from {} to {}", from_name, to_name)),
            ),
            is_transfer: true,
        };
        let in_tx = TransactionItem {
            id: format!("tx_tf_in_{}", ms + 1),
            title: format!("Top-Up from {}", from_name),
            amount,
            tx_type: TransactionType::Income,
            category_id: "bank_transfer".into(),
            date: now,
            bank_account_id: to_bank_id.to_string(),
            note: Some(note.unwrap_or_else(|| format!("Received from {}", from_name))),
            is_transfer: true,
        };

        self.transactions.insert(0, out_tx.clone());
        self.transactions.insert(0, in_tx.clone());

        Some((from_bal, to_bal, out_tx, in_tx))
    }

    /// Tops up a bank directly (as a transfer) or transfers from another bank.
    pub fn add_money_to_bank(
        &mut self,
        bank_id: &str,
        amount: f64,
        note: Option<String>,
        from_bank_id: Option<&str>,
    ) -> (Vec<(String, f64)>, Vec<TransactionItem>) {
        if let Some(src) = from_bank_id {
            if !src.is_empty() && src != bank_id {
                if let Some((b1, b2, t1, t2)) =
                    self.transfer_between_banks(src, bank_id, amount, note)
                {
                    return (vec![b1, b2], vec![t1, t2]);
                }
                return (vec![], vec![]);
            }
        }

        if amount <= 0.0 {
            return (vec![], vec![]);
        }
        let Some(idx) = self.get_bank_index_with_fallback(bank_id) else {
            return (vec![], vec![]);
        };

        self.bank_accounts[idx].balance += amount;
        let resolved_id = self.bank_accounts[idx].id.clone();
        let bank_name = self.bank_accounts[idx].name.clone();
        let new_bal = self.bank_accounts[idx].balance;

        let tx = TransactionItem {
            id: format!("tx_topup_{}", now_epoch_millis()),
            title: format!("{} Top-Up", bank_name),
            amount,
            tx_type: TransactionType::Income,
            category_id: "bank_transfer".into(),
            date: now_local(),
            bank_account_id: resolved_id.clone(),
            note: Some(note.unwrap_or_else(|| format!("Top up into {}", bank_name))),
            is_transfer: true,
        };
        self.transactions.insert(0, tx.clone());
        (vec![(resolved_id, new_bal)], vec![tx])
    }

    pub fn minus_money_from_bank(
        &mut self,
        bank_id: &str,
        amount: f64,
        note: Option<String>,
        category_id: Option<&str>,
    ) -> Option<(TransactionItem, Option<(String, f64)>)> {
        if amount <= 0.0 {
            return None;
        }
        let idx = self.get_bank_index_with_fallback(bank_id)?;
        let bank_name = self.bank_accounts[idx].name.clone();
        let resolved_id = self.bank_accounts[idx].id.clone();

        let tx = TransactionItem {
            id: format!("tx_bank_wd_{}", now_epoch_millis()),
            title: format!("{} Withdrawal", bank_name),
            amount,
            tx_type: TransactionType::Expense,
            category_id: category_id.unwrap_or("withdrawal").to_string(),
            date: now_local(),
            bank_account_id: resolved_id,
            note: Some(note.unwrap_or_else(|| format!("Withdrawal from {}", bank_name))),
            is_transfer: false,
        };
        let bank_upd = self.add_transaction(tx.clone(), true);
        Some((tx, bank_upd))
    }

    // --- Loans ---

    pub fn add_loan(
        &mut self,
        name: String,
        provider: String,
        total_amount: f64,
        monthly_installment: f64,
        due_day: u32,
        icon: Option<String>,
        color: Option<u32>,
    ) -> LoanItem {
        let loan = LoanItem {
            id: format!("loan_{}", now_epoch_millis()),
            name,
            provider,
            total_loan: total_amount,
            remaining_balance: total_amount,
            monthly_installment,
            due_day_of_month: due_day.clamp(1, 31),
            icon: icon.unwrap_or_else(|| "credit_card".into()),
            color: color.unwrap_or(0xFFFF6584),
        };
        self.loans.push(loan.clone());
        loan
    }

    /// Pays a loan installment from a bank account (single clean bank deduction via add_transaction).
    pub fn pay_loan_installment(
        &mut self,
        loan_id: &str,
        payment_amount: f64,
        from_bank_id: &str,
    ) -> Option<(f64, Option<(String, f64)>, TransactionItem)> {
        if payment_amount <= 0.0 {
            return None;
        }
        let loan_idx = self.loans.iter().position(|l| l.id == loan_id)?;
        let bank_idx = self.get_bank_index_with_fallback(from_bank_id)?;
        if self.bank_accounts[bank_idx].balance < payment_amount {
            return None;
        }

        self.loans[loan_idx].remaining_balance =
            (self.loans[loan_idx].remaining_balance - payment_amount).max(0.0);
        let new_rem = self.loans[loan_idx].remaining_balance;
        let loan_name = self.loans[loan_idx].name.clone();
        let resolved_bank_id = self.bank_accounts[bank_idx].id.clone();

        let tx = TransactionItem {
            id: format!("tx_loan_{}", now_epoch_millis()),
            title: format!("{} Payment", loan_name),
            amount: payment_amount,
            tx_type: TransactionType::Expense,
            category_id: "loan_repay".into(),
            date: now_local(),
            bank_account_id: resolved_bank_id,
            note: Some("Loan installment deducted".into()),
            is_transfer: false,
        };
        let bank_upd = self.add_transaction(tx.clone(), true);
        Some((new_rem, bank_upd, tx))
    }

    pub fn minus_loan_balance(
        &mut self,
        loan_id: &str,
        amount: f64,
        from_bank_id: Option<&str>,
        note: Option<String>,
    ) -> Option<(f64, Option<(String, f64)>, Option<TransactionItem>)> {
        if amount <= 0.0 {
            return None;
        }
        let loan_idx = self.loans.iter().position(|l| l.id == loan_id)?;
        self.loans[loan_idx].remaining_balance =
            (self.loans[loan_idx].remaining_balance - amount).max(0.0);
        let new_rem = self.loans[loan_idx].remaining_balance;
        let loan_name = self.loans[loan_idx].name.clone();

        let mut bank_upd = None;
        let mut logged_tx = None;

        if let Some(src_id) = from_bank_id {
            if !src_id.is_empty() {
                if let Some(b_idx) = self.get_bank_index_with_fallback(src_id) {
                    if self.bank_accounts[b_idx].balance >= amount {
                        let resolved_bank_id = self.bank_accounts[b_idx].id.clone();
                        let tx = TransactionItem {
                            id: format!("tx_loan_deduct_{}", now_epoch_millis()),
                            title: format!("{} Repayment", loan_name),
                            amount,
                            tx_type: TransactionType::Expense,
                            category_id: "loan_repay".into(),
                            date: now_local(),
                            bank_account_id: resolved_bank_id,
                            note: Some(
                                note.unwrap_or_else(|| {
                                    format!("Principal deduction for {}", loan_name)
                                }),
                            ),
                            is_transfer: false,
                        };
                        bank_upd = self.add_transaction(tx.clone(), true);
                        logged_tx = Some(tx);
                    }
                }
            }
        }

        Some((new_rem, bank_upd, logged_tx))
    }

    pub fn delete_loan(&mut self, id: &str) -> bool {
        let before = self.loans.len();
        self.loans.retain(|l| l.id != id);
        self.loans.len() != before
    }

    pub fn set_loan_balance(&mut self, id: &str, new_balance: f64) -> Option<f64> {
        let loan = self.loans.iter_mut().find(|l| l.id == id)?;
        loan.remaining_balance = new_balance.max(0.0);
        Some(loan.remaining_balance)
    }

    // --- Investments & Savings ---

    pub fn add_investment(
        &mut self,
        item: InvestmentItem,
        from_bank_id: Option<&str>,
        note: Option<String>,
        date: Option<NaiveDateTime>,
    ) -> (Option<(String, f64)>, Option<TransactionItem>) {
        let inv_name = item.name.clone();
        let inv_balance = item.balance;
        self.investments.push(item);

        let mut bank_upd = None;
        let mut logged_tx = None;

        if let Some(src_id) = from_bank_id {
            if !src_id.is_empty() && inv_balance > 0.0 {
                if let Some(b_idx) = self.get_bank_index_with_fallback(src_id) {
                    let bank_id = self.bank_accounts[b_idx].id.clone();
                    let bank_name = self.bank_accounts[b_idx].name.clone();
                    let tx = TransactionItem {
                        id: format!("tx_inv_init_{}", now_epoch_millis()),
                        title: format!("{} Initial Deposit", inv_name),
                        amount: inv_balance,
                        tx_type: TransactionType::Expense,
                        category_id: "investment_deposit".into(),
                        date: date.unwrap_or_else(now_local),
                        bank_account_id: bank_id,
                        note: Some(note.unwrap_or_else(|| {
                            format!("Initial funding for {} from {}", inv_name, bank_name)
                        })),
                        is_transfer: true,
                    };
                    bank_upd = self.add_transaction(tx.clone(), true);
                    logged_tx = Some(tx);
                }
            }
        }

        (bank_upd, logged_tx)
    }

    pub fn delete_investment(&mut self, id: &str) -> bool {
        let before = self.investments.len();
        self.investments.retain(|i| i.id != id);
        self.investments.len() != before
    }

    pub fn minus_investment_balance(
        &mut self,
        id: &str,
        amount: f64,
        to_bank_id: Option<&str>,
        note: Option<String>,
        date: Option<NaiveDateTime>,
    ) -> Option<(f64, Option<(String, f64)>, Option<TransactionItem>)> {
        if amount <= 0.0 {
            return None;
        }
        let inv_idx = self.investments.iter().position(|i| i.id == id)?;
        self.investments[inv_idx].balance = (self.investments[inv_idx].balance - amount).max(0.0);
        let new_bal = self.investments[inv_idx].balance;
        let inv_name = self.investments[inv_idx].name.clone();

        let mut bank_upd = None;
        let mut logged_tx = None;
        if let Some(dst_id) = to_bank_id {
            if !dst_id.is_empty() {
                if let Some(b_idx) = self.get_bank_index_with_fallback(dst_id) {
                    let bank_id = self.bank_accounts[b_idx].id.clone();
                    let bank_name = self.bank_accounts[b_idx].name.clone();
                    let tx = TransactionItem {
                        id: format!("tx_inv_wd_{}", now_epoch_millis()),
                        title: format!("{} Withdrawal", inv_name),
                        amount,
                        tx_type: TransactionType::Income,
                        category_id: "income_general".into(),
                        date: date.unwrap_or_else(now_local),
                        bank_account_id: bank_id,
                        note: Some(note.unwrap_or_else(|| {
                            format!("Withdrawn from {} into {}", inv_name, bank_name)
                        })),
                        is_transfer: true,
                    };
                    bank_upd = self.add_transaction(tx.clone(), true);
                    logged_tx = Some(tx);
                }
            }
        }
        Some((new_bal, bank_upd, logged_tx))
    }

    pub fn add_money_to_investment(
        &mut self,
        id: &str,
        amount: f64,
        from_bank_id: Option<&str>,
        note: Option<String>,
        date: Option<NaiveDateTime>,
    ) -> Option<(f64, Option<(String, f64)>, Option<TransactionItem>)> {
        if amount <= 0.0 {
            return None;
        }
        let inv_idx = self.investments.iter().position(|i| i.id == id)?;
        self.investments[inv_idx].balance += amount;
        let new_bal = self.investments[inv_idx].balance;
        let inv_name = self.investments[inv_idx].name.clone();

        let mut bank_upd = None;
        let mut logged_tx = None;
        if let Some(src_id) = from_bank_id {
            if !src_id.is_empty() {
                if let Some(b_idx) = self.get_bank_index_with_fallback(src_id) {
                    let bank_id = self.bank_accounts[b_idx].id.clone();
                    let bank_name = self.bank_accounts[b_idx].name.clone();
                    let tx = TransactionItem {
                        id: format!("tx_inv_dp_{}", now_epoch_millis()),
                        title: format!("{} Deposit", inv_name),
                        amount,
                        tx_type: TransactionType::Expense,
                        category_id: "investment_deposit".into(),
                        date: date.unwrap_or_else(now_local),
                        bank_account_id: bank_id,
                        note: Some(note.unwrap_or_else(|| {
                            format!("Deposited into {} from {}", inv_name, bank_name)
                        })),
                        is_transfer: true,
                    };
                    bank_upd = self.add_transaction(tx.clone(), true);
                    logged_tx = Some(tx);
                }
            }
        }
        Some((new_bal, bank_upd, logged_tx))
    }

    pub fn set_investment_balance(&mut self, id: &str, new_balance: f64) -> Option<f64> {
        let inv = self.investments.iter_mut().find(|i| i.id == id)?;
        inv.balance = new_balance.max(0.0);
        Some(inv.balance)
    }

    // --- Planned Expenses ---

    pub fn add_planned_expense(&mut self, plan: PlannedExpense) {
        self.planned_expenses.push(plan);
        self.planned_expenses.sort_by(|a, b| a.date.cmp(&b.date));
    }

    pub fn convert_planned_to_actual(
        &mut self,
        plan_id: &str,
        bank_id: &str,
    ) -> Option<(PlannedExpense, TransactionItem, Option<(String, f64)>)> {
        let idx = self.planned_expenses.iter().position(|p| p.id == plan_id)?;
        self.planned_expenses[idx].is_paid = true;
        let plan = self.planned_expenses[idx].clone();

        let tx = TransactionItem {
            id: format!("tx_from_plan_{}", now_epoch_millis()),
            title: plan.title.clone(),
            amount: plan.amount,
            tx_type: TransactionType::Expense,
            category_id: plan.category_id.clone(),
            date: now_local(),
            bank_account_id: bank_id.to_string(),
            note: Some("Scheduled expense executed from Calendar Planner".into()),
            is_transfer: false,
        };
        let bank_upd = self.add_transaction(tx.clone(), true);
        Some((plan, tx, bank_upd))
    }

    pub fn delete_planned_expense(&mut self, id: &str) -> bool {
        let before = self.planned_expenses.len();
        self.planned_expenses.retain(|p| p.id != id);
        self.planned_expenses.len() != before
    }

    // --- Monthly Subscriptions / Recurring Expenses ---

    pub fn add_recurring_expense(&mut self, bill: RecurringExpense) {
        self.recurring_expenses.push(bill);
        self.recurring_expenses
            .sort_by_key(|r| r.day_of_month);
    }

    pub fn update_recurring_expense(&mut self, bill: RecurringExpense) -> bool {
        let Some(idx) = self.recurring_expenses.iter().position(|r| r.id == bill.id) else {
            return false;
        };
        self.recurring_expenses[idx] = bill;
        self.recurring_expenses
            .sort_by_key(|r| r.day_of_month);
        true
    }

    pub fn delete_recurring_expense(&mut self, id: &str) -> bool {
        let before = self.recurring_expenses.len();
        self.recurring_expenses.retain(|r| r.id != id);
        self.recurring_expenses.len() != before
    }

    pub fn set_recurring_expense_active(&mut self, id: &str, is_active: bool) -> Option<RecurringExpense> {
        let idx = self.recurring_expenses.iter().position(|r| r.id == id)?;
        self.recurring_expenses[idx].is_active = is_active;
        Some(self.recurring_expenses[idx].clone())
    }

    pub fn mark_recurring_paid(
        &mut self,
        id: &str,
        paid_on: Option<NaiveDateTime>,
    ) -> Option<(RecurringExpense, TransactionItem, Option<(String, f64)>)> {
        let idx = self.recurring_expenses.iter().position(|r| r.id == id)?;
        let when = paid_on.unwrap_or_else(now_local);
        if self.recurring_expenses[idx].is_paid_for(when.date()) {
            return None;
        }
        let bill = self.recurring_expenses[idx].clone();
        let resolved_bank_id = self
            .get_bank_by_id(&bill.bank_account_id)
            .map(|b| b.id.clone())
            .unwrap_or_default();
        let month_key = subscription_month_key(when.date());
        let tx_id = format!(
            "tx_sub_{}_{}_{}",
            bill.id,
            month_key,
            now_epoch_millis()
        );
        let note = match bill.note.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            Some(extra) => format!("Monthly subscription · {}", extra),
            None => "Monthly subscription".to_string(),
        };

        let tx = TransactionItem {
            id: tx_id.clone(),
            title: bill.title.clone(),
            amount: bill.amount,
            tx_type: TransactionType::Expense,
            category_id: bill.category_id.clone(),
            date: when,
            bank_account_id: resolved_bank_id,
            note: Some(note),
            is_transfer: false,
        };
        let bank_upd = self.add_transaction(tx.clone(), true);

        let updated_idx = self.recurring_expenses.iter().position(|r| r.id == id)?;
        self.recurring_expenses[updated_idx].last_paid_month = Some(month_key);
        self.recurring_expenses[updated_idx].last_transaction_id = Some(tx_id);
        let updated_bill = self.recurring_expenses[updated_idx].clone();

        Some((updated_bill, tx, bank_upd))
    }

    pub fn mark_recurring_unpaid(
        &mut self,
        id: &str,
    ) -> Option<(RecurringExpense, String, Option<(String, f64)>)> {
        let idx = self.recurring_expenses.iter().position(|r| r.id == id)?;
        let tx_id = self.recurring_expenses[idx].last_transaction_id.clone()?;
        let deleted = self.delete_transaction(&tx_id);
        let bank_upd = deleted.and_then(|(_, b)| b);

        let updated_idx = self.recurring_expenses.iter().position(|r| r.id == id)?;
        self.recurring_expenses[updated_idx].last_paid_month = None;
        self.recurring_expenses[updated_idx].last_transaction_id = None;
        Some((self.recurring_expenses[updated_idx].clone(), tx_id, bank_upd))
    }

    /// Auto-posts any due, active, auto-post bills for the current month (skipped in demo mode).
    pub fn run_subscription_automation(
        &mut self,
    ) -> Vec<(RecurringExpense, TransactionItem, Option<(String, f64)>)> {
        if self.is_demo_account || self.recurring_expenses.is_empty() {
            return Vec::new();
        }
        let today = now_local().date();
        let due_ids: Vec<(String, NaiveDate)> = self
            .recurring_expenses
            .iter()
            .filter(|r| {
                r.is_active
                    && r.auto_post
                    && !r.is_paid_for(today)
                    && r.started_by_date(today)
                    && r.due_date_for(today) <= today
            })
            .map(|r| (r.id.clone(), r.due_date_for(today)))
            .collect();

        let mut results = Vec::new();
        for (id, due_date) in due_ids {
            let paid_dt = due_date.and_hms_opt(9, 0, 0).unwrap();
            if let Some(res) = self.mark_recurring_paid(&id, Some(paid_dt)) {
                results.push(res);
            }
        }
        results
    }

    // --- FOMO Wishlist ---

    pub fn record_fomo_avoidance(
        &mut self,
        title: String,
        cost: f64,
        category_id: String,
        advice: String,
        reason: String,
    ) -> WishlistItem {
        self.total_fomo_saved += cost;
        let item = WishlistItem {
            id: format!("wish_{}", now_epoch_millis()),
            title,
            cost,
            category_id,
            added_date: now_local(),
            ai_verdict: advice,
            ai_reason: reason,
            avoided: true,
        };
        self.fomo_wishlist.insert(0, item.clone());
        item
    }

    pub fn add_to_wishlist(
        &mut self,
        title: String,
        cost: f64,
        category_id: String,
        advice: String,
        reason: String,
    ) -> WishlistItem {
        let item = WishlistItem {
            id: format!("wish_{}", now_epoch_millis()),
            title,
            cost,
            category_id,
            added_date: now_local(),
            ai_verdict: advice,
            ai_reason: reason,
            avoided: false,
        };
        self.fomo_wishlist.insert(0, item.clone());
        item
    }

    pub fn delete_wishlist_item(&mut self, id: &str) -> bool {
        let Some(idx) = self.fomo_wishlist.iter().position(|w| w.id == id) else {
            return false;
        };
        let item = self.fomo_wishlist.remove(idx);
        if item.avoided {
            self.total_fomo_saved = (self.total_fomo_saved - item.cost).max(0.0);
        }
        true
    }
}
