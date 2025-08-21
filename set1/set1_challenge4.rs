use std::fs;

macro_rules! KiB {
    ($x:expr) => {
        $x * 1024
    };
}

const BYTE_BUFF_SIZE: usize = KiB!(20); // 20 KiB
const MAX_LINE_BYTES: usize = 30;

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

fn xor_buff_with_single_char(buff: &[u8], key: u8, out: &mut [u8]) {
    assert!(buff.len() <= out.len());
    let buff_size = buff.len();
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

fn hex_val(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => panic!("Invalid hex digit"),
    }
}

fn hex_str_to_bin(hex_str: &str, byte_buff: &mut [u8]) -> usize {
    let bytes_in = hex_str.as_bytes();
    let byte_buff_size: usize = bytes_in.len() / 2;

    for i in 0..byte_buff_size {
        let high1 = hex_val(bytes_in[2 * i]);
        let low1  = hex_val(bytes_in[2 * i + 1]);
        byte_buff[i] = (high1 << 4) | low1;
    }
    
    return byte_buff_size;
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data = fs::read_to_string("4.txt")?;
    let mut bytes: Box<[u8]> = vec![0u8; BYTE_BUFF_SIZE].into_boxed_slice();
    // scratch buffer, to hold XOR-ed lines
    let mut xored_line_buff: [u8; MAX_LINE_BYTES] = [0; MAX_LINE_BYTES];
    let mut idx : usize = 0;
    let mut max_sum_of_freq: f64 = 0.0;
    let mut char_key: u8 = 0;
    let mut row_idx = 0;
    let mut row_str = String::new();
    
    for (i, line) in data.lines().enumerate() {
        let line_size = line.len() / 2;

        if idx + line_size > bytes.len() {
            eprintln!("Line {i} too long ({line_size} bytes) for buffer (idx={idx})");
            break;
        }
        
        let written = hex_str_to_bin(line, &mut bytes[idx .. idx + line_size]);

        let decoded_buff: &[u8] = &bytes[idx .. idx + line_size];
        let decoded_buff_size: usize = written;
        for key in 0u8..=127 {
            xor_buff_with_single_char(&decoded_buff[..decoded_buff_size], key, &mut xored_line_buff);
            let local_sum_freq = ascii_score(&xored_line_buff);
            if local_sum_freq > max_sum_of_freq {
                row_idx = i;
                char_key = key;
                max_sum_of_freq = local_sum_freq;
                row_str = String::from_utf8_lossy(&xored_line_buff).into_owned();
                println!("Considering row {}, encrypted with key {}, sum of freqs {}", row_idx, key, local_sum_freq);
            }
        }


        idx += written;
    }

    println!("");
    println!("Solution: row index: {}, Max sum of letter frequencies: {}, key used {}", row_idx, max_sum_of_freq, char_key);
    println!("Decrypted message: {}", row_str);
    Ok(())
}
