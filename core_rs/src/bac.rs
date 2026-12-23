pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [
        0x67452301,
        0xEFCDAB89,
        0x98BADCFE,
        0x10325476,
        0xC3D2E1F0,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0x00);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }

    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn adjust_des_parity(key: &mut [u8]) {
    for b in key.iter_mut() {
        let parity_ones = b.count_ones() % 2;
        if parity_ones == 0 {
            *b ^= 0x01;
        }
    }
}

pub fn kdf_3des(key_seed: &[u8], counter: u32) -> [u8; 16] {
    let mut input = Vec::with_capacity(key_seed.len() + 4);
    input.extend_from_slice(key_seed);
    input.extend_from_slice(&counter.to_be_bytes());
    let digest = sha1(&input);
    let mut key = [0u8; 16];
    key.copy_from_slice(&digest[..16]);
    adjust_des_parity(&mut key);
    key
}

pub fn derive_bac_keys(mrz_info: &str) -> ([u8; 16], [u8; 16]) {
    let digest = sha1(mrz_info.as_bytes());
    let k_seed = &digest[..16];
    (kdf_3des(k_seed, 1), kdf_3des(k_seed, 2))
}

pub fn bytes_to_hex_upper(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02X}", b));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_icao_bac_key_derivation_vector() {
        // Официальный пример MRZ_info из ICAO 9303 Part 11 Appendix D
        let mrz_info = "L898902C<369080619406236";
        let (k_enc, k_mac) = derive_bac_keys(mrz_info);
        assert_eq!(bytes_to_hex_upper(&k_enc), "AB94FDECF2674FDFB9B391F85D7F76F2");
        assert_eq!(bytes_to_hex_upper(&k_mac), "7962D9ECE03D1ACD4C76089DCE131543");
    }
}
