use crate::objects::{GarmentChoice, GarmentColor, Gender, Look, LookPart};

/// The clothes, the wardrobe and a local development editor.
#[plugin_macros::calls(Looks)]
pub trait LooksHost {
    /// Everything that can be worn in a part of the look.
    fn garments(&mut self, part: LookPart, gender: Gender) -> Vec<GarmentChoice>;

    /// Every colour a part of the look can have.
    fn colors(&mut self, part: LookPart) -> Vec<GarmentColor>;

    /// Asks the hotel for the looks saved in your wardrobe. They arrive later at the event `wardrobe`.
    #[needs(Look)]
    #[while_drawing]
    fn ask_wardrobe(&mut self);

    /// Saves a look in a place of your wardrobe, from 1 to 10.
    #[needs(Look)]
    fn save(&mut self, place: u32, look: &Look);

    /// Opens the window to change your look.
    fn open(&mut self);

    /// Opens a separate editor that exposes every wearable item without membership checks.
    fn open_development_editor(&mut self);

    /// Loads a look in the development editor without changing your avatar in the hotel.
    fn load_development_look(&mut self, look: &Look);

    /// The look currently selected in the development editor, or its last selection after closing.
    fn development_look(&mut self) -> Option<Look>;

    /// The number of times the development editor has saved a look since the client started.
    fn development_look_save_id(&mut self) -> u64;

    /// The latest look saved after `save_id`, without consuming the result.
    #[needs(Look)]
    fn development_look_saved_after(&mut self, save_id: u64) -> Option<Look>;

    /// Whether the development editor is open.
    fn development_editor_is_open(&mut self) -> bool;

    /// Opens the development editor with a look, without changing your avatar in the hotel.
    fn open_development_editor_with_look(&mut self, look: &Look);
}
