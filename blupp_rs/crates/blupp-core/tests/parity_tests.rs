use blupp_core::*;
use chrono::{Duration, NaiveDate};

fn assert_close(actual: f64, expected: f64, eps: f64) {
    assert!(
        (actual - expected).abs() <= eps,
        "expected {expected} ± {eps}, got {actual}"
    );
}

#[test]
fn net_worth_spending_balance_banks_and_planned_expenses() {
    let mut state = FinanceState::new_demo();

    let initial_banks = state.total_bank_balance();
    let initial_investments = state.total_investments_and_savings();
    let initial_spending_left = state.spending_balance_left();
    let initial_loans = state.total_loans();

    let expected_nw = (initial_banks + initial_investments) - initial_loans;
    assert_close(state.total_net_worth(), expected_nw, 0.01);
    assert!(initial_spending_left > 0.0);

    let old_nw = state.total_net_worth();
    let old_spending = state.spending_balance_left();
    let bank_id = state.bank_accounts[0].id.clone();

    state.add_transaction(
        TransactionItem {
            id: "test_exp_1".into(),
            title: "Test Grocery".into(),
            amount: 200.0,
            tx_type: TransactionType::Expense,
            category_id: "groceries".into(),
            date: now_local(),
            bank_account_id: bank_id.clone(),
            note: None,
            is_transfer: false,
        },
        true,
    );

    assert_close(state.spending_balance_left(), old_spending - 200.0, 0.01);
    assert!(state.total_net_worth() < old_nw);

    let pre_income_nw = state.total_net_worth();
    state.add_transaction(
        TransactionItem {
            id: "test_inc_1".into(),
            title: "Bonus Pay".into(),
            amount: 1000.0,
            tx_type: TransactionType::Income,
            category_id: "bonus".into(),
            date: now_local(),
            bank_account_id: bank_id.clone(),
            note: None,
            is_transfer: false,
        },
        true,
    );
    assert!(state.total_net_worth() > pre_income_nw);

    let today = now_local();
    state.add_planned_expense(PlannedExpense {
        id: "plan_test_1".into(),
        title: "Dinner tonight".into(),
        amount: 60.0,
        category_id: "food".into(),
        date: today,
        is_recurring: false,
        is_paid: false,
        note: None,
    });
    assert!(state.get_planned_total_for_date(today.date()) >= 60.0);

    // Bank top-up, withdraw, delete
    let init_bank_bal = state.bank_accounts[0].balance;
    state.add_money_to_bank(&bank_id, 500.0, None, None);
    assert_close(state.bank_accounts[0].balance, init_bank_bal + 500.0, 0.01);

    let pre_wd_nw = state.total_net_worth();
    state.minus_money_from_bank(&bank_id, 200.0, Some("ATM cash out".into()), None);
    assert_close(
        state.bank_accounts[0].balance,
        init_bank_bal + 500.0 - 200.0,
        0.01,
    );
    assert_close(state.total_net_worth(), pre_wd_nw - 200.0, 0.01);

    let bank_count = state.bank_accounts.len();
    state.delete_bank_account(&bank_id);
    assert_eq!(state.bank_accounts.len(), bank_count - 1);
    assert!(state.get_bank_by_id_exact(&bank_id).is_none());
}

#[test]
fn investment_funding_and_transfer_exclusion_parity() {
    let mut state = FinanceState::new_demo();
    let bank_id = state.bank_accounts[0].id.clone();
    let init_bank_bal = state.bank_accounts[0].balance;
    let init_inv_count = state.investments.len();
    let init_tx_count = state.transactions.len();
    let init_expenses = state.total_expenses_this_month();
    let init_spending = state.spending_balance_left();

    let inv_item = InvestmentItem {
        id: "test_inv_funded".into(),
        name: "ASNB Amanah Saham".into(),
        institution: "Permodalan Nasional Berhad".into(),
        balance: 500.0,
        return_rate_annual: 5.25,
        notes: "Funded from account".into(),
        icon: "savings".into(),
        color: 0xFF00E5FF,
    };
    state.add_investment(inv_item, Some(&bank_id), None, None);

    assert_eq!(state.investments.len(), init_inv_count + 1);
    assert_close(
        state.get_investment_by_id("test_inv_funded").unwrap().balance,
        500.0,
        0.01,
    );
    assert_close(state.bank_accounts[0].balance, init_bank_bal - 500.0, 0.01);
    assert_eq!(state.transactions.len(), init_tx_count + 1);
    let tx = &state.transactions[0];
    assert_eq!(tx.title, "ASNB Amanah Saham Initial Deposit");
    assert_eq!(tx.category_id, "investment_deposit");
    assert!(tx.is_transfer);
    assert!(state.is_transfer_or_top_up(tx));
    assert_close(state.total_expenses_this_month(), init_expenses, 0.01);
    assert_close(state.spending_balance_left(), init_spending, 0.01);

    // Add money to existing investment
    let inv_id = state.investments[0].id.clone();
    let inv_bal = state.investments[0].balance;
    let bank_bal2 = state.bank_accounts[0].balance;
    state.add_money_to_investment(&inv_id, 250.0, Some(&bank_id), None, None);
    assert_close(state.investments[0].balance, inv_bal + 250.0, 0.01);
    assert_close(state.bank_accounts[0].balance, bank_bal2 - 250.0, 0.01);
    assert_close(state.total_expenses_this_month(), init_expenses, 0.01);

    // Withdraw from investment into bank does not inflate salary income
    let init_income = state.total_income_this_month();
    let inv_bal3 = state.investments[0].balance;
    let bank_bal3 = state.bank_accounts[0].balance;
    state.minus_investment_balance(&inv_id, 100.0, Some(&bank_id), None, None);
    assert_close(state.investments[0].balance, inv_bal3 - 100.0, 0.01);
    assert_close(state.bank_accounts[0].balance, bank_bal3 + 100.0, 0.01);
    assert_close(state.total_income_this_month(), init_income, 0.01);

    // Adding external investment does not touch bank
    let bank_bal4 = state.bank_accounts[0].balance;
    let tx_count4 = state.transactions.len();
    state.add_investment(
        InvestmentItem {
            id: "test_inv_ext".into(),
            name: "Versa Cash".into(),
            institution: "Versa Asia".into(),
            balance: 1000.0,
            return_rate_annual: 4.0,
            notes: "External funds".into(),
            icon: "savings".into(),
            color: 0xFF00E5FF,
        },
        None,
        None,
        None,
    );
    assert_close(state.bank_accounts[0].balance, bank_bal4, 0.01);
    assert_eq!(state.transactions.len(), tx_count4);
}

#[test]
fn backdated_transactions_reconciliation_and_editing() {
    let mut state = FinanceState::new_demo();
    let bank_id = state.bank_accounts[0].id.clone();
    let now = now_local();
    let yesterday = now - Duration::days(1);
    let last_week = now - Duration::days(7);

    let init_yest = state.get_transactions_total_for_date(yesterday.date(), TransactionType::Expense);

    state.add_transaction(
        TransactionItem {
            id: "tx_last_week".into(),
            title: "Forgotten Dinner".into(),
            amount: 80.0,
            tx_type: TransactionType::Expense,
            category_id: "food".into(),
            date: last_week,
            bank_account_id: bank_id.clone(),
            note: None,
            is_transfer: false,
        },
        true,
    );
    state.add_transaction(
        TransactionItem {
            id: "tx_yest".into(),
            title: "Forgotten Fuel".into(),
            amount: 50.0,
            tx_type: TransactionType::Expense,
            category_id: "transport".into(),
            date: yesterday,
            bank_account_id: bank_id.clone(),
            note: None,
            is_transfer: false,
        },
        true,
    );

    assert_close(
        state.get_transactions_total_for_date(yesterday.date(), TransactionType::Expense),
        init_yest + 50.0,
        0.01,
    );
    for w in state.transactions.windows(2) {
        assert!(w[0].date >= w[1].date);
    }

    // Record-only toggle (update_bank_balance = false)
    let bal_before = state.bank_accounts[0].balance;
    state.add_transaction(
        TransactionItem {
            id: "tx_reconciled".into(),
            title: "Already Reconciled Coffee".into(),
            amount: 15.0,
            tx_type: TransactionType::Expense,
            category_id: "food".into(),
            date: now - Duration::days(5),
            bank_account_id: bank_id.clone(),
            note: None,
            is_transfer: false,
        },
        false,
    );
    assert_close(state.bank_accounts[0].balance, bal_before, 0.01);

    // Edit transaction & reconcile balance
    let orig = TransactionItem {
        id: "tx_edit_me".into(),
        title: "Lunch".into(),
        amount: 30.0,
        tx_type: TransactionType::Expense,
        category_id: "food".into(),
        date: now,
        bank_account_id: bank_id.clone(),
        note: None,
        is_transfer: false,
    };
    state.add_transaction(orig.clone(), true);
    assert_close(state.bank_accounts[0].balance, bal_before - 30.0, 0.01);

    let updated = TransactionItem {
        id: "tx_edit_me".into(),
        title: "Team Dinner".into(),
        amount: 50.0,
        tx_type: TransactionType::Expense,
        category_id: "food".into(),
        date: now - Duration::days(4),
        bank_account_id: bank_id.clone(),
        note: Some("Backdated entry".into()),
        is_transfer: false,
    };
    state.update_transaction(&orig, updated, true);
    assert_close(state.bank_accounts[0].balance, bal_before - 50.0, 0.01);
}

#[test]
fn recurring_subscriptions_clamp_due_day_and_pay_unpay_cycle() {
    let mut state = FinanceState::new_demo();
    let bank_id = state.bank_accounts[0].id.clone();
    let init_bank = state.bank_accounts[0].balance;
    let init_exp = state.total_expenses_this_month();

    let bill = RecurringExpense {
        id: "sub_test_1".into(),
        title: "Gym Membership".into(),
        amount: 120.0,
        category_id: "health".into(),
        bank_account_id: bank_id,
        day_of_month: 31,
        start_date: NaiveDate::from_ymd_opt(2026, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap(),
        is_active: true,
        auto_post: false,
        last_paid_month: None,
        last_transaction_id: None,
        note: None,
        created_at: now_local(),
    };

    // Day 31 clamps to Feb 28 in non-leap year 2026
    assert_eq!(
        bill.due_date_for(NaiveDate::from_ymd_opt(2026, 2, 1).unwrap()),
        NaiveDate::from_ymd_opt(2026, 2, 28).unwrap()
    );

    state.add_recurring_expense(bill);
    assert!(state.get_recurring_by_id("sub_test_1").is_some());

    state.mark_recurring_paid("sub_test_1", None);
    assert!(state
        .get_recurring_by_id("sub_test_1")
        .unwrap()
        .is_paid_for(now_local().date()));
    assert_close(state.bank_accounts[0].balance, init_bank - 120.0, 0.01);
    assert_close(state.total_expenses_this_month(), init_exp + 120.0, 0.01);

    state.mark_recurring_unpaid("sub_test_1");
    assert!(!state
        .get_recurring_by_id("sub_test_1")
        .unwrap()
        .is_paid_for(now_local().date()));
    assert_close(state.bank_accounts[0].balance, init_bank, 0.01);
    assert_close(state.total_expenses_this_month(), init_exp, 0.01);

    let total_before_pause = state.monthly_recurring_total();
    state.set_recurring_expense_active("sub_test_1", false);
    assert_close(state.monthly_recurring_total(), total_before_pause - 120.0, 0.01);
}

#[test]
fn loans_liabilities_and_net_worth_sync() {
    let mut state = FinanceState::new_demo();
    let init_loans = state.loans.len();

    state.add_loan(
        "Car Loan".into(),
        "Maybank".into(),
        25000.0,
        600.0,
        15,
        Some("directions_car".into()),
        None,
    );
    assert_eq!(state.loans.len(), init_loans + 1);
    assert_eq!(state.loans.last().unwrap().icon, "directions_car");

    // Direct loan paydown increases net worth
    let loan_id = state.loans[0].id.clone();
    let init_rem = state.loans[0].remaining_balance;
    let init_nw = state.total_net_worth();
    state.minus_loan_balance(&loan_id, 200.0, None, None);
    assert_close(state.loans[0].remaining_balance, init_rem - 200.0, 0.01);
    assert_close(state.total_net_worth(), init_nw + 200.0, 0.01);

    // Paydown from bank keeps net worth unchanged (asset and liability both shrink)
    let bank_id = state.bank_accounts[0].id.clone();
    let pre_bank = state.bank_accounts[0].balance;
    let pre_nw = state.total_net_worth();
    state.minus_loan_balance(&loan_id, 150.0, Some(&bank_id), None);
    assert_close(state.bank_accounts[0].balance, pre_bank - 150.0, 0.01);
    assert_close(state.total_net_worth(), pre_nw, 0.01);

    // Delete loan increases net worth by remaining balance
    let rem_before_del = state.loans[0].remaining_balance;
    let nw_before_del = state.total_net_worth();
    state.delete_loan(&loan_id);
    assert_close(state.total_net_worth(), nw_before_del + rem_before_del, 0.01);
}

#[test]
fn currency_conversion_and_formatting_parity() {
    let converted = CurrencyManager::convert(355_000.0, "IDR", "MYR");
    assert_close(converted, 100.0, 0.05);
    assert_eq!(CurrencyManager::format(100.0, "MYR"), "RM 100.00");
    assert_eq!(CurrencyManager::format(355_000.0, "IDR"), "Rp 355,000");
    assert_eq!(CurrencyManager::format(50.0, "USD"), "$ 50.00");
    assert_eq!(CurrencyManager::format(-42.5, "MYR"), "-RM 42.50");
}

#[test]
fn formatted_text_strips_raw_markdown_and_parses_bold() {
    let raw = "### 🚨 The Cold, Hard Crime Scene\n\n* **Your Discretionary Balance:** **RM 0.00**. *Kosong.* Zero.";
    let stripped = strip_markdown(raw);
    assert!(!stripped.contains("###"));
    assert!(!stripped.contains("**"));
    assert!(stripped.contains("The Cold, Hard Crime Scene"));
    assert!(stripped.contains("RM 0.00"));

    let blocks = parse_formatted_blocks(raw);
    assert!(matches!(blocks[0], FormattedBlock::Heading(_)));
    assert!(matches!(blocks[2], FormattedBlock::Bullet(_)));
}

#[test]
fn analytics_insights_demo_and_empty_states() {
    let demo = FinanceState::new_demo();
    let snap = build_insights_snapshot(&demo);
    assert!(!snap.insights.is_empty());
    assert_eq!(snap.general_notes.len(), 3);
    assert_eq!(
        snap.general_notes[0].title,
        "Try the 24-hour pause on non-essentials"
    );

    let empty = FinanceState::new();
    let empty_snap = build_insights_snapshot(&empty);
    assert_eq!(empty_snap.headline, "A clean slate for the month");
    assert!(empty_snap.insights.is_empty());
    assert_eq!(empty_snap.general_notes.len(), 3);
}

#[test]
fn ai_nlp_devils_advocate_shortcuts_and_scriptable_parity() {
    let state = FinanceState::new_demo();

    // NLP
    let parsed = AiNlpService::parse("Spent RM 24.50 on Starbucks coffee using CIMB yesterday", &state).unwrap();
    assert_close(parsed.amount, 24.50, 0.01);
    assert_eq!(parsed.tx_type, TransactionType::Expense);
    assert_eq!(parsed.category_id, "food");
    assert_eq!(parsed.bank_account_id.as_deref(), Some("cimb_1"));

    // Devil's Advocate
    let resp = AiDevilsAdvocateEngine::generate_response(
        "Can I buy AirPods for RM 799 using SPayLater?",
        &state,
        None,
        None,
    );
    assert_close(resp.current_price, 799.0, 0.01);
    assert!(resp.text.contains("BNPL"));
    assert!(!resp.suggested_chips.is_empty());

    // Shortcuts
    assert_eq!(
        IosShortcutParser::parse_url("https://bluppblupp.vercel.app/?action=add", &state),
        ShortcutParseOutcome::OpenQuickLog
    );
    match IosShortcutParser::parse_url(
        "https://bluppblupp.vercel.app/?log=DuitNow+Transfer+to+STARBUCKS+RM+21.50",
        &state,
    ) {
        ShortcutParseOutcome::TransactionDetected { parsed, .. } => {
            assert_close(parsed.amount, 21.50, 0.01);
            assert_eq!(parsed.category_id, "food");
        }
        other => panic!("unexpected outcome: {other:?}"),
    }

    // Scriptable URL & wall-clock ISO format
    let url = FinanceState::scriptable_widget_url("user-123");
    assert!(url.contains("scriptable/blupp_daily_limit_widget.js?uid=user-123"));
    let dt = NaiveDate::from_ymd_opt(2026, 4, 12)
        .unwrap()
        .and_hms_opt(0, 30, 0)
        .unwrap();
    let iso = format_wall_iso(dt);
    assert_eq!(iso, "2026-04-12T00:30:00.000");
    assert_eq!(parse_wall_iso(&iso), Some(dt));
}

#[test]
fn delete_operations_restore_balances_and_fomo_savings() {
    let mut state = FinanceState::new_demo();
    let bank_id = state.bank_accounts[0].id.clone();
    let init_bal = state.bank_accounts[0].balance;
    let init_spending = state.spending_balance_left();
    let init_nw = state.total_net_worth();

    let tx = TransactionItem {
        id: "tx_del_1".into(),
        title: "Temporary Dinner".into(),
        amount: 120.0,
        tx_type: TransactionType::Expense,
        category_id: "food".into(),
        date: now_local(),
        bank_account_id: bank_id,
        note: None,
        is_transfer: false,
    };
    state.add_transaction(tx, true);
    state.delete_transaction("tx_del_1");
    assert_close(state.bank_accounts[0].balance, init_bal, 0.01);
    assert_close(state.spending_balance_left(), init_spending, 0.01);
    assert_close(state.total_net_worth(), init_nw, 0.01);

    let init_fomo = state.total_fomo_saved;
    let first_wish_id = state.fomo_wishlist[0].id.clone();
    let first_wish_cost = state.fomo_wishlist[0].cost;
    state.delete_wishlist_item(&first_wish_id);
    assert_close(state.total_fomo_saved, init_fomo - first_wish_cost, 0.01);

    let plans_before = state.planned_expenses.len();
    let first_plan_id = state.planned_expenses[0].id.clone();
    state.delete_planned_expense(&first_plan_id);
    assert_eq!(state.planned_expenses.len(), plans_before - 1);
}
