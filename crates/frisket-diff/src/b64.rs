//! Panic-free Base64 encoder shared by Docs and Slides patch reconcilers (`effects = []`).

const ALPHA: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encodes `input` bytes to standard RFC 4648 Base64 without panics.
#[must_use]
pub fn encode_b64(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3).saturating_mul(4));
    let (chunks, rem) = input.as_chunks::<3>();
    for c in chunks {
        let n = (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2]);
        push_sym(&mut out, (n >> 18) & 63);
        push_sym(&mut out, (n >> 12) & 63);
        push_sym(&mut out, (n >> 6) & 63);
        push_sym(&mut out, n & 63);
    }
    if let [b0] = rem {
        let n = u32::from(*b0) << 16;
        push_sym(&mut out, (n >> 18) & 63);
        push_sym(&mut out, (n >> 12) & 63);
        out.push_str("==");
    } else if let [b0, b1] = rem {
        let n = (u32::from(*b0) << 16) | (u32::from(*b1) << 8);
        push_sym(&mut out, (n >> 18) & 63);
        push_sym(&mut out, (n >> 12) & 63);
        push_sym(&mut out, (n >> 6) & 63);
        out.push('=');
    }
    out
}

fn push_sym(out: &mut String, idx: u32) {
    let byte = ALPHA.get(idx as usize).copied().unwrap_or(b'A');
    out.push(char::from(byte));
}
