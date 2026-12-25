mod progress;
use chacha20poly1305::{AeadInOut, ChaCha20Poly1305, KeyInit};
use ed25519_dalek::{Signature, VerifyingKey};
pub use progress::{Progress, Throughput};
use sha2::{Digest, Sha256};

pub const BLOCK: usize = 4096;
pub const CAPACITY: usize = 0x700000;
pub const HEADER: usize = 128;
pub const MAX_LENGTH: usize = HEADER + CAPACITY + CAPACITY / BLOCK * 16;
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Invalid,
    Conflict,
    Flash,
}

pub struct Image {
    header: [u8; 64],
    length: usize,
    version: [u16; 3],
}

fn version(text: &str) -> Option<[u16; 3]> {
    let mut parts = text.split('.');
    let values = [
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ];
    parts.next().is_none().then_some(values)
}

impl Image {
    pub fn parse(prefix: &[u8; HEADER], size: usize, public: &[u8; 32]) -> Result<Self, Failure> {
        let header: [u8; 64] = prefix[..64].try_into().map_err(|_| Failure::Invalid)?;
        if &header[..8] != b"ESPCAT01" || header[14..16] != [0; 2] || header[60..] != [0; 4] {
            return Err(Failure::Invalid);
        }
        let length = u32::from_le_bytes([header[16], header[17], header[18], header[19]]) as usize;
        if !(112..=CAPACITY).contains(&length)
            || !length.is_multiple_of(4)
            || size != HEADER + length + length.div_ceil(BLOCK) * 16
        {
            return Err(Failure::Invalid);
        }
        let sig = Signature::from_slice(&prefix[64..]).map_err(|_| Failure::Invalid)?;
        VerifyingKey::from_bytes(public)
            .and_then(|k| k.verify_strict(&header, &sig))
            .map_err(|_| Failure::Invalid)?;
        let target = [8, 10, 12].map(|i| u16::from_le_bytes([header[i], header[i + 1]]));
        if target <= version(VERSION).ok_or(Failure::Conflict)? {
            return Err(Failure::Conflict);
        }
        Ok(Self {
            header,
            length,
            version: target,
        })
    }

    pub fn length(&self) -> usize {
        self.length
    }

    pub fn open(
        &self,
        key: &[u8; 32],
        offset: usize,
        bytes: &mut [u8],
        tag: &[u8; 16],
    ) -> Result<(), Failure> {
        if offset >= self.length
            || !offset.is_multiple_of(BLOCK)
            || bytes.len() != (self.length - offset).min(BLOCK)
        {
            return Err(Failure::Invalid);
        }
        let mut nonce = [0u8; 12];
        nonce[..8].copy_from_slice(&self.header[20..28]);
        nonce[8..].copy_from_slice(&((offset / BLOCK) as u32).to_le_bytes());
        ChaCha20Poly1305::new(key.into())
            .decrypt_inout_detached(&nonce.into(), &self.header, bytes.into(), tag.into())
            .map_err(|_| Failure::Invalid)?;
        if offset == 0 {
            let name = &bytes[80..112];
            let text = core::str::from_utf8(&bytes[48..80])
                .map_err(|_| Failure::Invalid)?
                .trim_end_matches('\0');
            if bytes[0] != 0xe9
                || bytes[12..14] != [9, 0]
                || bytes[32..36] != 0xabcd5432u32.to_le_bytes()
                || !name.starts_with(b"esp-cat\0")
                || version(text) != Some(self.version)
            {
                return Err(Failure::Invalid);
            }
        }
        Ok(())
    }

    pub fn verify(&self, hash: Sha256) -> Result<(), Failure> {
        if hash.finalize()[..] == self.header[28..60] {
            Ok(())
        } else {
            Err(Failure::Flash)
        }
    }
}

pub fn key_id(public: &[u8; 32]) -> [u8; 8] {
    let digest = Sha256::digest(public);
    core::array::from_fn(|i| digest[i])
}

pub fn entry(raw: [u8; 32], crc: fn(u32, &[u8]) -> u32) -> Option<(u32, bool)> {
    let seq = u32::from_le_bytes(raw[..4].try_into().ok()?);
    let state = u32::from_le_bytes(raw[24..28].try_into().ok()?);
    if seq == 0
        || seq >= u32::MAX - 1
        || !matches!(state, 1 | 2)
        || raw[28..] != crc(u32::MAX, &raw[..4]).to_le_bytes()
    {
        return None;
    }
    Some((seq, state == 1))
}

pub fn active(entries: [Option<(u32, bool)>; 2], running_slot: u32) -> Option<(usize, u32, bool)> {
    entries
        .into_iter()
        .enumerate()
        .filter_map(|(i, e)| e.map(|(seq, trial)| (i, seq, trial)))
        .filter(|(_, seq, _)| (seq - 1) % 2 == running_slot)
        .max_by_key(|e| e.1)
}

#[cfg(test)]
mod tests;
