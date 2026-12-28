//! Parts that only macOS needs.
//!
//! A hot corner can open the overview of the windows (App Expose) when the pointer goes to the red button in full screen.
//! macOS does not change the space while this overview is open. If the game ends at that time, its last picture stays on
//! the display until the player closes the overview, and the game looks frozen. So the window must leave full screen before the game ends.

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSAlert, NSApplication, NSMenuItem, NSWindowDidExitFullScreenNotification};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSString, ns_string};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static EXIT_COUNT: AtomicU32 = AtomicU32::new(0);
static WANTS_QUIT: AtomicBool = AtomicBool::new(false);

define_class!(
    /// Gets the Quit command from the menu.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    struct Quitter;

    impl Quitter {
        #[unsafe(method(quitGame:))]
        fn quit_game(&self, _: Option<&AnyObject>) { WANTS_QUIT.store(true, Ordering::Relaxed); }
    }
);

/// Did the player select Quit?
pub fn wants_quit() -> bool { WANTS_QUIT.load(Ordering::Relaxed) }

/// How many times a window left full screen. The number changes at the end of the animation.
pub fn full_screen_exits() -> u32 { EXIT_COUNT.load(Ordering::Relaxed) }

fn quit_item() -> Option<Retained<NSMenuItem>> {
    let menu = NSApplication::sharedApplication(MainThreadMarker::new()?).mainMenu()?;
    let items = (0..menu.numberOfItems()).filter_map(|i| menu.itemAtIndex(i)?.submenu()).flat_map(|m| (0..m.numberOfItems()).filter_map(move |i| m.itemAtIndex(i)));
    items.into_iter().find(|item| item.keyEquivalent().to_string() == "q")
}

/// Counts the exits from full screen, and sends Command-Q to the game. Without this change, Command-Q ends the program immediately.
pub fn prepare() {
    let count = RcBlock::new(|_: NonNull<NSNotification>| { EXIT_COUNT.fetch_add(1, Ordering::Relaxed); });
    // The observer stays until the program ends.
    std::mem::forget(unsafe { NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(Some(NSWindowDidExitFullScreenNotification), None, None, &count) });
    let (Some(item), Some(main)) = (quit_item(), MainThreadMarker::new()) else { return };
    let quitter: Retained<Quitter> = unsafe { msg_send![Quitter::alloc(main), init] };
    unsafe {
        item.setTarget(Some(&quitter));
        item.setAction(Some(sel!(quitGame:)));
    }
    // The menu item does not keep its target.
    std::mem::forget(quitter);
}

/// The self-test uses the menu item in the same way as the player. The old way ends the program immediately.
pub fn quit(is_old_way: bool) {
    let (Some(item), Some(main)) = (quit_item(), MainThreadMarker::new()) else { return };
    if is_old_way {
        let app = NSApplication::sharedApplication(main);
        let _: () = unsafe { msg_send![&*app, performSelector: sel!(terminate:), withObject: None::<&AnyObject>, afterDelay: 0.1f64] };
    } else if let Some(menu) = unsafe { item.menu() } { menu.performActionForItemAtIndex(menu.indexOfItem(&item)); }
}

/// The self-test uses the green button or the red button of the window in the same way as the player.
pub fn push(is_green: bool) {
    let Some(main) = MainThreadMarker::new() else { return };
    // The reaction starts later, because the window library permits only one event at a time.
    let action = if is_green { sel!(toggleFullScreen:) } else { sel!(performClose:) };
    for window in NSApplication::sharedApplication(main).windows() {
        let _: () = unsafe { msg_send![&*window, performSelector: action, withObject: None::<&AnyObject>, afterDelay: 0.1f64] };
    }
}

/// Shows a problem that stops the start of the game.
pub fn alert(text: &str) {
    if let Some(main) = MainThreadMarker::new() {
        let alert = NSAlert::new(main);
        alert.setMessageText(ns_string!("The game cannot start."));
        alert.setInformativeText(&NSString::from_str(text));
        alert.runModal();
    }
}

/// The library winit uses two private functions of macOS to blur the area behind a window. A new version of macOS can remove such functions.
/// The game does not blur this area. These empty functions take their place, so the program does not import the private ones.
#[unsafe(no_mangle)]
extern "C" fn CGSMainConnectionID() -> *mut std::ffi::c_void { std::ptr::null_mut() }

#[unsafe(no_mangle)]
extern "C" fn CGSSetWindowBackgroundBlurRadius(_: *mut std::ffi::c_void, _: isize, _: i64) -> i32 { 0 }
