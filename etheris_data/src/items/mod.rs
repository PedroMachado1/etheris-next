mod item;

pub mod consumable;
pub mod cosmetic;
pub mod equipment;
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
    all_items.extend_from_slice(equipment::ALL_ITEMS);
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

    #[test]
    fn test_all_items_have_unique_identifiers_and_display_names() {
        use std::collections::HashSet;

        let mut identifiers = HashSet::new();
        let mut display_names = HashSet::new();

        for item in ALL_ITEMS.iter() {
            assert!(
                identifiers.insert(item.identifier),
                "Duplicate item identifier: {}",
                item.identifier
            );
            let normalized_name = clear_string(item.display_name);
            assert!(
                display_names.insert(normalized_name.clone()),
                "Duplicate normalized display_name '{}' for item '{}'",
                normalized_name,
                item.identifier
            );
        }
    }

    #[test]
    fn test_phase_1_profession_items_exist() {
        let required_ids = [
            "oak_log",
            "swamp_willow_log",
            "ether_wood_log",
            "hardwood_plank",
            "sunleaf_herb",
            "marsh_moss",
            "frost_lotus",
            "ether_blossom",
            "raw_hide",
            "thick_pelt",
            "treated_leather",
            "ether_sinew",
            "bronze_bar",
            "steel_bar",
            "ethereal_ingot",
            "stardust",
            "ether_dust",
            "frost_salmon",
            "ether_eel",
            "grilled_fish",
            "roast_steak",
            "seafood_stew",
            "hunter_ration",
            "ether_feast",
            "healing_potion",
            "ether_elixir",
            "vital_tonic",
        ];

        for id in required_ids {
            let item = get_item(id).unwrap_or_else(|| panic!("Missing Phase 1 item: {id}"));
            assert!(
                item.stackable,
                "Phase 1 item '{}' must be stackable",
                item.identifier
            );
        }
    }

    #[test]
    fn test_phase_2_equipment_items_exist_and_are_stackable() {
        let required_ids = [
            "bronze_sword",
            "steel_greatsword",
            "ethereal_blade",
            "oak_shortbow",
            "willow_longbow",
            "ethereal_bow",
            "oak_staff",
            "frost_wand",
            "ethereal_staff",
            "copper_buckler",
            "iron_kite_shield",
            "ethereal_aegis",
            "hunter_quiver",
            "astral_focus",
            "copper_helmet",
            "copper_chestplate",
            "copper_greaves",
            "copper_boots",
            "leather_hood",
            "leather_jerkin",
            "leather_trousers",
            "leather_boots",
            "steel_helmet",
            "steel_chestplate",
            "steel_greaves",
            "steel_boots",
            "ethereal_circlet",
            "ethereal_robe",
            "ethereal_leggings",
            "ethereal_boots",
            "copper_ring",
            "silver_ring",
            "gold_signet",
            "ethereal_band",
            "bone_amulet",
            "sunleaf_talisman",
            "frost_pendant",
            "astral_amulet",
        ];

        assert_eq!(required_ids.len(), 38);
        for id in required_ids {
            let item = get_item(id).unwrap_or_else(|| panic!("Missing Phase 2 equipment: {id}"));
            assert!(
                item.stackable,
                "Phase 2 equipment '{}' must be stackable",
                item.identifier
            );
            assert!(
                item.tags.contains(&ItemTag::Equipment),
                "Phase 2 equipment '{}' must have ItemTag::Equipment",
                item.identifier
            );
        }
    }

    #[test]
    fn test_phase_3_slayer_protection_equipment_exist_and_are_stackable() {
        let required_ids = [
            "slayer_miasma_mask",
            "slayer_desert_veil",
            "slayer_frost_cloak",
            "slayer_ether_lantern",
        ];

        for id in required_ids {
            let item = get_item(id).unwrap_or_else(|| panic!("Missing Phase 3 equipment: {id}"));
            assert!(
                item.stackable,
                "Phase 3 equipment '{}' must be stackable",
                item.identifier
            );
            assert!(
                item.tags.contains(&ItemTag::Equipment),
                "Phase 3 equipment '{}' must have ItemTag::Equipment",
                item.identifier
            );
        }
        assert_eq!(equipment::ALL_ITEMS.len(), 42);
    }

    #[test]
    fn test_revolution_items_and_ui_categories() {
        let material_ids = [
            "amelia_crown_shard",
            "abnegation_veil_cloth",
            "rift_essence",
        ];
        for id in material_ids {
            let item = get_item(id).unwrap_or_else(|| panic!("Missing material item: {id}"));
            assert!(item.stackable);
            assert!(item.tags.contains(&ItemTag::Material));
            assert_eq!(ui_category(&item), UiInventoryCategory::Apparel);
        }

        let consumable_ids = ["camp_ration", "cure_tonic", "party_elixir"];
        for id in consumable_ids {
            let item = get_item(id).unwrap_or_else(|| panic!("Missing consumable item: {id}"));
            assert!(item.stackable);
            assert!(item.tags.contains(&ItemTag::Consumable));
            assert!(item.useable_in_battle());
            assert_eq!(ui_category(&item), UiInventoryCategory::Potions);
        }

        for item in consumable::ALL_ITEMS {
            assert_eq!(ui_category(item), UiInventoryCategory::Potions);
        }
        assert_eq!(
            ui_category(&special::INTELLIGENCE_CRYSTAL),
            UiInventoryCategory::Potions
        );
        assert_eq!(
            ui_category(&special::INVIGORATING_CRYSTAL),
            UiInventoryCategory::Potions
        );

        for item in cosmetic::ALL_ITEMS {
            assert_eq!(ui_category(item), UiInventoryCategory::Apparel);
        }

        for item in equipment::ALL_ITEMS {
            assert_ne!(
                ui_category(item),
                UiInventoryCategory::Potions,
                "Equipment item '{}' must not map to Potions",
                item.identifier
            );
        }

        assert_eq!(
            ui_category(&equipment::BRONZE_SWORD),
            UiInventoryCategory::Weapons
        );
        assert_eq!(
            ui_category(&equipment::ETHEREAL_STAFF),
            UiInventoryCategory::Weapons
        );
        assert_eq!(ui_category(&tool::KATANA), UiInventoryCategory::Weapons);
        assert_eq!(
            ui_category(&equipment::STEEL_CHESTPLATE),
            UiInventoryCategory::Armor
        );
        assert_eq!(
            ui_category(&equipment::IRON_KITE_SHIELD),
            UiInventoryCategory::Armor
        );
        assert_eq!(
            ui_category(&equipment::ASTRAL_AMULET),
            UiInventoryCategory::Apparel
        );
        assert_eq!(
            ui_category(&equipment::GOLD_SIGNET),
            UiInventoryCategory::Apparel
        );
    }
}
