//! RFC 6920 named-information IRIs, the `target.source` of a local file.
//!
//! A file picked from disk has no dereferenceable IRI, and that is the one
//! place this tool knowingly bends the REC (see the specification,
//! *Decisions that were open*). `urn:sha256:` was the first draft's choice,
//! but it is not a registered URN namespace; `ni:` is standardised for
//! exactly this, naming a resource by a hash of its content.

use sha2::{Digest, Sha256};

/// `ni:///sha-256;…` for `bytes`: the SHA-256 digest in unpadded base64url,
/// with an empty authority.
pub fn sha256(bytes: &[u8]) -> String {
    format!("ni:///sha-256;{}", base64url(&Sha256::digest(bytes)))
}

/// Unpadded base64url (RFC 4648, section 5), as RFC 6920 requires.
///
/// Fifteen lines, so written here rather than taken as a dependency.
fn base64url(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity((bytes.len() * 4).div_ceil(3));
    for chunk in bytes.chunks(3) {
        let group = chunk
            .iter()
            .enumerate()
            .fold(0u32, |acc, (i, &b)| acc | u32::from(b) << (16 - 8 * i));
        // One byte makes two characters, two make three, three make four.
        for i in 0..=chunk.len() {
            out.push(char::from(ALPHABET[(group >> (18 - 6 * i) & 63) as usize]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_rfc_6920_example() {
        // Section 8.1: the hash of "Hello World!", which is also the `source`
        // in the specification's example annotation.
        assert_eq!(
            sha256(b"Hello World!"),
            "ni:///sha-256;f4OxZX_x_FO5LcGBSKHWXfwtSx-j1ncoSt3SABJtkGk"
        );
    }

    #[test]
    fn hashes_the_empty_file() {
        assert_eq!(
            sha256(b""),
            "ni:///sha-256;47DEQpj8HBSa-_TImW-5JCeuQeRkm5NMpJWZG3hSuFU"
        );
    }

    #[test]
    fn base64url_matches_the_rfc_4648_vectors() {
        // Section 10, unpadded.
        for (input, output) in [
            ("", ""),
            ("f", "Zg"),
            ("fo", "Zm8"),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg"),
            ("fooba", "Zm9vYmE"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64url(input.as_bytes()), output, "{input:?}");
        }
    }

    #[test]
    fn base64url_uses_the_url_safe_alphabet() {
        // 0xfb 0xff is "+/8" in standard base64.
        assert_eq!(base64url(&[0xfb, 0xff]), "-_8");
    }
}
