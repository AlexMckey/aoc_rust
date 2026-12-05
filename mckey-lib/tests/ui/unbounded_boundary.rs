use mckey_lib::parse::{Parse, Word};

#[derive(Parse)]
#[format("{left}{right}")]
struct Pair {
    left: Word,
    right: Word,
}

fn main() {}
