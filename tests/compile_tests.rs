#[test]
fn compile_pass() {
    let t = trybuild::TestCases::new();
    t.pass("tests/run-pass/*.rs");
}

#[test]
fn compile_fail() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/compile-fail/*.rs");
}
