//! NQR (Nigeria Quick Response) codec — implements the CBN NQR specification
//! which is based on EMVCo Merchant Presented Mode (MPM) QR Code Specification v1.1.
//!
//! ## CBN NQR Tag Map
//! | Tag | Name                             | Value                          |
//! |-----|----------------------------------|--------------------------------|
//! | 00  | Payload Format Indicator         | "01"                           |
//! | 01  | Point of Initiation Method       | "11" static / "12" dynamic     |
//! | 26  | Merchant Account Info (CBN)      | sub-TLV                        |
//! |  └00| GUID                             | "com.example.ng" (assigned)    |
//! |  └01| Merchant ID / Account Number     | 10-digit NUBAN                 |
//! |  └02| Bank Code                        | 3-digit CBN sort code          |
//! | 52  | Merchant Category Code (MCC)     | 4-digit ISO 18245              |
//! | 53  | Transaction Currency             | "566" (NGN ISO 4217 numeric)   |
//! | 54  | Transaction Amount               | decimal string (dynamic only)  |
//! | 58  | Country Code                     | "NG"                           |
//! | 59  | Merchant Name                    | up to 25 chars                 |
//! | 60  | Merchant City                    | up to 15 chars                 |
//! | 62  | Additional Data Field Template   | sub-TLV                        |
//! |  └05| Reference Label                  | unique reference               |
//! | 63  | CRC                              | CRC16/CCITT (polynomial 0x1021)|

use crc::{Crc, CRC_16_IBM_3740};
use serde::{Deserialize, Serialize};

use crate::errors::app_error::AppError;

const CRC_ENGINE: Crc<u16> = Crc::<u16>::new(&CRC_16_IBM_3740);

/// Point of Initiation Method per NQR spec
pub const POI_STATIC: &str = "11";
pub const POI_DYNAMIC: &str = "12";

/// NGN ISO 4217 numeric code
pub const CURRENCY_NGN: &str = "566";

/// CBN country code
pub const COUNTRY_NG: &str = "NG";

/// Merchant Account Information tag (CBN assigned range: 26-51)
pub const TAG_MERCHANT_ACCOUNT: &str = "26";

/// Decoded/validated NQR payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NqrPayload {
    pub payload_format_indicator: String,
    pub point_of_initiation: String,
    pub merchant_guid: String,
    pub account_number: String,
    pub bank_code: String,
    pub merchant_category_code: String,
    pub currency: String,
    /// Amount in naira string (e.g. "5000.00") — None for static QR
    pub amount: Option<String>,
    pub country_code: String,
    pub merchant_name: String,
    pub merchant_city: String,
    pub reference_label: Option<String>,
    pub is_dynamic: bool,
}

/// Parameters to generate a new NQR payload
#[derive(Debug, Clone)]
pub struct NqrGenerateParams<'a> {
    pub merchant_guid: &'a str,
    pub account_number: &'a str,
    pub bank_code: &'a str,
    pub merchant_category_code: &'a str,
    pub merchant_name: &'a str,
    pub merchant_city: &'a str,
    pub reference_label: &'a str,
    /// If Some → dynamic QR, amount in naira (e.g. "5000.00")
    /// If None → static QR
    pub amount: Option<&'a str>,
}

/// Encode a TLV (Tag-Length-Value) field as per EMV spec.
/// Format: `{tag}{length:02}{value}` where length is zero-padded 2 digits.
fn tlv(tag: &str, value: &str) -> String {
    format!("{}{:02}{}", tag, value.len(), value)
}

/// Encode a sub-TLV block (used for tags 26 and 62).
fn sub_tlv(outer_tag: &str, inner_fields: &[(&str, &str)]) -> String {
    let inner: String = inner_fields
        .iter()
        .map(|(t, v)| tlv(t, v))
        .collect();
    tlv(outer_tag, &inner)
}

/// Generate the CRC16/CCITT checksum over the entire payload up to (but not
/// including) the CRC value itself. The string "6304" is appended before
/// computing, as required by the NQR spec.
fn compute_crc(payload_without_crc: &str) -> String {
    let to_check = format!("{}6304", payload_without_crc);
    let crc_val = CRC_ENGINE.checksum(to_check.as_bytes());
    format!("{:04X}", crc_val)
}

/// Build a complete NQR-compliant payload string.
pub fn encode(params: &NqrGenerateParams) -> String {
    let poi = if params.amount.is_some() {
        POI_DYNAMIC
    } else {
        POI_STATIC
    };

    // Tag 00: Payload Format Indicator
    let t00 = tlv("00", "01");

    // Tag 01: Point of Initiation Method
    let t01 = tlv("01", poi);

    // Tag 26: Merchant Account Information (CBN sub-TLV)
    let t26 = sub_tlv(
        TAG_MERCHANT_ACCOUNT,
        &[
            ("00", params.merchant_guid),
            ("01", params.account_number),
            ("02", params.bank_code),
        ],
    );

    // Tag 52: Merchant Category Code
    let t52 = tlv("52", params.merchant_category_code);

    // Tag 53: Transaction Currency (NGN = 566)
    let t53 = tlv("53", CURRENCY_NGN);

    // Tag 54: Transaction Amount (dynamic only)
    let t54 = params
        .amount
        .map(|a| tlv("54", a))
        .unwrap_or_default();

    // Tag 58: Country Code
    let t58 = tlv("58", COUNTRY_NG);

    // Tag 59: Merchant Name (max 25 chars)
    let name = truncate(params.merchant_name, 25);
    let t59 = tlv("59", &name);

    // Tag 60: Merchant City (max 15 chars)
    let city = truncate(params.merchant_city, 15);
    let t60 = tlv("60", &city);

    // Tag 62: Additional Data Field Template
    let t62 = sub_tlv("62", &[("05", params.reference_label)]);

    // Assemble everything except CRC
    let body = format!("{t00}{t01}{t26}{t52}{t53}{t54}{t58}{t59}{t60}{t62}");

    // Tag 63: CRC (always 4 hex chars)
    let crc = compute_crc(&body);
    let t63 = tlv("63", &crc);

    format!("{body}{t63}")
}

/// Decode and validate a raw NQR payload string.
/// Returns `Err(AppError::QrCrcMismatch)` if CRC fails.
/// Returns `Err(AppError::QrPayloadFormat)` if required fields are missing.
pub fn decode(raw: &str) -> Result<NqrPayload, AppError> {
    // 1. Validate minimum length
    if raw.len() < 10 {
        return Err(AppError::QrPayloadFormat("Payload too short".into()));
    }

    // 2. CRC check — last 8 chars are "6304XXXX"
    let (body, crc_tag) = raw.split_at(raw.len() - 8);
    if !crc_tag.starts_with("6304") {
        return Err(AppError::QrCrcMismatch);
    }
    let received_crc = &crc_tag[4..];
    let expected_crc = compute_crc(body);
    if received_crc.to_uppercase() != expected_crc {
        return Err(AppError::QrCrcMismatch);
    }

    // 3. Parse top-level TLV fields
    let fields = parse_tlv(raw)?;

    let pfi = fields.get("00")
        .ok_or_else(|| AppError::QrPayloadFormat("Missing tag 00 (PFI)".into()))?;
    if pfi != "01" {
        return Err(AppError::QrPayloadFormat(format!("Unknown PFI: {}", pfi)));
    }

    let poi = fields.get("01")
        .ok_or_else(|| AppError::QrPayloadFormat("Missing tag 01 (POI)".into()))?;
    let is_dynamic = poi == POI_DYNAMIC;

    // 4. Parse Merchant Account Information (tag 26)
    let merchant_account_raw = fields.get("26")
        .ok_or_else(|| AppError::QrPayloadFormat("Missing tag 26 (MAI)".into()))?;
    let mai = parse_tlv(merchant_account_raw)?;

    let merchant_guid = mai.get("00")
        .ok_or_else(|| AppError::QrPayloadFormat("Missing MAI tag 00 (GUID)".into()))?
        .clone();
    let account_number = mai.get("01")
        .ok_or_else(|| AppError::QrPayloadFormat("Missing MAI tag 01 (AccountNumber)".into()))?
        .clone();
    let bank_code = mai.get("02")
        .ok_or_else(|| AppError::QrPayloadFormat("Missing MAI tag 02 (BankCode)".into()))?
        .clone();

    // 5. Parse remaining fields
    let mcc = fields.get("52")
        .ok_or_else(|| AppError::QrPayloadFormat("Missing tag 52 (MCC)".into()))?
        .clone();
    let currency = fields.get("53")
        .ok_or_else(|| AppError::QrPayloadFormat("Missing tag 53 (Currency)".into()))?
        .clone();
    let amount = fields.get("54").cloned();
    let country_code = fields.get("58")
        .ok_or_else(|| AppError::QrPayloadFormat("Missing tag 58 (Country)".into()))?
        .clone();
    let merchant_name = fields.get("59")
        .ok_or_else(|| AppError::QrPayloadFormat("Missing tag 59 (MerchantName)".into()))?
        .clone();
    let merchant_city = fields.get("60")
        .ok_or_else(|| AppError::QrPayloadFormat("Missing tag 60 (MerchantCity)".into()))?
        .clone();

    // 6. Parse Additional Data Field (tag 62)
    let reference_label = fields
        .get("62")
        .and_then(|v| parse_tlv(v).ok())
        .and_then(|m| m.get("05").cloned());

    Ok(NqrPayload {
        payload_format_indicator: pfi.clone(),
        point_of_initiation: poi.clone(),
        merchant_guid,
        account_number,
        bank_code,
        merchant_category_code: mcc,
        currency,
        amount,
        country_code,
        merchant_name,
        merchant_city,
        reference_label,
        is_dynamic,
    })
}

/// Parse a raw TLV string into a flat map of tag → value.
/// Format: each field is `{2-char tag}{2-digit length}{value}`
fn parse_tlv(raw: &str) -> Result<std::collections::HashMap<String, String>, AppError> {
    let mut map = std::collections::HashMap::new();
    let mut cursor = 0;
    let bytes = raw.as_bytes();
    let len = bytes.len();

    while cursor + 4 <= len {
        let tag = &raw[cursor..cursor + 2];
        cursor += 2;

        let length_str = &raw[cursor..cursor + 2];
        cursor += 2;

        let field_len: usize = length_str
            .parse()
            .map_err(|_| AppError::QrPayloadFormat(format!("Invalid length at tag {}", tag)))?;

        if cursor + field_len > len {
            return Err(AppError::QrPayloadFormat(format!(
                "Field {} overflows payload",
                tag
            )));
        }

        let value = raw[cursor..cursor + field_len].to_string();
        cursor += field_len;

        map.insert(tag.to_string(), value);
    }

    Ok(map)
}

/// Generate a QR code PNG as base64-encoded string from an NQR payload.
pub fn generate_qr_image_base64(payload: &str) -> Result<String, AppError> {
    use image::Luma;
    use qrcode::QrCode;

    let code = QrCode::new(payload.as_bytes())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("QR generation failed: {}", e)))?;

    let image = code.render::<Luma<u8>>().min_dimensions(300, 300).build();

    let mut bytes: Vec<u8> = Vec::new();
    use image::ImageEncoder;
    let encoder = image::codecs::png::PngEncoder::new(&mut bytes);
    encoder
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            image::ColorType::L8,
        )
        .map_err(|e| AppError::Internal(anyhow::anyhow!("PNG encode failed: {}", e)))?;

    use base64::Engine;
    Ok(base64::engine::general_purpose::STANDARD.encode(&bytes))
}

fn truncate(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_decode_static_qr() {
        let params = NqrGenerateParams {
            merchant_guid: "com.shappay.ng",
            account_number: "0123456789",
            bank_code: "058",
            merchant_category_code: "6012",
            merchant_name: "John Doe",
            merchant_city: "Lagos",
            reference_label: "REF001",
            amount: None,
        };

        let payload = encode(&params);
        assert!(payload.contains("6304"), "CRC tag missing");

        let decoded = decode(&payload).expect("decode failed");
        assert_eq!(decoded.account_number, "0123456789");
        assert_eq!(decoded.bank_code, "058");
        assert_eq!(decoded.merchant_name, "John Doe");
        assert!(!decoded.is_dynamic);
    }

    #[test]
    fn test_encode_decode_dynamic_qr() {
        let params = NqrGenerateParams {
            merchant_guid: "com.shappay.ng",
            account_number: "0987654321",
            bank_code: "033",
            merchant_category_code: "6012",
            merchant_name: "Jane Store",
            merchant_city: "Abuja",
            reference_label: "INV-2026-001",
            amount: Some("5000.00"),
        };

        let payload = encode(&params);
        let decoded = decode(&payload).expect("decode failed");
        assert_eq!(decoded.amount, Some("5000.00".to_string()));
        assert!(decoded.is_dynamic);
    }

    #[test]
    fn test_crc_tamper_detection() {
        let params = NqrGenerateParams {
            merchant_guid: "com.shappay.ng",
            account_number: "0123456789",
            bank_code: "044",
            merchant_category_code: "6012",
            merchant_name: "Test Merchant",
            merchant_city: "Kano",
            reference_label: "REF002",
            amount: None,
        };

        let mut payload = encode(&params);
        // Tamper with a character mid-payload
        unsafe {
            let bytes = payload.as_bytes_mut();
            bytes[10] ^= 0x01;
        }

        let result = decode(&payload);
        assert!(result.is_err(), "Tampered payload should fail CRC");
    }
}
