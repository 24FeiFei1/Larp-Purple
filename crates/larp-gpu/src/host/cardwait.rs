use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::Graphics::Direct3D12::ID3D12Fence;
use windows::Win32::Graphics::Dxgi::DXGI_ERROR_DEVICE_REMOVED;
use windows::Win32::System::Threading::WaitForSingleObject;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Off,
    Report,
    Watchdog,
}

fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(
        || match std::env::var("LARP_CARD_WAIT").as_deref().map(str::trim) {
            Ok("0" | "off") => Mode::Off,
            Ok("report") => Mode::Report,
            _ => Mode::Watchdog,
        },
    )
}

fn bound() -> Option<Duration> {
    static SECONDS: OnceLock<u64> = OnceLock::new();
    let seconds = *SECONDS.get_or_init(|| {
        std::env::var("LARP_CARD_WAIT_BOUND_S")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(30)
    });
    (seconds != 0).then(|| Duration::from_secs(seconds))
}

// An event is only a wake-up. Removal can wake all waiters, and a
// previously signalled event must never authorize reuse of a live list.
fn completed(done: u64, target: u64) -> windows::core::Result<bool> {
    match done {
        u64::MAX => Err(DXGI_ERROR_DEVICE_REMOVED.into()),
        value => Ok(value >= target),
    }
}

/// The caller owns an auto-reset event and keeps the submitted resources
/// alive through this wait. If event registration fails, poll the same
/// fence under the same watchdog instead of dropping in-flight resources.
pub(super) fn wait(
    fence: &ID3D12Fence, target: u64, event: HANDLE, what: &str, on_slow: impl FnOnce(),
) {
    // SAFETY: the fence and event remain live until completion.
    let registration = unsafe { fence.SetEventOnCompletion(target, event) };
    wait_registered(fence, target, event, what, on_slow, registration);
}

fn wait_registered(
    fence: &ID3D12Fence, target: u64, event: HANDLE, what: &str, on_slow: impl FnOnce(),
    registration: windows::core::Result<()>,
) {
    let _noted = crate::stall::doing(crate::stall::Doing::CardWait, target);
    let mode = mode();
    let start = Instant::now();
    let bound = (mode == Mode::Watchdog).then(bound).flatten();
    let mut on_slow = Some(on_slow);
    let registered = match registration {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!(what, target, error = %e, "cannot register GPU event, polling fence");
            false
        }
    };
    loop {
        let woke = if registered {
            // SAFETY: this event is exclusive to the current wait.
            match unsafe { WaitForSingleObject(event, 1000) } {
                WAIT_OBJECT_0 => true,
                WAIT_TIMEOUT => false,
                result => {
                    let error = std::io::Error::last_os_error();
                    super::fail(format_args!("card wait for {what} failed ({:#x}, {error})", result.0));
                }
            }
        } else {
            true
        };
        // Consume the auto-reset event before returning, even if a signal
        // races the timeout. Never leave it for the next use.
        // SAFETY: plain query on the live fence.
        match completed(unsafe { fence.GetCompletedValue() }, target) {
            Ok(true) if woke => break,
            Err(e) => super::fail(format_args!("device removed waiting for {what} at {target} ({e})")),
            _ => {}
        }
        if !registered {
            std::thread::sleep(Duration::from_millis(1));
        }
        // SAFETY: a plain query on the live device.
        if let Some(host) = super::made_host()
            && unsafe { host.device.GetDeviceRemovedReason() }.is_err()
        {
            super::fail(format_args!(
                "host GPU device removed while waiting for {what}"
            ));
        }
        let elapsed = start.elapsed();
        if bound.is_some_and(|bound| elapsed >= bound) {
            let context = format!(
                "card wait for {what} exceeded LARP_CARD_WAIT_BOUND_S after {} s, submissions started {}, finished {}",
                elapsed.as_secs(),
                super::started(),
                super::finished(),
            );
            crate::stall::say(&context);
            super::fail(format_args!("{context}"));
        }
        if mode != Mode::Off && elapsed >= Duration::from_secs(5)
            && let Some(on_slow) = on_slow.take()
        {
            on_slow();
        }
    }
    let elapsed = start.elapsed();
    if mode != Mode::Off && elapsed >= Duration::from_secs(1) {
        tracing::warn!(what, ms = elapsed.as_millis() as u64, "card wait ended");
    }
}

#[test]
fn wake_requires_real_completion_before_reuse() {
    assert!(!completed(6, 7).unwrap());
    assert!(completed(7, 7).unwrap());
    assert!(completed(8, 7).unwrap());
    assert_eq!(completed(u64::MAX, 7).unwrap_err().code(), DXGI_ERROR_DEVICE_REMOVED);
}

#[test]
#[ignore = "requires D3D12"]
fn stale_event_and_failed_registration_wait_for_the_actual_fence() {
    use windows::Win32::Foundation::{CloseHandle, E_OUTOFMEMORY};
    use windows::Win32::Graphics::Direct3D12::D3D12_FENCE_FLAG_NONE;
    use windows::Win32::System::Threading::CreateEventW;

    let host = super::host().expect("D3D12 host");
    // SAFETY: private CPU-signalled fence and initially signalled auto-reset event.
    let fence: ID3D12Fence = unsafe { host.device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.unwrap();
    let event = unsafe { CreateEventW(None, false, true, None) }.unwrap();
    for target in [1, 2] {
        let signal = fence.clone();
        let worker = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            unsafe { signal.Signal(target) }.unwrap();
        });
        if target == 1 {
            wait(&fence, target, event, "stale wake", || {});
        } else {
            wait_registered(&fence, target, event, "no event", || {}, Err(E_OUTOFMEMORY.into()));
        }
        assert_eq!(unsafe { fence.GetCompletedValue() }, target);
        worker.join().unwrap();
    }
    unsafe { CloseHandle(event) }.unwrap();
}
