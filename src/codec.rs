// Copyright (C) 2026 DimonFalkon. GPL-3.0-only. See NOTICE for the section 7(b) attribution term.
use super::*;
use aws_lc_rs::{
    aead::{AES_256_GCM, Aad, Nonce, RandomizedNonceKey},
    pbkdf2, rand,
};
use std::num::NonZeroU32;
use zeroize::Zeroizing;
pub const BLOCK: u64 = 4 * 1024 * 1024;
const EXTRA: u64 = 28; // 96-bit random nonce and 128-bit tag per record

pub fn wire_len(n: u64, encrypted: bool) -> u64 {
    if encrypted {
        n.saturating_add(n.div_ceil(BLOCK) * EXTRA)
    } else {
        n
    }
}
pub fn payload_limit(limit: u64) -> u64 {
    let block = BLOCK + EXTRA;
    (limit / block) * BLOCK + (limit % block).saturating_sub(EXTRA)
}
pub fn salt() -> Result<[u8; 16]> {
    let mut value = [0; 16];
    rand::fill(&mut value).map_err(|_| error("crypto"))?;
    Ok(value)
}
pub struct Cipher {
    key: Option<RandomizedNonceKey>,
    context: Vec<u8>,
}
impl Cipher {
    pub fn new(password: &str, src: &Source, p: &Parts) -> Result<Self> {
        let key = if let Some(salt) = p.salt {
            if password.is_empty() {
                return Err(error("password"));
            }
            let mut key = Zeroizing::new([0u8; 32]);
            pbkdf2::derive(
                pbkdf2::PBKDF2_HMAC_SHA256,
                NonZeroU32::new(600_000).unwrap(),
                &salt,
                password.as_bytes(),
                &mut key[..],
            );
            Some(RandomizedNonceKey::new(&AES_256_GCM, &key[..]).map_err(|_| error("crypto"))?)
        } else {
            None
        };
        let context =
            serde_json::to_vec(&("Kroivo2", &src.name, src.size, p.chunk, p.tree)).unwrap();
        Ok(Self { key, context })
    }
    fn aad(&self, pos: u64) -> Aad<Vec<u8>> {
        let mut context = self.context.clone();
        context.extend_from_slice(&pos.to_be_bytes());
        Aad::from(context)
    }
    pub fn encode(&self, buf: &mut Vec<u8>, pos: u64) -> Result<()> {
        if let Some(key) = &self.key {
            let nonce = key
                .seal_in_place_append_tag(self.aad(pos), buf)
                .map_err(|_| error("crypto"))?;
            buf.extend_from_slice(nonce.as_ref());
        }
        Ok(())
    }
    pub fn decode<'a>(&self, buf: &'a mut [u8], pos: u64) -> Result<&'a [u8]> {
        if let Some(key) = &self.key {
            let (data, nonce) =
                buf.split_at_mut(buf.len().checked_sub(12).ok_or(error("invalid"))?);
            let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| error("invalid"))?;
            return key
                .open_in_place(nonce, self.aad(pos), data)
                .map(|p| &*p)
                .map_err(|_| error("password"));
        }
        Ok(buf)
    }
}
