use mckey_lib::parse::Parse;

#[derive(Parse)]
#[format("{xs:''}")]
struct EmptyQuoted {
    xs: Vec<i32>,
}

fn main() {}
