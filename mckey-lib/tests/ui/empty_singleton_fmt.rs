use mckey_lib::parse::Parse;

#[derive(Parse)]
enum E {
    #[format("")]
    Empty,
}

fn main() {}
