use std::fs;
use std::cmp::Ordering;

const BYTE_BUFF_SIZE: usize = 2876;
const MAX_KEY_SIZE: usize = 40;

const BASE64_ALPHABET: [u8; 64] =
    *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

// ASCII 0x00..0x7F
const ASCII_FREQ: [f64; 129] = [
    // 0x00..0x1F control chars (very rare, near zero probability)
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,

    // 0x20 ' '
    18.0, // space ~18%

    // 0x21..0x2F punctuation
    0.2, 0.01, 0.02, 0.01, 0.05, 0.01, 0.02, 0.01, // ! " # $ % & '
    0.05, 0.05, 0.01, 0.1, 0.1, 0.1, 0.15, 0.15,   // ( ) * + , - . /
    
    // 0x30..0x39 digits
    0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5,

    // 0x3A..0x40 punctuation
    0.2, 0.01, 0.2, 0.01, 0.01, 0.1, 0.01,

    // 0x41..0x5A uppercase A-Z
    0.8, 0.15, 0.27, 0.43, 1.2, 0.23, 0.2, 0.59, 0.73, 0.01,
    0.07, 0.4, 0.26, 0.69, 0.76, 0.18, 0.01, 0.6, 0.63, 0.91,
    0.29, 0.21, 0.21, 0.02, 0.21, 0.01,

    // 0x5B..0x60 punctuation
    0.01, 0.01, 0.01, 0.01, 0.01, 0.05,

    // 0x61..0x7A lowercase a-z
    8.12, 1.49, 2.71, 4.32, 12.02, 2.30, 2.03, 5.92, 7.31, 0.10,
    0.69, 3.98, 2.61, 6.95, 7.68, 1.82, 0.11, 6.02, 6.28, 9.10,
    2.88, 2.09, 2.11, 0.17, 2.11, 0.07,

    // 0x7B..0x7E punctuation
    0.01, 0.01, 0.01, 0.01,

    // 0x7F DEL
    0.0
];

const INVALID: u8 = 0xFF;
const fn build_reverse() -> [u8; 256] {
    let mut table = [INVALID; 256];
    let mut i = 0;
    while i < BASE64_ALPHABET.len() {
        let ch = BASE64_ALPHABET[i] as usize;
        table[ch] = i as u8;
        i += 1;
    }
    table
}
const BASE64_REVERSE: [u8; 256] = build_reverse();

fn decode_base64(input: &str, out: &mut [u8]) -> usize {
    let input_bytes: &[u8] = input.as_bytes();
    let mut out_idx: usize = 0;

    if input_bytes.len() % 4 != 0 {
        panic!("base64 length must be multiple of 4");
    }
    let pad = input_bytes.iter().rev().take_while(|&&c| c == b'=').count();
    let expected = (input_bytes.len() / 4) * 3 - pad;

    if out.len() < expected {
        panic!("output buffer too small: need {expected}, have {}", out.len());
    }

    for chunk in input_bytes.chunks(4) {
        /*
         * We have to go from this:
         * s0 = [ 0  0 b7 b6 b5 b4 b3 b2 ]
         * s1 = [ 0  0 b1 b0 c7 c6 c5 c4 ]
         * s2 = [ 0  0 c3 c2 c1 c0 d7 d6 ]
         * s3 = [ 0  0 d5 d4 d3 d2 d1 d0 ]
         * to this:
         * b1 = [ b7 b6 b5 b4 b3 b2 b1 b0 ]
         * b2 = [ c7 c6 c5 c4 c3 c2 c1 c0 ]
         * b3 = [ d7 d6 d5 d4 d3 d2 d1 d0 ]
         */
        let s0 = BASE64_REVERSE[chunk[0] as usize];
        let s1 = BASE64_REVERSE[chunk[1] as usize];

        // handle padding chunks up-front and continue
        if chunk.len() == 4 && chunk[2] == b'=' && chunk[3] == b'=' {
            // pattern "xx==": produce 1 byte
            if s0 == INVALID || s1 == INVALID { panic!("invalid base64 character"); }
            let b0 = (s0 << 2) | (s1 >> 4);
            out[out_idx] = b0;
            out_idx += 1;
            continue;
        }

        let s2 = BASE64_REVERSE[chunk[2] as usize];
        if chunk.len() == 4 && chunk[3] == b'=' {
            // pattern "xxx=": produce 2 bytes
            if s0 == INVALID || s1 == INVALID || s2 == INVALID { panic!("invalid base64 character"); }
            let b0 = (s0 << 2) | (s1 >> 4);
            let b1_fixed = ((s1 & 0x0F) << 4) | (s2 >> 2);
            out[out_idx] = b0;
            out[out_idx + 1] = b1_fixed;
            out_idx += 2;
            continue;
        }

        let s3 = BASE64_REVERSE[chunk[3] as usize];

        if s0 == INVALID || s1 == INVALID || s2 == INVALID || s3 == INVALID {
            println!("chunk: {:?}", chunk);
            println!("s0: {} (from '{}')", s0, chunk[0] as char);
            println!("s1: {} (from '{}')", s1, chunk[1] as char);
            println!("s2: {} (from '{}')", s2, chunk[2] as char);
            println!("s3: {} (from '{}')", s3, chunk[3] as char);
            panic!("invalid base64 character");
        }

        // b1 = [ b7 b6 b5 b4 b3 b2 b1 b0 ]
        let b0 = (s0 << 2) | (s1 >> 4);
        // b2 = [ c7 c6 c5 c4 c3 c2 c1 c0 ]
        let b1 = ((s1 & 0x0F) << 4) | (s2 >> 2); // (kept as-is per your constraint)
        // b3 = [ d7 d6 d5 d4 d3 d2 d1 d0 ]
        let b2 = (s2 << 6) | s3;

        out[out_idx] = b0;
        out[out_idx+1] = b1;
        out[out_idx+2] = b2;
        out_idx += 3;
    }

    debug_assert_eq!(out_idx, expected);
    out_idx
}

fn hamming_distance(lhs: &[u8], rhs: &[u8]) -> u32 {
    assert_eq!(lhs.len(), rhs.len());
    let mut dist_counter: u32 = 0;

    for i in 0..lhs.len() {
        let diff_bits = lhs[i] ^ rhs[i];
        dist_counter += diff_bits.count_ones();
    }

    dist_counter
}

fn norm_hd_for_k(buf: &[u8], k: usize, blocks: usize) -> Option<f64> {
    // Use the first `blocks` non-overlapping chunks of size k
    let parts = buf.chunks_exact(k).take(blocks).collect::<Vec<_>>();
    if parts.len() < 2 { return None; }

    // Average the normalized distance over ALL unordered pairs
    let mut total = 0.0;
    let mut count = 0;
    for i in 0..parts.len() {
        for j in (i+1)..parts.len() {
            let d = hamming_distance(parts[i], parts[j]) as f64 / k as f64;
            total += d;
            count += 1;
        }
    }
    Some(total / count as f64)
}

fn xor_with_repeating_key(ciphertext: &[u8], key: &[u8], out: &mut [u8]) {
    assert_eq!(ciphertext.len(), out.len());
    assert!(!key.is_empty());
    for (i, &b) in ciphertext.iter().enumerate() {
        out[i] = b ^ key[i % key.len()];
    }
}

fn xor_buff_with_single_char(buff: &[u8], key: u8, out: &mut [u8]) {
    assert_eq!(buff.len(), out.len());
    let buff_size = out.len();
    for i in 0..buff_size {
        out[i] = buff[i] ^ key;
    }
}

fn ascii_score(buf: &[u8]) -> f64 {
    buf.iter().map(|&b| {
        if b < 128 {
            ASCII_FREQ[b as usize]
        } else {
            0.0 // non-ASCII gets 0
        }
    }).sum()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // make sure we clean newlines and whitespaces, the decoder expects it this way
    let data = fs::read_to_string("6.txt")?
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>();
    let mut out_bytes: [u8; BYTE_BUFF_SIZE] = [0; BYTE_BUFF_SIZE];

    let lhs: &str = "this is a test";
    let rhs: &str = "wokka wokka!!!";
    let hamming_dist_test = hamming_distance(&lhs.as_bytes(), &rhs.as_bytes());
    println!("Hamming distance sanity check: {}", hamming_dist_test);

    let out_bytes_size = decode_base64(&data, &mut out_bytes);

    let mut candidates: [(f64, usize); MAX_KEY_SIZE-1] = [(f64::INFINITY, 0); MAX_KEY_SIZE-1];
    for (i, k) in (2..=MAX_KEY_SIZE).enumerate() {
        if let Some(score) = norm_hd_for_k(&out_bytes, k, 12) {
            candidates[i] = (score, k);
            println!("k={:2} score={:.5}", k, score);
        }
    }

    let mut best_plain_score = f64::NEG_INFINITY;
    let mut best_k: usize = 0;
    let mut best_key = [0u8; MAX_KEY_SIZE];    
    let mut best_scored_plain_text = vec![0u8; out_bytes_size];
    let mut have_best_scored_plain_text = false;
    
    let rows_max = (out_bytes_size + 2 - 1) / 2;
    let mut col_buf = vec![0u8; rows_max];
    let mut out_buf = vec![0u8; rows_max];
    let mut scratch_plain_text = vec![0u8; out_bytes_size];
    
    // sort the best scoring candidates on top and then top 5 candidates
    candidates.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal));
    for &(dist, k) in candidates.iter().take(5) {
        if !dist.is_finite() || k == 0 { continue; }

        let mut key_bytes = Vec::with_capacity(k);

        for col in 0..k {
            // Gather this column into col_buf
            let mut len = 0;
            for i in (col..out_bytes_size).step_by(k) {
                col_buf[len] = out_bytes[i];
                len += 1;
            }
            let col_slice = &col_buf[..len];

            // Brute-force best single-byte key for this column
            let mut best_col_score = f64::NEG_INFINITY;
            let mut best_col_key = 0u8;

            for key in 0u8..=255 {
                xor_buff_with_single_char(col_slice, key, &mut out_buf[..len]);
                let s = ascii_score(&out_buf[..len]);
                if s > best_col_score {
                    best_col_score = s;
                    best_col_key = key;
                }
            }

            key_bytes.push(best_col_key);
        }

        // decrypt full text with this key and check how its ASCII scoring compares
        xor_with_repeating_key(&out_bytes, &key_bytes[..k], &mut scratch_plain_text);

        let s_full = ascii_score(&scratch_plain_text);
        if s_full > best_plain_score {
            best_plain_score = s_full;
            best_k = k;
            best_key[..k].copy_from_slice(&key_bytes[..k]);
            std::mem::swap(&mut best_scored_plain_text, &mut scratch_plain_text);
            have_best_scored_plain_text = true;
        }
    }

    // Final decode with the best key we could find
    if have_best_scored_plain_text {
        println!("Chosen key size: {}", best_k);
        println!("Key bytes: {:?}", &best_key[..best_k]);
        println!("Key: {}", String::from_utf8_lossy(&best_key[..best_k]));
        println!("Plaintext:\n{}", String::from_utf8_lossy(&best_scored_plain_text));
    }
        
    Ok(())
}
