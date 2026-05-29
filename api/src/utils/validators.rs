use once_cell::sync::Lazy;
use regex::Regex;

use crate::errors::app_error::AppError;

// ── Nigerian NUBAN (10-digit account number) ──────────────────────────────
static NUBAN_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d{10}$").unwrap());

pub fn validate_account_number(account_number: &str) -> Result<(), AppError> {
    if !NUBAN_RE.is_match(account_number) {
        return Err(AppError::Validation(
            "Account number must be exactly 10 digits (NUBAN)".into(),
        ));
    }
    Ok(())
}

// ── CBN bank sort code (3-digit) ──────────────────────────────────────────
static BANK_CODE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d{3}$").unwrap());

pub fn validate_bank_code(code: &str) -> Result<(), AppError> {
    if !BANK_CODE_RE.is_match(code) {
        return Err(AppError::Validation(
            "Bank code must be exactly 3 digits (CBN sort code)".into(),
        ));
    }
    Ok(())
}

// ── BVN (Bank Verification Number) ───────────────────────────────────────
static BVN_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d{11}$").unwrap());

pub fn validate_bvn(bvn: &str) -> Result<(), AppError> {
    if !BVN_RE.is_match(bvn) {
        return Err(AppError::Validation(
            "BVN must be exactly 11 digits".into(),
        ));
    }
    Ok(())
}

// ── NIN (National Identity Number) ───────────────────────────────────────
static NIN_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d{11}$").unwrap());

pub fn validate_nin(nin: &str) -> Result<(), AppError> {
    if !NIN_RE.is_match(nin) {
        return Err(AppError::Validation(
            "NIN must be exactly 11 digits".into(),
        ));
    }
    Ok(())
}

// ── Transaction PIN (6-digit) ─────────────────────────────────────────────
static PIN_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d{6}$").unwrap());

pub fn validate_pin(pin: &str) -> Result<(), AppError> {
    if !PIN_RE.is_match(pin) {
        return Err(AppError::Validation(
            "Transaction PIN must be exactly 6 digits".into(),
        ));
    }
    // Reject trivial PINs
    let trivial = ["000000", "111111", "222222", "333333", "444444",
                   "555555", "666666", "777777", "888888", "999999",
                   "123456", "654321"];
    if trivial.contains(&pin) {
        return Err(AppError::Validation(
            "PIN is too weak — choose a non-sequential, non-repeating PIN".into(),
        ));
    }
    Ok(())
}

// ── Nigerian phone number ─────────────────────────────────────────────────
static PHONE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^(\+?234|0)[789]\d{9}$").unwrap());

pub fn validate_phone(phone: &str) -> Result<(), AppError> {
    if !PHONE_RE.is_match(phone) {
        return Err(AppError::Validation(
            "Phone number must be a valid Nigerian number (e.g. 08012345678 or +2348012345678)".into(),
        ));
    }
    Ok(())
}

// ── Amount (in kobo, must be positive) ────────────────────────────────────
pub fn validate_amount_kobo(amount: i64, max_kobo: u64) -> Result<(), AppError> {
    if amount <= 0 {
        return Err(AppError::Validation("Amount must be greater than zero".into()));
    }
    if amount as u64 > max_kobo {
        return Err(AppError::TransactionLimitExceeded);
    }
    Ok(())
}

/// Normalize phone to international format (+234XXXXXXXXXX)
pub fn normalize_phone(phone: &str) -> String {
    if phone.starts_with("+234") {
        phone.to_string()
    } else if phone.starts_with("234") {
        format!("+{}", phone)
    } else if phone.starts_with('0') {
        format!("+234{}", &phone[1..])
    } else {
        phone.to_string()
    }
}
