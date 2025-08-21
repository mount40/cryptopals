const BASE64_ALPHABET: [u8; 64] =
    *b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode_base64(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);

    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };

        let s0 = (b0 >> 2) & 0x3F;
        let s1 = ((b0 & 0x03) << 4) | (b1 >> 4);
        let s2 = ((b1 & 0x0F) << 2) | (b2 >> 6);
        let s3 = b2 & 0x3F;

        out.push(BASE64_ALPHABET[s0 as usize] as char);
        out.push(BASE64_ALPHABET[s1 as usize] as char);

        match chunk.len() {
            3 => {
                out.push(BASE64_ALPHABET[s2 as usize] as char);
                out.push(BASE64_ALPHABET[s3 as usize] as char);
            }
            2 => {
                out.push(BASE64_ALPHABET[s2 as usize] as char);
                out.push('=');
            }
            1 => {
                out.push('=');
                out.push('=');
            }
            _ => unreachable!(),
        }
    }

    out
}

fn main() {
    let hex_str: &str = "49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d";

    let encoded_str: String = encode_base64(&hex_str.as_bytes());
    println!("{}", encoded_str);
}
