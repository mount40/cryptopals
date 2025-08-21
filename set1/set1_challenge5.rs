const BYTE_BUFF_SIZE: usize = 74;

fn main() {
    let plaintext: &str = "Burning 'em, if you ain't quick and nimble\nI go crazy when I hear a cymbal";
    let key: &str = "ICE";
    let mut out_buff: [u8; BYTE_BUFF_SIZE] =  [0; BYTE_BUFF_SIZE];

    let plaintext_bytes = plaintext.as_bytes();
    let key_bytes = key.as_bytes();
    let mut key_bytes_idx: usize = 0;

    for i in 0..plaintext_bytes.len() {
        out_buff[i] = plaintext_bytes[i] ^ key_bytes[key_bytes_idx];
        key_bytes_idx += 1;

        if key_bytes_idx == key_bytes.len() { key_bytes_idx = 0; } 
    }

    for b in &out_buff[..plaintext_bytes.len()] {
        print!("{:02x}", b);
    }
    println!();
}
