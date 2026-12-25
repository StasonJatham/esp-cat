use super::*;
use ed25519_dalek::{Signer, SigningKey};

const SIZE: usize = BLOCK + 128;
const WIRE: usize = HEADER + SIZE + 32;

fn package(target: [u16; 3]) -> ([u8; HEADER], [u8; 32], Vec<u8>) {
    let signer = SigningKey::from_bytes(&[0x91; 32]);
    let mut image = vec![0; SIZE];
    image[0] = 0xe9;
    image[12] = 9;
    image[32..36].copy_from_slice(&0xabcd5432u32.to_le_bytes());
    image[48..54].copy_from_slice(b"99.0.0");
    image[80..87].copy_from_slice(b"esp-cat");
    let mut prefix = [0; HEADER];
    prefix[..8].copy_from_slice(b"ESPCAT01");
    for (word, value) in prefix[8..14].chunks_exact_mut(2).zip(target) {
        word.copy_from_slice(&value.to_le_bytes());
    }
    prefix[16..20].copy_from_slice(&(SIZE as u32).to_le_bytes());
    prefix[20..28].fill(0x33);
    prefix[28..60].copy_from_slice(&Sha256::digest(&image));
    let signature = signer.sign(&prefix[..64]);
    prefix[64..].copy_from_slice(&signature.to_bytes());
    (prefix, signer.verifying_key().to_bytes(), image)
}

#[test]
fn signed_image_requires_newer_version_valid_exact_size_and_signature() {
    let (mut prefix, key, _) = package([99, 0, 0]);
    assert!(Image::parse(&prefix, WIRE, &key).is_ok());
    for len in [0, WIRE - 1, WIRE + 1, MAX_LENGTH + 1] {
        assert!(Image::parse(&prefix, len, &key).is_err());
    }
    for i in [0, 8, 14, 20, 28, 60, 64, 127] {
        prefix[i] ^= 1;
        assert!(Image::parse(&prefix, WIRE, &key).is_err());
        prefix[i] ^= 1;
    }
    for target in [[0; 3], version(VERSION).unwrap()] {
        let (prefix, key, _) = package(target);
        assert!(matches!(
            Image::parse(&prefix, WIRE, &key),
            Err(Failure::Conflict)
        ));
    }
}

#[test]
fn authenticate_each_block_and_check_descriptor_and_readback() {
    let (prefix, key, plain) = package([99, 0, 0]);
    let image = Image::parse(&prefix, WIRE, &key).unwrap();
    let secret = [0x11; 32];
    let cipher = ChaCha20Poly1305::new((&secret).into());
    let mut hash = Sha256::new();
    for (idx, source) in plain.chunks(BLOCK).enumerate() {
        let mut bytes = source.to_vec();
        let mut nonce = [0u8; 12];
        nonce[..8].fill(0x33);
        nonce[8..].copy_from_slice(&(idx as u32).to_le_bytes());
        let tag = cipher
            .encrypt_inout_detached(&nonce.into(), &prefix[..64], bytes.as_mut_slice().into())
            .unwrap();
        let mut forged = bytes.clone();
        forged[0] ^= 1;
        assert!(
            image
                .open(&secret, idx * BLOCK, &mut forged, &tag.into())
                .is_err()
        );
        image
            .open(&secret, idx * BLOCK, &mut bytes, &tag.into())
            .unwrap();
        assert_eq!(source, bytes);
        hash.update(&bytes);
    }
    assert!(image.verify(hash).is_ok());
    assert!(image.verify(Sha256::new()).is_err());
    for i in [0, 12, 32, 48, 80] {
        let mut wrong = plain[..BLOCK].to_vec();
        wrong[i] ^= 1;
        let mut nonce = [0u8; 12];
        nonce[..8].fill(0x33);
        let tag = cipher
            .encrypt_inout_detached(&nonce.into(), &prefix[..64], wrong.as_mut_slice().into())
            .unwrap();
        assert!(image.open(&secret, 0, &mut wrong, &tag.into()).is_err());
    }
}

#[test]
fn previous_valid_boot_record_survives_torn_writes_and_aborted_trials() {
    let valid = Some((1, false));
    let mut raw = [0xff; 32];
    raw[..4].copy_from_slice(&2u32.to_le_bytes());
    raw[28..].copy_from_slice(&777u32.to_le_bytes());
    for state in [0u32, 1, 2, 3, 4, u32::MAX] {
        raw[24..28].copy_from_slice(&state.to_le_bytes());
        let record = entry(raw, |_, _| 777);
        assert_eq!(active([valid, record], 0), Some((0, 1, false)));
        assert_eq!(
            active([valid, record], 1),
            matches!(state, 1 | 2).then_some((1, 2, state == 1))
        );
        assert_eq!(active([valid, entry(raw, |_, _| 778)], 1), None);
    }
    assert_eq!(active([None, None], 0), None);
}
