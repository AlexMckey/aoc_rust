//! Compile-fail cases for `#[derive(Parse)]` (Scala `AocParseLayer1Test`).

#[test]
fn ui() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}
