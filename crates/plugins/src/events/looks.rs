use serde::{Deserialize, Serialize};

use crate::looks::Gender;

/// A look saved in the local development editor, without changing your avatar in the hotel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevelopmentLookSaved {
    /// The saved figure.
    pub figure: String,
    /// The saved gender.
    pub gender: Gender,
}
