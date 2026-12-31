//! The test agent's viewport is the window the user sees, not the hidden
//! app host of window model v2: resizing the app's `<Window>` to a size a
//! hit test needs must make `viewport()` read that size, and a control in
//! the room the resize added must take the press. The host stays at its
//! smaller size throughout.

use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

use nsh_core::{element::desktop::window, geometry::Points, prelude::*};
use nsh_platform_macos::{
    self as platform,
    agent::MacNative,
    objc2::{MainThreadMarker, MainThreadOnly},
    objc2_app_kit::{NSApplication, NSBackingStoreType, NSEventMask, NSWindow, NSWindowStyleMask},
    objc2_foundation::{NSDate, NSPoint, NSRect, NSRunLoop, NSSize, NSString},
};
use nsh_testing::agent::Native;

static CLICKS: AtomicUsize = AtomicUsize::new(0);

#[component]
fn Windowed() -> impl IntoElement {
    window()
        .id("main")
        .title("NSH agent viewport")
        .default_size(size(px(1200.0), px(800.0)))
        .content(|| {
            view().size_full().child(
                view()
                    .absolute()
                    .left(px(0.0))
                    .top(px(795.0))
                    .w(px(122.0))
                    .h(px(28.0))
                    .test_id("bottom-control")
                    .on_press(|| {
                        CLICKS.fetch_add(1, Ordering::SeqCst);
                    }),
            )
        })
}

fn pump(ms: u64) {
    let mtm = MainThreadMarker::new().expect("the checks run on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    let deadline = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < deadline {
        if let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
            NSEventMask::Any,
            Some(&NSDate::dateWithTimeIntervalSinceNow(0.005)),
            // SAFETY: AppKit's immutable default run-loop mode.
            unsafe { objc2_foundation::NSDefaultRunLoopMode },
            true,
        ) {
            app.sendEvent(&event);
        }
        app.updateWindows();
        NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.001));
    }
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "{what} never happened");
        pump(10);
    }
}

pub(super) fn run() {
    let mtm = MainThreadMarker::new().expect("the checks run on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.finishLaunching();
    CLICKS.store(0, Ordering::SeqCst);

    // SAFETY: The hidden host window is created on the process main thread.
    let host_window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::new(NSPoint::new(100.0, 100.0), NSSize::new(1200.0, 800.0)),
            NSWindowStyleMask::Titled,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    // SAFETY: This scope retains the window until after it closes.
    unsafe { host_window.setReleasedWhenClosed(false) };
    host_window.setTitle(&NSString::from_str("NSH hidden host"));
    let host = platform::AppView::new(mtm, platform::AppOptions::default());
    host_window.setContentView(Some(&host.view()));
    let key = host.surface_handle().key();
    host.load(platform::App::Rust(platform::Root::of::<Windowed>()));
    until("the app <Window> showing", || {
        app.windows()
            .iter()
            .any(|w| w.title().to_string() == "NSH agent viewport" && w.isVisible())
    });

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let agent = MacNative::new(key);
        // The simple app mounts its one window within a few dense node ids;
        // an invalid id leaves the target unchanged, so find the open one.
        let target = (2..64).find(|id| agent.target_window(*id).is_ok());
        let result = target
            .ok_or_else(|| "no app window target".to_owned())
            .and_then(|_| {
                agent.resize(Points(1440.0), Points(900.0))?;
                std::thread::sleep(Duration::from_millis(500));
                let viewport = agent.viewport();
                if point(px(61.0), px(809.0)).y < viewport.height {
                    agent.press(point(px(500.0), px(100.0)));
                    std::thread::sleep(Duration::from_millis(100));
                    agent.press(point(px(61.0), px(809.0)));
                }
                Ok((viewport.width.0, viewport.height.0))
            });
        tx.send(result).expect("send the agent result");
    });
    let deadline = Instant::now() + Duration::from_secs(10);
    let result = loop {
        if let Ok(result) = rx.try_recv() {
            break result;
        }
        assert!(Instant::now() < deadline, "the agent never answered");
        pump(10);
    };
    let (width, height) = result.expect("the app window resizes");
    assert_eq!(
        (width, height),
        (1440.0, 900.0),
        "the agent viewport must be the resized app window, not the hidden host"
    );
    until("the press at y=809 reaching the control", || {
        CLICKS.load(Ordering::SeqCst) == 1
    });

    host.stop();
    host_window.close();
}
