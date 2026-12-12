use crate::now_local;
use crate::state::FinanceState;
use chrono::NaiveDateTime;

#[derive(Debug, Clone, PartialEq)]
pub struct ScannedReceiptResult {
    pub merchant_name: String,
    pub total_amount: f64,
    pub line_items: Vec<String>,
    pub suggested_category_id: String,
    pub suggested_bank_id: String,
    pub date: NaiveDateTime,
    pub confidence: f64,
    pub receipt_type: String,
    pub image_path: Option<String>,
}

pub struct AiReceiptScannerService;

impl AiReceiptScannerService {
    /// Deterministic Malaysian receipt filename heuristic matching `ai_receipt_scanner_service.dart`.
    pub fn analyze_filename(
        file_name: &str,
        is_camera: bool,
        image_path: Option<String>,
        state: &FinanceState,
    ) -> ScannedReceiptResult {
        let lower = file_name.to_lowercase();
        let default_bank = state
            .bank_accounts
            .first()
            .map(|b| b.id.clone())
            .unwrap_or_else(|| "mb_1".to_string());
        let now = now_local();

        if lower.contains("duitnow") || lower.contains("qr") || lower.contains("tng") {
            ScannedReceiptResult {
                merchant_name: "DuitNow QR — Village Park Nasi Lemak".into(),
                total_amount: 18.50,
                line_items: vec![
                    "DuitNow Ref: DNT782910482".into(),
                    "Recipient: Village Park Restaurant Sdn Bhd".into(),
                    "1x Nasi Lemak Ayam Goreng + Sambal Extra".into(),
                    "1x Teh Tarik Kurang Manis (Ais)".into(),
                ],
                suggested_category_id: "food".into(),
                suggested_bank_id: default_bank,
                date: now,
                confidence: 0.985,
                receipt_type: "DuitNow QR Instant Pay".into(),
                image_path,
            }
        } else if lower.contains("grocer")
            || lower.contains("jaya")
            || lower.contains("lotus")
            || lower.contains("market")
        {
            ScannedReceiptResult {
                merchant_name: "Village Grocer — Mont Kiara".into(),
                total_amount: 68.40,
                line_items: vec![
                    "Fresh Full Cream Milk 2L — RM 14.20".into(),
                    "Kampung Omega Eggs (10s) — RM 11.50".into(),
                    "Artisan Sourdough Loaf — RM 12.90".into(),
                    "Hass Avocados (3 pcs) — RM 16.80".into(),
                    "Organic Cavendish Bananas — RM 13.00".into(),
                ],
                suggested_category_id: "groceries".into(),
                suggested_bank_id: default_bank,
                date: now,
                confidence: 0.985,
                receipt_type: "Supermarket POS".into(),
                image_path,
            }
        } else if lower.contains("shell")
            || lower.contains("petron")
            || lower.contains("fuel")
            || lower.contains("petrol")
        {
            ScannedReceiptResult {
                merchant_name: "Shell Petrol Station — Federal Highway".into(),
                total_amount: 50.00,
                line_items: vec![
                    "Pump #04 — FuelSave 95".into(),
                    "Volume: 24.39 Litres @ RM 2.05/L".into(),
                    "Pre-Auth Card Auth Approved".into(),
                ],
                suggested_category_id: "transport".into(),
                suggested_bank_id: default_bank,
                date: now,
                confidence: 0.985,
                receipt_type: "Pump Terminal Receipt".into(),
                image_path,
            }
        } else {
            ScannedReceiptResult {
                merchant_name: "ZUS Coffee — Bangsar South".into(),
                total_amount: 23.80,
                line_items: vec![
                    "1x Iced Spanish Latté (Gula Melaka) — RM 13.90".into(),
                    "1x Belgian Chocolate Glazed Donut — RM 8.50".into(),
                    "SST (6%) — RM 1.40".into(),
                ],
                suggested_category_id: "food".into(),
                suggested_bank_id: default_bank,
                date: now,
                confidence: 0.985,
                receipt_type: if is_camera {
                    "Physical Receipt".into()
                } else {
                    "Gallery Receipt".into()
                },
                image_path,
            }
        }
    }

    /// 4 instant Malaysian demo presets for 1-tap testing.
    pub fn get_demo_presets(state: &FinanceState) -> Vec<ScannedReceiptResult> {
        let now = now_local();
        let find_bank = |needle: &str| -> String {
            state
                .bank_accounts
                .iter()
                .find(|b| b.name.to_lowercase().contains(needle))
                .or_else(|| state.bank_accounts.first())
                .map(|b| b.id.clone())
                .unwrap_or_else(|| "mb_1".to_string())
        };

        vec![
            ScannedReceiptResult {
                merchant_name: "ZUS Coffee — Bangsar South".into(),
                total_amount: 23.80,
                line_items: vec![
                    "1x Iced Spanish Latté — RM 13.90".into(),
                    "1x Chocolate Donut — RM 8.50".into(),
                    "SST (6%) — RM 1.40".into(),
                ],
                suggested_category_id: "food".into(),
                suggested_bank_id: find_bank("maybank"),
                date: now,
                confidence: 0.984,
                receipt_type: "Physical Receipt".into(),
                image_path: None,
            },
            ScannedReceiptResult {
                merchant_name: "DuitNow QR — Village Park Nasi Lemak".into(),
                total_amount: 18.50,
                line_items: vec![
                    "DuitNow Ref: DNT782910482".into(),
                    "Recipient: Village Park Restaurant Sdn Bhd".into(),
                    "1x Nasi Lemak Ayam Goreng + Sambal Extra".into(),
                    "1x Teh Tarik Kurang Manis (Ais)".into(),
                ],
                suggested_category_id: "food".into(),
                suggested_bank_id: find_bank("cimb"),
                date: now,
                confidence: 0.976,
                receipt_type: "DuitNow QR Instant Pay".into(),
                image_path: None,
            },
            ScannedReceiptResult {
                merchant_name: "Village Grocer — Mont Kiara".into(),
                total_amount: 68.40,
                line_items: vec![
                    "Fresh Full Cream Milk 2L — RM 14.20".into(),
                    "Kampung Omega Eggs (10s) — RM 11.50".into(),
                    "Artisan Sourdough Loaf — RM 12.90".into(),
                    "Hass Avocados (3 pcs) — RM 16.80".into(),
                    "Organic Cavendish Bananas — RM 13.00".into(),
                ],
                suggested_category_id: "groceries".into(),
                suggested_bank_id: find_bank("islam"),
                date: now,
                confidence: 0.992,
                receipt_type: "Supermarket POS".into(),
                image_path: None,
            },
            ScannedReceiptResult {
                merchant_name: "Shell Petrol Station — Federal Highway".into(),
                total_amount: 50.00,
                line_items: vec![
                    "Pump #04 — FuelSave 95".into(),
                    "Volume: 24.39 Litres @ RM 2.05/L".into(),
                    "Pre-Auth Card Auth Approved".into(),
                ],
                suggested_category_id: "transport".into(),
                suggested_bank_id: find_bank("maybank"),
                date: now,
                confidence: 0.989,
                receipt_type: "Pump Terminal Receipt".into(),
                image_path: None,
            },
        ]
    }
}
