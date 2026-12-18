//! Notification-area ("tray") icon: the "Keep running in the notification area" choice (BUILD_PLAN §11).
//! Adapted from Silverazo's `tray.rs`.
//!
//! With the choice on, closing the window only hides it. Colorazo keeps running, so the Ctrl+Alt+C hotkey
//! answers at once, and after Apply/Cancel in linked mode the window goes back to the tray. The icon's
//! menu shows the window, fetches the current PhotoCraft image or quits; a left click shows the window.
//!
//! A window hidden with Win32 gets no paint events, so egui's `update` does not run while it is hidden.
//! Everything that must wake Colorazo (tray menu, hotkey, second launch) therefore calls [`reveal`] first,
//! from whatever thread it runs on.

#[cfg(windows)]
pub use imp::{create, hide, reveal, set_window, Tray};

#[cfg(not(windows))]
pub use stub::{create, hide, reveal, set_window, Tray};

/// The Colorazo mark, `size`×`size` RGBA: a colour wheel (hue around the centre, white in the middle)
/// with a light grey rim. Used for the tray icon and the window icon.
pub fn icon_rgba(size: u32) -> Vec<u8> {
    let mut px = Vec::with_capacity((size * size * 4) as usize);
    let c = size as f32 / 2.0;
    let r = c - 0.5;
    let rim = (size as f32 / 14.0).max(1.5);
    for y in 0..size {
        for x in 0..size {
            let (dx, dy) = (x as f32 + 0.5 - c, y as f32 + 0.5 - c);
            let d = (dx * dx + dy * dy).sqrt();
            let cover = (r - d + 0.5).clamp(0.0, 1.0);
            let rgb = if d > r - rim {
                [200u8, 200, 205]
            } else {
                let hue = (dy.atan2(dx).to_degrees() + 360.0) % 360.0;
                let sat = (d / (r - rim)).clamp(0.0, 1.0);
                hue_rgb(hue, sat)
            };
            px.extend_from_slice(&[rgb[0], rgb[1], rgb[2], (cover * 255.0).round() as u8]);
        }
    }
    px
}

/// A bright colour of hue `h` (degrees) mixed with white by `1 − sat`.
fn hue_rgb(h: f32, sat: f32) -> [u8; 3] {
    let f = |n: f32| {
        let k = (n + h / 60.0) % 6.0;
        1.0 - (k.min(4.0 - k).clamp(0.0, 1.0))
    };
    [f(5.0), f(3.0), f(1.0)].map(|v| ((1.0 - sat + sat * v) * 255.0).round() as u8)
}

#[cfg(windows)]
mod imp {
    use crate::i18n::tr;
    use crate::tasks::Msg;
    use crossbeam_channel::Sender;
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetForegroundWindow, ShowWindow, SW_HIDE, SW_SHOW,
    };

    static HWND: AtomicIsize = AtomicIsize::new(0);
    static HIDDEN: AtomicBool = AtomicBool::new(false);

    /// Remembers Colorazo's main window (from eframe's creation context).
    pub fn set_window(hwnd: isize) {
        HWND.store(hwnd, Ordering::SeqCst);
    }

    /// Hides the window (it stays running in the tray).
    pub fn hide() {
        let h = HWND.load(Ordering::SeqCst);
        if h != 0 {
            HIDDEN.store(true, Ordering::SeqCst);
            // SAFETY: plain Win32 call on our own top-level window handle.
            unsafe {
                ShowWindow(h as _, SW_HIDE);
            }
        }
    }

    /// Shows the window again if [`hide`] hid it. Safe to call from any thread, and when not hidden.
    pub fn reveal() {
        let h = HWND.load(Ordering::SeqCst);
        if h != 0 && HIDDEN.swap(false, Ordering::SeqCst) {
            // SAFETY: plain Win32 calls on our own top-level window handle.
            unsafe {
                ShowWindow(h as _, SW_SHOW);
                SetForegroundWindow(h as _);
            }
        }
    }

    const SHOW: &str = "colorazo.show";
    const FETCH: &str = "colorazo.fetch";
    const QUIT: &str = "colorazo.quit";

    /// The tray icon; removed from the notification area when dropped.
    pub struct Tray {
        _icon: tray_icon::TrayIcon,
    }

    impl Drop for Tray {
        fn drop(&mut self) {
            MenuEvent::set_event_handler(None::<fn(MenuEvent)>);
            TrayIconEvent::set_event_handler(None::<fn(TrayIconEvent)>);
            reveal();
        }
    }

    /// Adds the icon. Its menu sends [`Msg::Show`], [`Msg::FetchRequested`] or [`Msg::Quit`]; `wake`
    /// repaints the UI.
    pub fn create(
        tx: Sender<Msg>,
        wake: impl Fn() + Send + Sync + Clone + 'static,
    ) -> anyhow::Result<Tray> {
        let menu = Menu::new();
        menu.append(&MenuItem::with_id(SHOW, tr("tray.show"), true, None))?;
        menu.append(&MenuItem::with_id(
            FETCH,
            format!("{}\tCtrl+Alt+C", tr("tray.fetch")),
            true,
            None,
        ))?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&MenuItem::with_id(QUIT, tr("tray.quit"), true, None))?;

        let (tx2, wake2) = (tx.clone(), wake.clone());
        MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
            let msg = match e.id.0.as_str() {
                SHOW => Msg::Show,
                FETCH => Msg::FetchRequested,
                QUIT => Msg::Quit,
                _ => return,
            };
            reveal();
            let _ = tx.send(msg);
            wake();
        }));
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                reveal();
                let _ = tx2.send(Msg::Show);
                wake2();
            }
        }));

        let icon = tray_icon::Icon::from_rgba(super::icon_rgba(32), 32, 32)?;
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip("Colorazo")
            .with_icon(icon)
            .build()?;
        Ok(Tray { _icon: icon })
    }
}

#[cfg(not(windows))]
mod stub {
    use crate::tasks::Msg;
    use crossbeam_channel::Sender;

    pub struct Tray;
    pub fn set_window(_hwnd: isize) {}
    pub fn hide() {}
    pub fn reveal() {}
    pub fn create(
        _tx: Sender<Msg>,
        _wake: impl Fn() + Send + Sync + Clone + 'static,
    ) -> anyhow::Result<Tray> {
        anyhow::bail!("the notification-area icon is only available on Windows for now")
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn icon_is_a_colour_wheel() {
        let s = 32;
        let px = super::icon_rgba(s);
        assert_eq!(px.len(), (s * s * 4) as usize);
        let at = |x: u32, y: u32| &px[((y * s + x) * 4) as usize..][..4];
        assert_eq!(at(0, 0)[3], 0, "corner transparent");
        assert_eq!(at(16, 16)[3], 255);
        assert!(
            at(16, 16)[..3].iter().all(|&v| v > 200),
            "near white in the middle"
        );
        // Right of the centre is red (hue 0), left cyan (hue 180).
        let (red, cyan) = (at(26, 16), at(6, 16));
        assert!(red[0] > 200 && red[2] < 120, "{red:?}");
        assert!(cyan[0] < 120 && cyan[2] > 200, "{cyan:?}");
    }
}
