#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switch {
    Vsync,
    Performance,
    MuteInBackground,
    Translator,
    Incoming,
    Outgoing,
    CameraFollow,
    ClickThrough,
    WiredWarning,
    Invites,
    KeepPrevious,
}

impl Switch {
    pub const ALL: [Self; 11] = [
        Self::Vsync,
        Self::Performance,
        Self::MuteInBackground,
        Self::Translator,
        Self::Incoming,
        Self::Outgoing,
        Self::CameraFollow,
        Self::ClickThrough,
        Self::WiredWarning,
        Self::Invites,
        Self::KeepPrevious,
    ];
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Lent {
    settings: [Option<bool>; Switch::ALL.len()],
    user_chooser_wired_click: Option<bool>,
}

impl Lent {
    pub fn of(&self, switch: Switch) -> Option<bool> {
        self.settings[switch as usize]
    }

    pub fn lend(&mut self, switch: Switch, is_on: bool) {
        self.settings[switch as usize] = Some(is_on);
    }

    pub fn end(&mut self, switch: Switch) {
        self.settings[switch as usize] = None;
    }

    pub fn user_chooser_wired_click(&self) -> Option<bool> {
        self.user_chooser_wired_click
    }

    pub fn lend_user_chooser_wired_click(&mut self, is_on: bool) {
        self.user_chooser_wired_click = Some(is_on);
    }

    pub fn end_user_chooser_wired_click(&mut self) {
        self.user_chooser_wired_click = None;
    }
}
