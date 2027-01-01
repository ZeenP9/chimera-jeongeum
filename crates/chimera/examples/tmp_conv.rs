use chimera::phonetics::{english::EnglishG2P, jeongeum_text::convert, mandarin::MandarinLexicon};
use std::io::{BufRead, Read};
fn main() {
    let gz = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut t = String::new();
    flate2::read::GzDecoder::new(&gz[..]).read_to_string(&mut t).unwrap();
    let en = EnglishG2P::default();
    let mut zh = MandarinLexicon::new();
    zh.japanese.load(&t);
    for l in std::io::stdin().lock().lines() {
        let l = l.unwrap();
        let w = l.split('\t').next().unwrap();
        println!("{l}\t{}\t{}", convert(w, &en, &zh, 4, 1), convert(w, &en, &zh, 0, 1));
    }
}
