//! Time-based one-time passwords (RFC 6238, as authenticator apps implement them) and recovery codes.

use data_encoding::{BASE32_NOPAD, BASE64};
use hmac::{Hmac, KeyInit, Mac};
use laravel::time::Timestamp;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use qrcode::QrCode;
use qrcode::render::svg;
use sha1::Sha1;
use subtle::ConstantTimeEq;

const PERIOD: i64 = 30;
const DIGITS: u32 = 6;
const RECOVERY_CODES: usize = 8;

/// A new random 160-bit secret, base32 encoded as authenticator apps expect it.
pub fn new_secret() -> String {
    BASE32_NOPAD.encode(&random_bytes::<20>())
}

/// The time step that `code` belongs to, when it is the code for the current step or a neighbouring one.
///
/// Steps up to and including `last_used` are skipped, so a code that already signed someone in can't be replayed.
pub fn verify(secret: &str, code: &str, at: Timestamp, last_used: Option<i64>) -> Option<i64> {
    let key = BASE32_NOPAD.decode(secret.as_bytes()).ok()?;
    let code: String = code.chars().filter(|character| !character.is_whitespace()).collect();
    let current = step(at);
    let mut matched = None;

    for candidate in [current - 1, current, current + 1] {
        let expected = format!("{:0width$}", code_at(&key, candidate), width = DIGITS as usize);
        let fresh = last_used.is_none_or(|last| candidate > last);

        if bool::from(expected.as_bytes().ct_eq(code.as_bytes())) && fresh {
            matched = Some(candidate);
        }
    }

    matched
}

pub fn step(at: Timestamp) -> i64 {
    at.as_second().div_euclid(PERIOD)
}

/// The code for one time step, by HOTP's dynamic truncation (RFC 4226, section 5.3).
pub fn code_at(key: &[u8], step: i64) -> u32 {
    let mut mac = Hmac::<Sha1>::new_from_slice(key).expect("HMAC accepts keys of any length");
    mac.update(&step.to_be_bytes());
    let hash = mac.finalize().into_bytes();

    let offset = usize::from(hash[hash.len() - 1] & 0x0f);
    let binary = u32::from_be_bytes([hash[offset], hash[offset + 1], hash[offset + 2], hash[offset + 3]]) & 0x7fff_ffff;

    binary % 10_u32.pow(DIGITS)
}

/// The `otpauth://` link an authenticator app reads from the QR code.
pub fn otpauth_uri(issuer: &str, account: &str, secret: &str) -> String {
    let issuer = utf8_percent_encode(issuer, NON_ALPHANUMERIC).to_string();
    let account = utf8_percent_encode(account, NON_ALPHANUMERIC);

    format!(
        "otpauth://totp/{issuer}:{account}?secret={secret}&issuer={issuer}&algorithm=SHA1&digits={DIGITS}&period={PERIOD}"
    )
}

/// The QR code for `uri` as an SVG data URL, drawn here so the secret never leaves the server.
pub fn qr_code(uri: &str) -> laravel::Result<String> {
    let code = QrCode::new(uri.as_bytes())?;
    let image = code.render::<svg::Color>().min_dimensions(192, 192).build();

    Ok(format!("data:image/svg+xml;base64,{}", BASE64.encode(image.as_bytes())))
}

/// Fresh single-use recovery codes, such as `k3m9q-x7d2p`.
pub fn recovery_codes() -> Vec<String> {
    (0..RECOVERY_CODES)
        .map(|_| {
            let code = BASE32_NOPAD.encode(&random_bytes::<7>()).to_lowercase();

            format!("{}-{}", &code[..5], &code[5..10])
        })
        .collect()
}

/// The position of `code` among `codes`, ignoring case, spaces and dashes, compared in constant time.
pub fn find_recovery_code(codes: &[String], code: &str) -> Option<usize> {
    let given = normalize(code);
    let mut found = None;

    for (index, candidate) in codes.iter().enumerate() {
        if bool::from(normalize(candidate).as_bytes().ct_eq(given.as_bytes())) {
            found = Some(index);
        }
    }

    found
}

fn normalize(code: &str) -> String {
    code.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| character.to_ascii_lowercase())
        .collect()
}

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).expect("the operating system couldn't provide random bytes");

    bytes
}
