//! Criptografia do PDF (manipulador padrão, revisões 2 a 4): MD5, RC4 e AES-CBC (só decifrar).
//!
//! Implementações pequenas e só para leitura de PDF; não use fora daqui.

/// MD5 (RFC 1321) de `data`.
pub(super) fn md5(data: &[u8]) -> [u8; 16] {
    const SHIFTS: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    let constants: Vec<u32> = (0..64)
        .map(|i| ((f64::from(i + 1)).sin().abs() * 4_294_967_296.0) as u32)
        .collect();
    let mut state: [u32; 4] = [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((data.len() as u64).wrapping_mul(8)).to_le_bytes());
    for block in message.chunks(64) {
        let words: Vec<u32> = block
            .chunks(4)
            .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
            .collect();
        let [mut a, mut b, mut c, mut d] = state;
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let rotated = a
                .wrapping_add(f)
                .wrapping_add(constants[i])
                .wrapping_add(words[g])
                .rotate_left(SHIFTS[i]);
            (a, d, c) = (d, c, b);
            b = b.wrapping_add(rotated);
        }
        state = [
            state[0].wrapping_add(a),
            state[1].wrapping_add(b),
            state[2].wrapping_add(c),
            state[3].wrapping_add(d),
        ];
    }
    let mut out = [0u8; 16];
    for (slot, word) in out.chunks_mut(4).zip(state) {
        slot.copy_from_slice(&word.to_le_bytes());
    }
    out
}

/// RC4: cifra e decifra são a mesma operação.
pub(super) fn rc4(key: &[u8], data: &[u8]) -> Vec<u8> {
    if key.is_empty() {
        return data.to_vec();
    }
    let mut s: Vec<u8> = (0..=255).collect();
    let mut j = 0usize;
    for i in 0..256 {
        j = (j + usize::from(s[i]) + usize::from(key[i % key.len()])) % 256;
        s.swap(i, j);
    }
    let (mut i, mut j) = (0usize, 0usize);
    data.iter()
        .map(|byte| {
            i = (i + 1) % 256;
            j = (j + usize::from(s[i])) % 256;
            s.swap(i, j);
            byte ^ s[(usize::from(s[i]) + usize::from(s[j])) % 256]
        })
        .collect()
}

fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut product = 0;
    while b != 0 {
        if b & 1 != 0 {
            product ^= a;
        }
        let carry = a & 0x80;
        a <<= 1;
        if carry != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    product
}

/// Caixa-S inversa do AES, calculada (inverso em GF(2^8) e transformação afim).
fn inverse_sbox() -> [u8; 256] {
    let mut inverse = [0u8; 256];
    for x in 0..=255u8 {
        let inv = if x == 0 {
            0
        } else {
            (1..=255u8).find(|&y| gmul(x, y) == 1).unwrap_or(0)
        };
        let s = inv
            ^ inv.rotate_left(1)
            ^ inv.rotate_left(2)
            ^ inv.rotate_left(3)
            ^ inv.rotate_left(4)
            ^ 0x63;
        inverse[usize::from(s)] = x;
    }
    inverse
}

/// Decifra `data` (múltiplo de 16) em AES-CBC com `key` (16 ou 32 bytes) e `iv`; devolve `None` se a chave não servir.
pub(super) fn aes_cbc_decrypt(key: &[u8], iv: &[u8; 16], data: &[u8]) -> Option<Vec<u8>> {
    let rounds = match key.len() {
        16 => 10,
        32 => 14,
        _ => return None,
    };
    let inv_sbox = inverse_sbox();
    let mut sbox = [0u8; 256];
    for (s, &x) in inv_sbox.iter().enumerate() {
        sbox[usize::from(x)] = s as u8;
    }
    // expansão da chave
    let words = key.len() / 4;
    let mut round_keys: Vec<[u8; 4]> = key.chunks(4).map(|w| [w[0], w[1], w[2], w[3]]).collect();
    let mut rcon = 1u8;
    for i in words..4 * (rounds + 1) {
        let mut temp = round_keys[i - 1];
        if i % words == 0 {
            temp = [
                sbox[usize::from(temp[1])] ^ rcon,
                sbox[usize::from(temp[2])],
                sbox[usize::from(temp[3])],
                sbox[usize::from(temp[0])],
            ];
            rcon = gmul(rcon, 2);
        } else if words > 6 && i % words == 4 {
            temp = temp.map(|b| sbox[usize::from(b)]);
        }
        let previous = round_keys[i - words];
        round_keys.push([
            previous[0] ^ temp[0],
            previous[1] ^ temp[1],
            previous[2] ^ temp[2],
            previous[3] ^ temp[3],
        ]);
    }
    let add_round_key = |state: &mut [u8; 16], round: usize| {
        for column in 0..4 {
            for row in 0..4 {
                state[column * 4 + row] ^= round_keys[round * 4 + column][row];
            }
        }
    };
    let mut out = Vec::with_capacity(data.len());
    let mut previous = *iv;
    for block in data.as_chunks::<16>().0 {
        let mut state: [u8; 16] = *block;
        add_round_key(&mut state, rounds);
        for round in (0..rounds).rev() {
            // InvShiftRows
            let copy = state;
            for column in 0..4 {
                for row in 0..4 {
                    state[((column + row) % 4) * 4 + row] = copy[column * 4 + row];
                }
            }
            for byte in &mut state {
                *byte = inv_sbox[usize::from(*byte)];
            }
            add_round_key(&mut state, round);
            if round != 0 {
                for column in 0..4 {
                    let c = [
                        state[column * 4],
                        state[column * 4 + 1],
                        state[column * 4 + 2],
                        state[column * 4 + 3],
                    ];
                    for row in 0..4 {
                        state[column * 4 + row] = gmul(c[row], 14)
                            ^ gmul(c[(row + 1) % 4], 11)
                            ^ gmul(c[(row + 2) % 4], 13)
                            ^ gmul(c[(row + 3) % 4], 9);
                    }
                }
            }
        }
        out.extend(state.iter().zip(previous.iter()).map(|(a, b)| a ^ b));
        previous = *block;
    }
    Some(out)
}

/// Decifra um dado AES do PDF: 16 bytes de IV, blocos CBC e preenchimento PKCS#7.
pub(super) fn aes_pdf_decrypt(key: &[u8], data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 32 {
        return Some(Vec::new());
    }
    let iv: [u8; 16] = data[..16].try_into().ok()?;
    let body = &data[16..];
    let mut plain = aes_cbc_decrypt(key, &iv, &body[..body.len() / 16 * 16])?;
    if let Some(&pad) = plain.last()
        && (1..=16).contains(&pad)
        && usize::from(pad) <= plain.len()
    {
        plain.truncate(plain.len() - usize::from(pad));
    }
    Some(plain)
}

/// A senha de 32 bytes de preenchimento do PDF.
pub(super) const PADDING: [u8; 32] = [
    0x28, 0xbf, 0x4e, 0x5e, 0x4e, 0x75, 0x8a, 0x41, 0x64, 0x00, 0x4e, 0x56, 0xff, 0xfa, 0x01, 0x08,
    0x2e, 0x2e, 0x00, 0xb6, 0xd0, 0x68, 0x3e, 0x80, 0x2f, 0x0c, 0xa9, 0xfe, 0x64, 0x53, 0x69, 0x7a,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::hex;

    #[test]
    fn md5_vectors() {
        assert_eq!(hex(&md5(b"")), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(hex(&md5(b"abc")), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(hex(&md5(&[b'a'; 100])), "36a92cc94a9e0fa21f625f8bfb007adf");
    }

    #[test]
    fn rc4_vector() {
        assert_eq!(hex(&rc4(b"Key", b"Plaintext")), "bbf316e8d940af0ad3");
        assert_eq!(rc4(b"Key", &rc4(b"Key", b"round trip")), b"round trip");
    }

    #[test]
    fn aes_vectors() {
        // FIPS-197 C.1 (AES-128) e C.3 (AES-256), IV zero: CBC de um bloco é ECB
        let plain: Vec<u8> = (0..16u8).map(|i| i * 0x11).collect();
        let key128: Vec<u8> = (0..16u8).collect();
        let cipher128 = [
            0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4,
            0xc5, 0x5a,
        ];
        assert_eq!(
            aes_cbc_decrypt(&key128, &[0; 16], &cipher128),
            Some(plain.clone())
        );
        let key256: Vec<u8> = (0..32u8).collect();
        let cipher256 = [
            0x8e, 0xa2, 0xb7, 0xca, 0x51, 0x67, 0x45, 0xbf, 0xea, 0xfc, 0x49, 0x90, 0x4b, 0x49,
            0x60, 0x89,
        ];
        assert_eq!(aes_cbc_decrypt(&key256, &[0; 16], &cipher256), Some(plain));
        assert_eq!(aes_cbc_decrypt(&[0; 5], &[0; 16], &cipher128), None);
    }
}
