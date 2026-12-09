use std::collections::BTreeMap;

use crate::error::{BroadswordError, Result};

/// Verify an HS256 JWT and return its claims. This is the local OIDC check
/// when `auth.hmac_secret_env` is set. A remote issuer is not contacted.
pub fn verify_hs256(token: &str, secret: &str) -> Result<BTreeMap<String, String>> {
    let mut parts = token.split('.');
    let header = parts
        .next()
        .ok_or_else(|| BroadswordError::Message("token is missing a header".into()))?;
    let payload = parts
        .next()
        .ok_or_else(|| BroadswordError::Message("token is missing a payload".into()))?;
    let signature = parts
        .next()
        .ok_or_else(|| BroadswordError::Message("token is missing a signature".into()))?;
    if parts.next().is_some() {
        return Err(BroadswordError::Message("token has extra segments".into()));
    }
    let expected = sign_hs256(&format!("{header}.{payload}"), secret)?;
    if !constant_eq(signature.as_bytes(), expected.as_bytes()) {
        return Err(BroadswordError::Message("token signature does not match".into()));
    }
    let bytes = base64url_decode(payload)?;
    let value: serde_json::Value = serde_json::from_slice(&bytes)?;
    let object = value
        .as_object()
        .ok_or_else(|| BroadswordError::Message("token payload is not an object".into()))?;
    let mut claims = BTreeMap::new();
    for (key, claim) in object {
        let text = match claim {
            serde_json::Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        claims.insert(key.clone(), text);
    }
    Ok(claims)
}

pub fn sign_hs256(message: &str, secret: &str) -> Result<String> {
    Ok(base64url_encode(&hmac_sha256(secret.as_bytes(), message.as_bytes())))
}

fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let block = 64;
    let mut key_block = [0u8; 64];
    if key.len() > block {
        let digest = Sha256::digest(key);
        key_block[..digest.len()].copy_from_slice(&digest);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut inner = [0x36u8; 64];
    let mut outer = [0x5cu8; 64];
    for i in 0..block {
        inner[i] ^= key_block[i];
        outer[i] ^= key_block[i];
    }
    let mut inner_hash = Sha256::new();
    inner_hash.update(inner);
    inner_hash.update(message);
    let inner_digest = inner_hash.finalize();
    let mut outer_hash = Sha256::new();
    outer_hash.update(outer);
    outer_hash.update(inner_digest);
    let digest = outer_hash.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn constant_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right) {
        diff |= a ^ b;
    }
    diff == 0
}

fn base64url_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8) | bytes[i + 2] as u32;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(TABLE[((n >> 6) & 63) as usize] as char);
        out.push(TABLE[(n & 63) as usize] as char);
        i += 3;
    }
    if i < bytes.len() {
        let mut n = (bytes[i] as u32) << 16;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        if i + 1 < bytes.len() {
            n |= (bytes[i + 1] as u32) << 8;
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
        }
    }
    out
}

fn base64url_decode(text: &str) -> Result<Vec<u8>> {
    fn val(byte: u8) -> Result<u8> {
        Ok(match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => {
                return Err(BroadswordError::Message(
                    "token contains a non-base64 character".into(),
                ))
            }
        })
    }
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let remaining = bytes.len() - i;
        let a = val(bytes[i])?;
        let b = if remaining > 1 { val(bytes[i + 1])? } else { 0 };
        let c = if remaining > 2 { val(bytes[i + 2])? } else { 0 };
        let d = if remaining > 3 { val(bytes[i + 3])? } else { 0 };
        out.push((a << 2) | (b >> 4));
        if remaining > 2 {
            out.push((b << 4) | (c >> 2));
        }
        if remaining > 3 {
            out.push((c << 6) | d);
        }
        i += 4;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hs256_round_trip_reads_role() {
        let header = base64url_encode(br#"{"alg":"HS256","typ":"JWT"}"#);
        let payload = base64url_encode(br#"{"sub":"ada","role":"agent"}"#);
        let signature = sign_hs256(&format!("{header}.{payload}"), "test-secret").unwrap();
        let claims = verify_hs256(&format!("{header}.{payload}.{signature}"), "test-secret").unwrap();
        assert_eq!(claims.get("role").map(String::as_str), Some("agent"));
        assert!(verify_hs256(&format!("{header}.{payload}.aaaa"), "test-secret").is_err());
    }
}
