use blupp_core::*;
use blupp_services::*;
use serde_json::json;

#[test]
fn local_store_persists_profile_image_and_preferences() {
    let b64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    LocalStore::save_profile_image("airiel@blupp.ai", b64);
    assert_eq!(
        LocalStore::load_profile_image("airiel@blupp.ai").as_deref(),
        Some(b64)
    );
    assert_eq!(
        LocalStore::get("blupp_active_profile_image").as_deref(),
        Some(b64)
    );
    assert_eq!(
        LocalStore::get("blupp_last_profile_image").as_deref(),
        Some(b64)
    );

    LocalStore::save_theme_mode(ThemeMode::Light);
    assert_eq!(LocalStore::load_theme_mode(), ThemeMode::Light);
    LocalStore::save_theme_mode(ThemeMode::Dark);
    assert_eq!(LocalStore::load_theme_mode(), ThemeMode::Dark);

    LocalStore::save_bank_color("mb_1", 0xFFFFC000);
    assert_eq!(LocalStore::load_bank_color("mb_1"), Some(0xFFFFC000));
}

#[test]
fn supabase_wire_roundtrips_all_tables() {
    let bank = BankAccount {
        id: "mb_1".into(),
        name: "Maybank".into(),
        account_number: "•••• 8921".into(),
        balance: 4250.5,
        color: 0xFFFFB800,
        icon: "account_balance".into(),
    };
    let encoded = SupabaseClient::encode_bank(&bank, "uid-1");
    assert_eq!(encoded["color_hex"], "0xFFFFB800");
    let decoded = SupabaseClient::decode_bank(&encoded);
    assert_eq!(decoded.id, "mb_1");
    assert_eq!(decoded.color, 0xFFFFB800);
    assert!((decoded.balance - 4250.5).abs() < 0.001);

    // Transaction with transfer inference
    let tx_json = json!({
        "id": "tx_99",
        "title": "ASNB Initial Deposit",
        "amount": 500.0,
        "type": "expense",
        "category_id": "other_exp",
        "date": "2026-10-19T14:30:00.000",
        "bank_account_id": "mb_1",
        "note": "Initial funding"
    });
    let tx = SupabaseClient::decode_transaction(&tx_json);
    assert!(tx.is_transfer);
    assert_eq!(tx.tx_type, TransactionType::Expense);

    // Recurring expense roundtrip
    let sub_json = json!({
        "id": "sub_1",
        "title": "Netflix Premium",
        "amount": 45.9,
        "category_id": "entertainment",
        "bank_account_id": "mb_1",
        "day_of_month": 5,
        "start_date": "2025-03-01T00:00:00.000",
        "is_active": true,
        "auto_post": true,
        "last_paid_month": "2026-10",
        "last_transaction_id": "tx_sub_1",
        "note": "4K family",
        "created_at": "2025-03-01T00:00:00.000"
    });
    let sub = SupabaseClient::decode_recurring_expense(&sub_json);
    assert_eq!(sub.day_of_month, 5);
    assert_eq!(sub.last_paid_month.as_deref(), Some("2026-10"));
    let re_encoded = SupabaseClient::encode_recurring_expense(&sub, "uid-1");
    assert_eq!(re_encoded["user_id"], "uid-1");
}

#[test]
fn gemini_client_defaults_and_candidate_extraction() {
    assert!(GeminiClient::has_api_key());
    assert_eq!(GeminiClient::selected_model(), "gemini-2.5-flash");

    let sample = json!({
        "candidates": [{
            "content": {
                "parts": [{ "text": "  Hello from Gemini  " }]
            }
        }]
    });
    assert_eq!(
        GeminiClient::extract_candidate_text(&sample).as_deref(),
        Some("Hello from Gemini")
    );
}
