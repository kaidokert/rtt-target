fn initialize() {
    rtt_target::rtt_init! { up: { 0: { size: 16 } } };
}

#[test]
#[should_panic(expected = "rtt_init! must not be called multiple times")]
fn legacy_macro_still_panics_on_duplicate_init() {
    initialize();
    initialize();
}
