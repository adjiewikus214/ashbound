//! Parse text names into core enums. Unknown text gives `None`.

use ashbound_core::data::Material;
use ashbound_core::model::Class;

pub fn parse_class(text: &str) -> Option<Class> {
    match text.to_ascii_lowercase().as_str() {
        "ironbound" | "iro" => Some(Class::Ironbound),
        "shade" | "sha" => Some(Class::Shade),
        "emberwright" | "emb" => Some(Class::Emberwright),
        _ => None,
    }
}

pub fn parse_material(text: &str) -> Option<Material> {
    match text.to_ascii_lowercase().as_str() {
        "shard" => Some(Material::Shard),
        "ember" => Some(Material::Ember),
        "rune" => Some(Material::Rune),
        "sigil" => Some(Material::Sigil),
        "essence" => Some(Material::Essence),
        "core" => Some(Material::Core),
        _ => None,
    }
}
