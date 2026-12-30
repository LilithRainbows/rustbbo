use proto::messages::{CLICK_DEFAULT, CLICK_FURNI_PASS_THROUGH, CLICK_USER_PASS_THROUGH, CLICK_USER_WALK_BEHIND, WiredClickSettings};

use crate::engine::pick::Target;

const HIDE_DELAY_MS: f64 = 3000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    Changed,
    Switchable,
    Ignored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reaction {
    pub dismiss: bool,
    pub notice: Option<Notice>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    Write,
    None,
}

#[derive(Debug, Clone, Default)]
pub struct WiredClicks {
    settings: WiredClickSettings,
    walk_behind_users: bool,
    ignored: bool,
    hide_at: Option<f64>,
}

impl WiredClicks {
    fn is_active(&self) -> bool {
        self.settings.user_option != CLICK_DEFAULT || self.settings.furni_option != CLICK_DEFAULT
    }

    pub fn clickable(&self, target: Target) -> bool {
        self.ignored
            || match target {
                Target::Unit(_) => self.walk_behind_users || self.settings.user_option != CLICK_USER_PASS_THROUGH,
                Target::Furni(_) | Target::WallItem(_) => self.settings.furni_option != CLICK_FURNI_PASS_THROUGH,
            }
    }

    pub fn walks_behind_users(&self) -> bool {
        self.walk_behind_users || (!self.ignored && self.settings.user_option == CLICK_USER_WALK_BEHIND)
    }

    pub fn set_walk_behind_users(&mut self, is_on: bool) {
        self.walk_behind_users = is_on;
    }

    pub fn receive(&mut self, settings: WiredClickSettings, permission: Permission, now_ms: f64) -> Reaction {
        let dismiss = self.ignored && permission == Permission::None;
        if dismiss {
            self.ignored = false;
        } else if self.settings == settings {
            return Reaction::default();
        }
        self.settings = settings;
        let active = self.is_active();
        if !active {
            self.hide_at = Some(now_ms + HIDE_DELAY_MS);
        }
        let notice = match (active, self.ignored, permission) {
            (true, true, _) => Notice::Ignored,
            (true, false, Permission::Write) => Notice::Switchable,
            _ => Notice::Changed,
        };
        Reaction { dismiss, notice: Some(notice) }
    }

    pub fn ignore(&mut self, ignored: bool) {
        self.ignored = ignored;
    }

    pub fn hides(&mut self, now_ms: f64) -> bool {
        if self.hide_at.is_none_or(|at| now_ms < at) {
            return false;
        }
        self.hide_at = None;
        if self.is_active() {
            return false;
        }
        self.ignored = false;
        true
    }

    pub fn leave_room(&mut self) {
        let walk_behind_users = self.walk_behind_users;
        *self = Self { walk_behind_users, ..Self::default() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THROUGH: WiredClickSettings = WiredClickSettings { user_option: CLICK_USER_PASS_THROUGH, furni_option: CLICK_FURNI_PASS_THROUGH };
    const OFF: WiredClickSettings = WiredClickSettings { user_option: CLICK_DEFAULT, furni_option: CLICK_DEFAULT };
    const WALK_BEHIND: WiredClickSettings = WiredClickSettings { user_option: CLICK_USER_WALK_BEHIND, furni_option: CLICK_DEFAULT };
    const UNIT: Target = Target::Unit(1);

    fn shown(notice: Notice) -> Reaction {
        Reaction { dismiss: false, notice: Some(notice) }
    }

    #[test]
    fn each_option_lets_the_clicks_through_its_own_objects() {
        let mut c = WiredClicks::default();
        assert!(c.clickable(UNIT) && c.clickable(Target::Furni(1)) && c.clickable(Target::WallItem(1)));
        c.receive(WiredClickSettings { furni_option: CLICK_DEFAULT, ..THROUGH }, Permission::None, 0.0);
        assert!(!c.clickable(UNIT) && c.clickable(Target::Furni(1)));
        c.receive(WiredClickSettings { user_option: CLICK_DEFAULT, ..THROUGH }, Permission::None, 0.0);
        assert!(c.clickable(UNIT) && !c.clickable(Target::Furni(1)) && !c.clickable(Target::WallItem(1)));
        c.receive(WALK_BEHIND, Permission::None, 0.0);
        assert!(c.clickable(UNIT) && c.clickable(Target::Furni(1)));
    }

    #[test]
    fn walking_behind_the_users_ends_with_the_option_the_switch_or_the_room() {
        let mut c = WiredClicks::default();
        assert!(!c.walks_behind_users());
        c.receive(WALK_BEHIND, Permission::Write, 0.0);
        assert!(c.walks_behind_users());
        c.ignore(true);
        assert!(!c.walks_behind_users());
        c.ignore(false);
        c.receive(THROUGH, Permission::Write, 0.0);
        assert!(!c.walks_behind_users(), "passing through does not even reach them");
        c.receive(WALK_BEHIND, Permission::Write, 0.0);
        c.leave_room();
        assert!(!c.walks_behind_users());
    }

    #[test]
    fn the_local_walk_behind_override_survives_server_updates_and_restores_the_latest_setting() {
        let mut c = WiredClicks::default();
        let furni_clickable = c.clickable(Target::Furni(1));
        c.set_walk_behind_users(true);
        assert_eq!(c.clickable(Target::Furni(1)), furni_clickable);
        c.receive(THROUGH, Permission::None, 0.0);
        assert!(c.walks_behind_users() && c.clickable(UNIT));
        c.receive(WALK_BEHIND, Permission::None, 1.0);
        assert!(c.walks_behind_users() && c.clickable(UNIT));
        c.set_walk_behind_users(false);
        assert!(c.walks_behind_users(), "turning off restores the latest hotel setting");
        c.receive(OFF, Permission::None, 2.0);
        assert!(!c.walks_behind_users());
    }

    #[test]
    fn only_changes_are_announced_and_editors_may_switch_them_off() {
        let mut c = WiredClicks::default();
        assert_eq!(c.receive(OFF, Permission::Write, 0.0), Reaction::default());
        assert_eq!(c.receive(THROUGH, Permission::None, 0.0), shown(Notice::Changed));
        assert_eq!(c.receive(THROUGH, Permission::Write, 0.0), Reaction::default());
        assert_eq!(c.receive(WALK_BEHIND, Permission::Write, 0.0), shown(Notice::Switchable));
        assert_eq!(c.receive(OFF, Permission::Write, 0.0), shown(Notice::Changed));
    }

    #[test]
    fn ignored_settings_stay_off_while_they_change() {
        let mut c = WiredClicks::default();
        c.receive(THROUGH, Permission::Write, 0.0);
        c.ignore(true);
        assert!(c.clickable(UNIT));
        assert_eq!(c.receive(WALK_BEHIND, Permission::Write, 0.0), shown(Notice::Ignored));
        assert_eq!(c.receive(THROUGH, Permission::Write, 0.0), shown(Notice::Ignored));
        assert!(c.clickable(UNIT));
        c.ignore(false);
        assert!(!c.clickable(UNIT));
    }

    #[test]
    fn losing_the_permission_applies_the_ignored_settings() {
        let mut c = WiredClicks::default();
        c.receive(THROUGH, Permission::Write, 0.0);
        c.ignore(true);
        assert_eq!(c.receive(THROUGH, Permission::None, 0.0), Reaction { dismiss: true, notice: Some(Notice::Changed) });
        assert!(!c.clickable(UNIT));
    }

    #[test]
    fn the_notification_hides_three_seconds_after_the_settings_end() {
        let mut c = WiredClicks::default();
        c.receive(THROUGH, Permission::Write, 0.0);
        c.ignore(true);
        c.receive(OFF, Permission::Write, 1000.0);
        assert!(!c.hides(3999.0) && c.hides(4000.0) && !c.hides(9000.0));
        c.receive(THROUGH, Permission::Write, 9000.0);
        assert!(!c.clickable(UNIT));
        c.receive(OFF, Permission::Write, 10_000.0);
        c.receive(THROUGH, Permission::Write, 11_000.0);
        assert!(!c.hides(13_000.0) && !c.clickable(UNIT));
    }

    #[test]
    fn leaving_the_room_restores_the_default_clicks() {
        let mut c = WiredClicks::default();
        c.receive(THROUGH, Permission::None, 0.0);
        c.leave_room();
        assert!(c.clickable(UNIT) && c.clickable(Target::Furni(1)));
        assert_eq!(c.receive(THROUGH, Permission::None, 0.0), shown(Notice::Changed));
    }

    #[test]
    fn the_local_override_stays_on_across_room_transitions_until_turned_off() {
        let mut c = WiredClicks::default();
        c.set_walk_behind_users(true);
        c.leave_room();
        assert!(c.walks_behind_users() && c.clickable(UNIT));
        c.set_walk_behind_users(false);
        assert!(!c.walks_behind_users());
    }
}
