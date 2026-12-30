//! Pure integer SHA-256 content addressing (`no_std`-style, zero dependencies, zero panics).
//!
//! Used across `frisket-diff`, `frisket-export-docx`, `frisket-export-pptx`, `frisket-export-gdocs`,
//! and `frisket-export-gslides` to tag and deduplicate `3×` PNG figures without pulling external
//! crypto crates or touching I/O (`effects = []`).

const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

const IV: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

/// Computes the lowercase 64-character hexadecimal SHA-256 digest of `data`.
#[must_use]
#[tauten::pure]
pub fn sha256_hex(data: &[u8]) -> String {
    let digest = sha256_bytes(data);
    let mut out = String::with_capacity(64);
    for byte in digest {
        let hi = HEX.get(usize::from(byte >> 4)).copied().unwrap_or(b'0');
        let lo = HEX.get(usize::from(byte & 0x0f)).copied().unwrap_or(b'0');
        out.push(char::from(hi));
        out.push(char::from(lo));
    }
    out
}

const HEX: &[u8; 16] = b"0123456789abcdef";

/// Computes the 32-byte SHA-256 digest of `data` using FIPS 180-4 without panics.
#[must_use]
#[tauten::pure]
pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let rem = data.len().saturating_add(1).rem_euclid(64);
    let pad_zeros = if rem <= 56 { 56 - rem } else { 120 - rem };
    let mut msg = Vec::with_capacity(
        data.len()
            .saturating_add(1)
            .saturating_add(pad_zeros)
            .saturating_add(8),
    );
    msg.extend_from_slice(data);
    msg.push(0x80);
    msg.resize(msg.len().saturating_add(pad_zeros), 0);
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let mut state = IV;
    for chunk in msg.as_chunks::<64>().0 {
        compress(&mut state, chunk);
    }
    let mut out = [0u8; 32];
    for (idx, word) in state.iter().enumerate() {
        let bytes = word.to_be_bytes();
        let base = idx.saturating_mul(4);
        if let Some(slot) = out.get_mut(base..base.saturating_add(4)) {
            slot.copy_from_slice(&bytes);
        }
    }
    out
}

fn compress(state: &mut [u32; 8], block: &[u8]) {
    let mut w = [0u32; 64];
    for i in 0usize..16 {
        let base = i.saturating_mul(4);
        let b0 = block.get(base).copied().unwrap_or(0);
        let b1 = block.get(base.saturating_add(1)).copied().unwrap_or(0);
        let b2 = block.get(base.saturating_add(2)).copied().unwrap_or(0);
        let b3 = block.get(base.saturating_add(3)).copied().unwrap_or(0);
        if let Some(slot) = w.get_mut(i) {
            *slot = u32::from_be_bytes([b0, b1, b2, b3]);
        }
    }
    for i in 16usize..64 {
        let w15 = w.get(i.saturating_sub(15)).copied().unwrap_or(0);
        let w2 = w.get(i.saturating_sub(2)).copied().unwrap_or(0);
        let w16 = w.get(i.saturating_sub(16)).copied().unwrap_or(0);
        let w7 = w.get(i.saturating_sub(7)).copied().unwrap_or(0);
        let s0 = w15.rotate_right(7) ^ w15.rotate_right(18) ^ (w15 >> 3);
        let s1 = w2.rotate_right(17) ^ w2.rotate_right(19) ^ (w2 >> 10);
        if let Some(slot) = w.get_mut(i) {
            *slot = w16.wrapping_add(s0).wrapping_add(w7).wrapping_add(s1);
        }
    }

    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ ((!e) & g);
        let ki = K.get(i).copied().unwrap_or(0);
        let wi = w.get(i).copied().unwrap_or(0);
        let temp1 = h
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(ki)
            .wrapping_add(wi);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = s0.wrapping_add(maj);

        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
    }

    let added = [a, b, c, d, e, f, g, h];
    for (dst, delta) in state.iter_mut().zip(added) {
        *dst = dst.wrapping_add(delta);
    }
}

/// Formats a canonical Frisket figure/element semantic tag (`frisket:fig:<key>:sha256:<hex>`).
#[must_use]
#[tauten::pure]
pub fn format_fig_tag(key: &str, sha256: &str) -> String {
    format!("frisket:fig:{key}:sha256:{sha256}")
}

/// Formats a canonical Frisket slide element tag (`frisket:el:<key>` or `frisket:el:<key>:sha256:<hex>`).
#[must_use]
#[tauten::pure]
pub fn format_slide_tag(key: &str, sha256: Option<&str>) -> String {
    match sha256 {
        Some(hash) => format!("frisket:el:{key}:sha256:{hash}"),
        None => format!("frisket:el:{key}"),
    }
}

/// Parses a `frisket:fig:<key>:sha256:<hex>` or `frisket:el:<key>[:sha256:<hex>]` tag.
#[must_use]
#[tauten::pure]
pub fn parse_frisket_tag(raw: &str) -> Option<(String, Option<String>)> {
    let rest = raw
        .strip_prefix("frisket:fig:")
        .or_else(|| raw.strip_prefix("frisket:el:"))?;
    if let Some((key, hash)) = rest.split_once(":sha256:") {
        if key.is_empty() || hash.len() != 64 {
            return None;
        }
        Some((key.to_owned(), Some(hash.to_owned())))
    } else if !rest.is_empty() {
        Some((rest.to_owned(), None))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{format_fig_tag, format_slide_tag, parse_frisket_tag, sha256_hex};

    #[test]
    fn fips_180_4_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn tag_roundtrip() {
        let h = sha256_hex(b"png-bytes");
        let ftag = format_fig_tag("arch", &h);
        assert_eq!(
            parse_frisket_tag(&ftag),
            Some(("arch".to_owned(), Some(h.clone())))
        );
        let stag = format_slide_tag("s1:title", None);
        assert_eq!(
            parse_frisket_tag(&stag),
            Some(("s1:title".to_owned(), None))
        );
        let itag = format_slide_tag("s2:fig0", Some(&h));
        assert_eq!(
            parse_frisket_tag(&itag),
            Some(("s2:fig0".to_owned(), Some(h)))
        );
    }
}
