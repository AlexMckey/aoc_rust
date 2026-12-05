use mckey_lib::parse::{Parse, Word};

#[derive(Parse)]
#[format("{text}~:{n}")]
struct Soft {
    text: Word,
    n: i32,
}

fn main() {}
