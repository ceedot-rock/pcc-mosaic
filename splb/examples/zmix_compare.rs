//! Compare both ZMX1 versions without the router or no-expansion fallback.
use splb::zmix::{decode, encode_always, encode_dual_always};
use std::{env, fs, time::Instant};

fn main() {
    println!("file,raw,v1,v2,v1_enc_us,v1_dec_us,v2_enc_us,v2_dec_us,verified");
    for path in env::args().skip(1) {
        let data = fs::read(&path).expect("read input");
        let run = |encode: fn(&[u8]) -> Vec<u8>| {
            let t = Instant::now();
            let packed = encode(&data);
            let enc = t.elapsed().as_micros();
            let t = Instant::now();
            let decoded = decode(&packed).expect("decode");
            let dec = t.elapsed().as_micros();
            assert!(decoded == data, "mismatch: {path}");
            (packed.len(), enc, dec)
        };
        let (a, ae, ad) = run(encode_always);
        let (b, be, bd) = run(encode_dual_always);
        println!(
            "{path:?},{},{a},{b},{ae},{ad},{be},{bd},DECODE_OK",
            data.len()
        );
    }
}
