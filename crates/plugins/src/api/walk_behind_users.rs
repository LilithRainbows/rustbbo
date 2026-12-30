/// Controls whether clicks on users use the walk-behind behaviour.
#[plugin_macros::calls(WalkBehindUsers)]
pub trait WalkBehindUsersHost {
    /// Enables the local walk-behind behaviour for users, including across room changes, without changing the room's furni click setting.
    #[while_drawing]
    fn turn_on(&mut self);

    /// Disables the local walk-behind behaviour and restores the latest click setting received from the hotel.
    #[while_drawing]
    fn turn_off(&mut self);
}
