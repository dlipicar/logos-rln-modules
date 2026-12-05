//! `_destroy` while the provisioning pass waits for funds (DECISIONS G554): it does not wait for
//! the pass, which ends by itself within one 5 s step and reaches nothing after the stop.

mod support;
use std::time::{Duration, Instant};
use support::*;

#[test]
fn a_waiting_pass_does_not_outlive_its_step() {
    let m = Module::start(true, Some(registry()));
    m.until_unfunded();
    #[cfg(any(target_os = "linux", target_os = "android"))]
    assert_eq!(threads_named("rln-warm"), 1);

    let (took, left, _) = m.destroy();
    let destroyed = Instant::now();
    assert!(took < Duration::from_secs(2), "{took:?}");
    assert_eq!(left, 0);

    say("get_native_balance", balance("1000000000000"));
    let (reached, published) = (calls(""), events().len());
    #[cfg(any(target_os = "linux", target_os = "android"))]
    until("the pass's thread ends", 7, || threads_named("rln-warm") == 0);
    std::thread::sleep(Duration::from_secs(7).saturating_sub(destroyed.elapsed()));
    assert_eq!((calls(""), events().len()), (reached, published));
}
