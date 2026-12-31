//! A confirmation belongs to one selected row in one owned-car sheet.
//! Snapshots share only that selection's render acknowledgement.
use super::{GtAuto, Outcome};
use std::sync::atomic::Ordering::{Acquire, Release};

impl GtAuto {
    pub(super) fn toggle_fitted(&mut self) {
        let stock = self
            .wheel_shown()
            .is_some_and(|w| self.installed(w.id) && w.id != 0);
        self.open_wheels();
        if stock {
            self.select_wheel(0);
        }
    }
    pub(super) fn reset_order(&mut self) {
        self.browser.presented = Default::default();
        self.browser.confirming = false;
        self.browser.notice.clear();
    }
    pub(crate) fn displayed(&self, ok: bool) {
        if let Some(w) = self.wheel_shown() {
            self.browser
                .presented
                .store(ok && (w.id == 0 || draw::rims::shown(w.id)), Release)
        }
    }
    pub fn order_matches(&self, token: u32, profile: [u8; 16], uid: u64, body: &str) -> bool {
        self.browser.presented.load(Acquire)
            && self.wheel_shown().is_some_and(|w| w.id == token)
            && self.model.owner == (profile, uid)
            && self.model.car_id == body
    }
    pub fn order_result(&mut self, message: String) {
        self.browser.confirming = false;
        self.browser.notice = message;
    }
    pub(super) fn installed(&self, n: u32) -> bool {
        if self.model.unresolved {
            return false;
        }
        let Some(on) = self.model.wheel else {
            return n == 0;
        };
        if on >= draw::rims::FIRST {
            return on == n;
        }
        n != 0
            && draw::rims::entry(n)
                .is_some_and(|e| e.kind == "Picture" && draw::wheels::code_of(&e.code) == Some(on))
    }
    fn refuse(&self, n: u32) -> Option<&'static str> {
        if self.installed(n) {
            return Some("Installed");
        }
        if n != 0 && self.model.credits < self.model.wheel_price {
            return Some("Not enough credits");
        }
        if n != 0
            && self.model.native_shop
            && let Some(e) = draw::rims::entry(n)
            && e.kind == "Picture"
            && !self.model.wheels.iter().any(|w| w.key == e.code)
        {
            return Some("Preview only. GT2 does not sell this row.");
        }
        if !self.browser.presented.load(Acquire) {
            return Some("Waiting for a valid preview");
        }
        None
    }
    pub(super) fn order_note(&self, n: u32) -> String {
        if !self.browser.notice.is_empty() {
            return self.browser.notice.clone();
        }
        if self.browser.waiting {
            return "Reading wheels...".into();
        }
        if self.browser.typing {
            return "Enter to finish searching".into();
        }
        if let Some(e) = draw::rims::status(n) {
            return e;
        }
        if self.model.unresolved && n == 0 && !self.browser.confirming {
            return "Source missing. Enter to remove.".into();
        }
        if let Some(s) = self.refuse(n) {
            return s.into();
        }
        if n == 0 {
            return if self.browser.confirming {
                "Enter: restore free   Esc: cancel"
            } else {
                "Enter: restore factory wheels free"
            }
            .into();
        }
        if self.browser.confirming {
            format!("Enter: pay {} Cr.   Esc: cancel", self.model.wheel_price)
        } else {
            format!("Enter: buy and fit   {} Cr.", self.model.wheel_price)
        }
    }
    pub(super) fn order_action(&mut self) -> Outcome {
        if self.browser.typing {
            self.browser.typing = false;
            return Outcome::Stay;
        }
        let Some(n) = self.wheel_shown().map(|w| w.id) else {
            return Outcome::Stay;
        };
        self.browser.notice.clear();
        if self.refuse(n).is_some() {
            return Outcome::Stay;
        }
        if !self.browser.confirming {
            self.browser.confirming = true;
            return Outcome::Stay;
        }
        self.browser.confirming = false;
        Outcome::Wheel(n)
    }
}
