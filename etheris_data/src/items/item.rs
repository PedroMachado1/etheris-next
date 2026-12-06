use etheris_common::Color;
use etheris_discord::Emoji;

use crate::weapon::WeaponKind;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConsumptionProperties {
    pub health_regenation: i32,
    pub ether_regeneration: i32,
    pub scale_factor: u8,
}

impl std::ops::Mul<i32> for ConsumptionProperties {
    type Output = ConsumptionProperties;

    fn mul(self, rhs: i32) -> Self::Output {
        Self {
            health_regenation: self.health_regenation * rhs,
            ether_regeneration: self.ether_regeneration * rhs,
            scale_factor: self.scale_factor.saturating_mul(rhs as u8),
        }
    }
}

impl ConsumptionProperties {
    pub const fn default() -> Self {
        Self {
            health_regenation: 0,
            ether_regeneration: 0,
            scale_factor: 100,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CosmeticKind {
    Head,
    Face,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CosmeticProperties {
    pub cosmetic_identifier: &'static str,
    pub kind: CosmeticKind,
    pub color: Color,
}
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PurchaseProperties {
    pub is_buyable: bool,
    pub is_sellable: bool,
    pub base_price: i64,
    pub base_sell_price: i64,
}

impl PurchaseProperties {
    pub const fn default() -> Self {
        Self {
            base_price: 1,
            base_sell_price: 1,
            is_buyable: true,
            is_sellable: true,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ItemTag {
    Consumable,
    Tool,
    Material,
    Ore,
    Cosmetic,
    Special,
    Crystal,
    Specific,
    Equipment,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Page {
    pub title: &'static str,
    pub content: &'static str,
    pub translate: bool,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DefaultItemValue {
    AlternativeName(&'static str),
    Recipes(&'static [&'static str]),
    Durability(u32),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DefaultItemValues {
    pub values: &'static [DefaultItemValue],
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Item {
    pub identifier: &'static str,
    pub display_name: &'static str,
    pub emoji: Emoji<'static>,
    pub stackable: bool,
    pub has_consumption_function: bool,
    pub consumption_properties: Option<ConsumptionProperties>,
    pub purchase_properties: PurchaseProperties,
    pub cosmetic_properties: Option<CosmeticProperties>,
    pub weapon: Option<WeaponKind>,
    pub tags: &'static [ItemTag],
    pub pages: &'static [Page],
    pub default_values: DefaultItemValues,
}

impl Item {
    pub const fn default() -> Self {
        Self {
            identifier: "_invalid_item",
            display_name: "Invalid Item",
            emoji: Emoji::from_unicode("❔"),
            stackable: true,
            has_consumption_function: false,
            consumption_properties: None,
            purchase_properties: PurchaseProperties {
                base_price: 1,
                base_sell_price: 0,
                is_buyable: false,
                is_sellable: false,
            },
            weapon: None,
            tags: &[],
            cosmetic_properties: None,
            pages: &[],
            default_values: DefaultItemValues { values: &[] },
        }
    }

    pub const fn useable_in_battle(&self) -> bool {
        self.consumption_properties.is_some()
    }
}

#[derive(
    Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum UiInventoryCategory {
    Weapons,
    Armor,
    Apparel,
    Potions,
}

impl UiInventoryCategory {
    pub const ALL: [Self; 4] = [Self::Weapons, Self::Armor, Self::Apparel, Self::Potions];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Weapons => "Armas",
            Self::Armor => "Armaduras",
            Self::Apparel => "Vestuário",
            Self::Potions => "Poções",
        }
    }
}

pub fn ui_category(item: &Item) -> UiInventoryCategory {
    if item.weapon.is_some() {
        return UiInventoryCategory::Weapons;
    }

    if item.tags.contains(&ItemTag::Equipment) {
        return match item.identifier {
            "bronze_sword" | "steel_greatsword" | "ethereal_blade" | "oak_shortbow"
            | "willow_longbow" | "ethereal_bow" | "oak_staff" | "frost_wand" | "ethereal_staff"
            | "hunter_quiver" | "astral_focus" => UiInventoryCategory::Weapons,
            "copper_buckler" | "iron_kite_shield" | "ethereal_aegis" | "copper_helmet"
            | "copper_chestplate" | "copper_greaves" | "copper_boots" | "leather_hood"
            | "leather_jerkin" | "leather_trousers" | "leather_boots" | "steel_helmet"
            | "steel_chestplate" | "steel_greaves" | "steel_boots" | "ethereal_circlet"
            | "ethereal_robe" | "ethereal_leggings" | "ethereal_boots" | "slayer_miasma_mask"
            | "slayer_frost_cloak" => UiInventoryCategory::Armor,
            "copper_ring"
            | "silver_ring"
            | "gold_signet"
            | "ethereal_band"
            | "bone_amulet"
            | "sunleaf_talisman"
            | "frost_pendant"
            | "astral_amulet"
            | "slayer_desert_veil"
            | "slayer_ether_lantern" => UiInventoryCategory::Apparel,
            id if id.ends_with("_sword")
                || id.ends_with("_greatsword")
                || id.ends_with("_blade")
                || id.ends_with("_bow")
                || id.ends_with("_shortbow")
                || id.ends_with("_longbow")
                || id.ends_with("_staff")
                || id.ends_with("_wand")
                || id.ends_with("_quiver")
                || id.ends_with("_focus") =>
            {
                UiInventoryCategory::Weapons
            }
            id if id.ends_with("_buckler")
                || id.ends_with("_shield")
                || id.ends_with("_aegis")
                || id.ends_with("_helmet")
                || id.ends_with("_chestplate")
                || id.ends_with("_greaves")
                || id.ends_with("_boots")
                || id.ends_with("_hood")
                || id.ends_with("_jerkin")
                || id.ends_with("_trousers")
                || id.ends_with("_circlet")
                || id.ends_with("_robe")
                || id.ends_with("_leggings")
                || id.ends_with("_cloak")
                || id.ends_with("_mask") =>
            {
                UiInventoryCategory::Armor
            }
            _ => UiInventoryCategory::Apparel,
        };
    }

    if item.tags.contains(&ItemTag::Consumable)
        || item.consumption_properties.is_some()
        || item.has_consumption_function
    {
        return UiInventoryCategory::Potions;
    }

    UiInventoryCategory::Apparel
}
