mod item;

pub mod consumable;
pub mod cosmetic;
pub mod lore;
pub mod material;
pub mod ore;
pub mod special;
pub mod tool;

pub mod recipes;

use etheris_common::clear_string;
pub use item::*;
use once_cell::sync::Lazy;

use crate::weapon::WeaponKind;

pub static ALL_ITEMS: Lazy<Vec<Item>> = Lazy::new(|| {
    let mut all_items = consumable::ALL_ITEMS.to_vec();
    all_items.extend_from_slice(material::ALL_ITEMS);
    all_items.extend_from_slice(ore::ALL_ITEMS);
    all_items.extend_from_slice(cosmetic::ALL_ITEMS);
    all_items.extend_from_slice(lore::ALL_ITEMS);
    all_items.extend_from_slice(tool::ALL_ITEMS);
    all_items.extend_from_slice(special::ALL_ITEMS);

    all_items
});

pub fn get_item(identifier: &str) -> Option<Item> {
    ALL_ITEMS
        .iter()
        .find(|i| i.identifier == identifier)
        .copied()
}

pub fn get_item_by_name(display_name: &str) -> Option<Item> {
    ALL_ITEMS
        .iter()
        .find(|i| clear_string(i.display_name) == clear_string(display_name))
        .copied()
}

pub fn get_item_by_weapon(weapon: WeaponKind) -> Item {
    ALL_ITEMS
        .iter()
        .find(|i| i.weapon == Some(weapon))
        .copied()
        .expect("Every weapon should be also a item")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_katana_and_popcorn_integrity() {
        let katana = get_item_by_weapon(WeaponKind::Katana);
        assert_eq!(katana.identifier, "katana");
        let ethria = get_item_by_weapon(WeaponKind::EthriaKatana);
        assert_eq!(ethria.identifier, "ethria_katana");
        assert!(get_item("ethria_katana").is_some());
        assert!(get_item("popcorn").is_some());

        let crafted = recipes::get_item_by_recipe(&[
            recipes::Ingredient::new("corn", 1),
            recipes::Ingredient::new("salt", 1),
        ]);
        assert_eq!(crafted.map(|(i, _, _)| i.identifier), Some("popcorn"));

        for recipe in recipes::ALL_RECIPES {
            assert!(
                get_item(recipe.output).is_some(),
                "Missing recipe output: {}",
                recipe.output
            );
            for ing in recipe.ingredients {
                assert!(
                    get_item(ing.item).is_some(),
                    "Missing recipe ingredient: {}",
                    ing.item
                );
            }
        }
    }
}
