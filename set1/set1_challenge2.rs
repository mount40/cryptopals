const BYTE_BUFF_SIZE: usize = 36 / 2;

// Assumes a.len() == b.len() == out.len() for simplicity
fn xor_buffs(a: &[u8], b: &[u8], out: &mut [u8]) {
    let buff_size = out.len();
    for i in 0..buff_size {
        out[i] = a[i] ^ b[i];
    }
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

fn main() {
    let hex_str1: &str = "1c0111001f010100061a024b53535009181c";
    let hex_str2: &str = "686974207468652062756c6c277320657965";
    let mut buff1: [u8; BYTE_BUFF_SIZE] =  [0; BYTE_BUFF_SIZE];
    let mut buff2: [u8; BYTE_BUFF_SIZE] =  [0; BYTE_BUFF_SIZE];
    let mut out_buff: [u8; BYTE_BUFF_SIZE] =  [0; BYTE_BUFF_SIZE];

    let buff1_size = hex_str_to_bin(hex_str1, &mut buff1[..]);
    println!("decoded {} bytes -> {:?}", buff1_size, &buff1[..buff1_size]);

    let buff2_size = hex_str_to_bin(hex_str2, &mut buff2[..]);
    println!("decoded {} bytes -> {:?}", buff2_size, &buff2[..buff2_size]);

    xor_buffs(&buff1[..], &buff2[..], &mut out_buff[..]);
    println!("XOR of buffers -> {:?}", &out_buff[..BYTE_BUFF_SIZE]);

    let out_hex_str: String = out_buff.iter()
        .map(|b| format!("{:02x}", b))
        .collect();
    println!("Encoded XOR result -> {}", out_hex_str);
}
