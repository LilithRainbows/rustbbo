use crate::objects::Tile;
use crate::room::{Held, Target};

/// The pointer of the mouse.
#[plugin_macros::calls(Pointer)]
pub trait PointerHost {
    /// What is under it.
    #[needs(Users)]
    fn target(&mut self) -> Target;

    /// The tile under it, when it is over the floor.
    fn tile(&mut self) -> Option<Tile>;

    /// The keys that are held now: Ctrl, Alt and Shift.
    fn held(&mut self) -> Held;

    /// Clicks a tile, like you would. `tile.click()` does the same.
    #[needs(Click)]
    fn click_tile(&mut self, tile: Tile);

    /// Enables walk-behind clicks on users while keeping them selectable for their infostand.
    #[while_drawing]
    fn turn_on_walk_behind_users(&mut self);

    /// Restores the room's click behaviour for users.
    #[while_drawing]
    fn turn_off_walk_behind_users(&mut self);

    /// Whether selecting a user in the User Chooser sends the click-user wired interaction.
    fn user_chooser_wired_click(&mut self) -> bool;

    /// Changes whether selecting a user in the User Chooser sends the click-user wired interaction.
    #[while_drawing]
    fn set_user_chooser_wired_click(&mut self, is_on: bool);

    /// Restores the default User Chooser click behaviour.
    #[while_drawing]
    fn reset_user_chooser_wired_click(&mut self);
}

impl Tile {
    /// Clicks it, like you would.
    #[track_caller]
    pub fn click(self) {
        Pointer.click_tile(self);
    }

    /// Walks to it.
    #[track_caller]
    pub fn walk_to(self) {
        crate::api::Me.walk(self);
    }

    /// How many steps there are to another tile, when nothing is in the way.
    pub fn distance_to(self, other: impl Into<Self>) -> i32 {
        let other = other.into();
        (self.x - other.x).abs().max((self.y - other.y).abs())
    }
}
