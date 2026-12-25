use core::cell::Cell;
use core::fmt::{self, Display};
use rtt_target::{
    rprint, rtt_init, set_print_channel, try_set_print_channel, with_terminal_channel,
};

struct Nested;

impl Display for Nested {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        rprint!("nested");
        f.write_str("outer")
    }
}

#[test]
fn nested_logging_skips_the_busy_terminal_and_allows_retry() {
    with_terminal_channel(|_| panic!("no channel installed yet"));
    let channels = rtt_init! { up: { 0: { size: 64 } 1: { size: 64 } } };
    set_print_channel(channels.up.0);
    let spare = Cell::new(Some(channels.up.1));
    rprint!("{}", Nested);
    let called = Cell::new(false);
    with_terminal_channel(|term| {
        called.set(true);
        assert!(!term.is_empty());
        with_terminal_channel(|_| panic!("terminal already borrowed"));
        spare.set(try_set_print_channel(spare.take().unwrap()).err());
    });
    assert!(called.get());
    assert!(try_set_print_channel(spare.take().unwrap()).is_ok());
    with_terminal_channel(|term| assert!(term.is_empty()));
}
