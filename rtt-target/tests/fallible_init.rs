use rtt_target::{rtt_init_try, RttInitError, UpChannel};

fn initialize() -> Result<UpChannel, RttInitError> {
    let channels = rtt_init_try! {
        up: { 0: { size: 16, name: "test" } }
        down: { 0: { size: 8 } }
        reuse_if_initialized: true
    }?;
    Ok(channels.up.0)
}

#[test]
fn duplicate_init_preserves_the_original_channel() {
    let mut channel = initialize().unwrap();
    assert_eq!(channel.write(b"abc"), 3);
    assert!(matches!(
        initialize(),
        Err(RttInitError::AlreadyInitialized)
    ));
    assert!(!channel.is_empty());
    assert_eq!(channel.write(b"def"), 3);
}
