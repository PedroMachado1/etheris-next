use crate::weapon::WeaponKind;

use super::*;
use etheris_discord::Emoji;

const MATERIAL_TAGS: &[ItemTag] = &[ItemTag::Material];

pub const ALL_ITEMS: &[Item] = &[
    STONE,
    RAW_TRUNK,
    PLANK,
    STICK,
    PAPER,
    KNIFE,
    TOOL_HANDLE,
    BONE,
    SCORPION_FANG,
    COAL,
    IRON_BAR,
    COPPER_BAR,
    SILVER_BAR,
    GOLD_BAR,
    OAK_LOG,
    SWAMP_WILLOW_LOG,
    ETHER_WOOD_LOG,
    HARDWOOD_PLANK,
    SUNLEAF_HERB,
    MARSH_MOSS,
    FROST_LOTUS,
    ETHER_BLOSSOM,
    RAW_HIDE,
    THICK_PELT,
    TREATED_LEATHER,
    ETHER_SINEW,
    BRONZE_BAR,
    STEEL_BAR,
    ETHEREAL_INGOT,
    STARDUST,
    ETHER_DUST,
    AMELIA_CROWN_SHARD,
    ABNEGATION_VEIL_CLOTH,
    RIFT_ESSENCE,
];

pub const STONE: Item = Item {
    identifier: "stone",
    display_name: "Pedra",
    emoji: Emoji::from_emote(Some("stone"), 1098586680161730642),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 5,
        base_sell_price: 2,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const RAW_TRUNK: Item = Item {
    identifier: "raw_trunk",
    display_name: "Tronco Bruto",
    emoji: Emoji::from_emote(Some("raw_trunk"), 1074720130262630550),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 40,
        base_sell_price: 15,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const PLANK: Item = Item {
    identifier: "plank",
    display_name: "Tábua",
    emoji: Emoji::from_emote(Some("plank"), 1177293461863538698),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 15,
        base_sell_price: 4,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const STICK: Item = Item {
    identifier: "stick",
    display_name: "Graveto",
    emoji: Emoji::from_emote(Some("stick"), 1075463939804119111),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 12,
        base_sell_price: 6,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    weapon: Some(WeaponKind::Stick),
    ..Item::default()
};

pub const KNIFE: Item = Item {
    identifier: "knife",
    display_name: "Faca",
    emoji: Emoji::from_emote(Some("knife"), 1177287913369776229),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 60,
        base_sell_price: 12,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    weapon: Some(WeaponKind::Knife),
    ..Item::default()
};

pub const PAPER: Item = Item {
    identifier: "paper",
    display_name: "Papel",
    emoji: Emoji::from_emote(Some("paper"), 1174663109533778032),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 20,
        base_sell_price: 3,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const TOOL_HANDLE: Item = Item {
    identifier: "tool_handle",
    display_name: "Cabo de Ferramenta",
    emoji: Emoji::from_emote(Some("tool_handle"), 1212034381514809395),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 75,
        base_sell_price: 40,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const BONE: Item = Item {
    identifier: "bone",
    display_name: "Osso",
    emoji: Emoji::from_emote(Some("bone"), 1221804518421954571),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 30,
        base_sell_price: 15,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const SCORPION_FANG: Item = Item {
    identifier: "scorpion_fang",
    display_name: "Presa de Escorpião",
    emoji: Emoji::from_emote(Some("scorpion_fang"), 1260221716286799992),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 120,
        base_sell_price: 60,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    weapon: Some(WeaponKind::ScorpionFang),
    ..Item::default()
};

pub const COAL: Item = Item {
    identifier: "coal",
    display_name: "Carvão",
    emoji: Emoji::from_emote(Some("coal"), 1177300387598966856),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 50,
        base_sell_price: 12,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const IRON_BAR: Item = Item {
    identifier: "iron_bar",
    display_name: "Barra de Ferro",
    emoji: Emoji::from_emote(Some("iron_bar"), 1177299694997745735),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 120,
        base_sell_price: 20,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const COPPER_BAR: Item = Item {
    identifier: "copper_bar",
    display_name: "Barra de Cobre",
    emoji: Emoji::from_emote(Some("copper_bar"), 1177299656250769408),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 80,
        base_sell_price: 15,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const SILVER_BAR: Item = Item {
    identifier: "silver_bar",
    display_name: "Barra de Prata",
    emoji: Emoji::from_emote(Some("silver_bar"), 1177299735745400962),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 100,
        base_sell_price: 30,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const GOLD_BAR: Item = Item {
    identifier: "gold_bar",
    display_name: "Barra de Ouro",
    emoji: Emoji::from_emote(Some("gold_bar"), 1177299633437949992),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 800,
        base_sell_price: 125,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const OAK_LOG: Item = Item {
    identifier: "oak_log",
    display_name: "Tronco de Carvalho",
    emoji: Emoji::from_unicode("🪵"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 70,
        base_sell_price: 22,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const SWAMP_WILLOW_LOG: Item = Item {
    identifier: "swamp_willow_log",
    display_name: "Tronco de Salgueiro",
    emoji: Emoji::from_unicode("🌿"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 130,
        base_sell_price: 42,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const ETHER_WOOD_LOG: Item = Item {
    identifier: "ether_wood_log",
    display_name: "Madeira Etérea",
    emoji: Emoji::from_unicode("✨"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 320,
        base_sell_price: 95,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const HARDWOOD_PLANK: Item = Item {
    identifier: "hardwood_plank",
    display_name: "Tábua Reforçada",
    emoji: Emoji::from_unicode("🪵"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 140,
        base_sell_price: 48,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const SUNLEAF_HERB: Item = Item {
    identifier: "sunleaf_herb",
    display_name: "Folha Solar",
    emoji: Emoji::from_unicode("🌻"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 35,
        base_sell_price: 12,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const MARSH_MOSS: Item = Item {
    identifier: "marsh_moss",
    display_name: "Musgo do Pântano",
    emoji: Emoji::from_unicode("🌱"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 65,
        base_sell_price: 24,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const FROST_LOTUS: Item = Item {
    identifier: "frost_lotus",
    display_name: "Lótus Glacial",
    emoji: Emoji::from_unicode("❄️"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 160,
        base_sell_price: 55,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const ETHER_BLOSSOM: Item = Item {
    identifier: "ether_blossom",
    display_name: "Flor de Éter",
    emoji: Emoji::from_unicode("🌸"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 340,
        base_sell_price: 110,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const RAW_HIDE: Item = Item {
    identifier: "raw_hide",
    display_name: "Couro Bruto",
    emoji: Emoji::from_unicode("🧶"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 45,
        base_sell_price: 16,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const THICK_PELT: Item = Item {
    identifier: "thick_pelt",
    display_name: "Pele Espessa",
    emoji: Emoji::from_unicode("🦊"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 190,
        base_sell_price: 65,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const TREATED_LEATHER: Item = Item {
    identifier: "treated_leather",
    display_name: "Couro Tratado",
    emoji: Emoji::from_unicode("🛡️"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 130,
        base_sell_price: 45,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const ETHER_SINEW: Item = Item {
    identifier: "ether_sinew",
    display_name: "Tendão Etéreo",
    emoji: Emoji::from_unicode("🧬"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 420,
        base_sell_price: 140,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const BRONZE_BAR: Item = Item {
    identifier: "bronze_bar",
    display_name: "Barra de Bronze",
    emoji: Emoji::from_unicode("🟧"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 105,
        base_sell_price: 28,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const STEEL_BAR: Item = Item {
    identifier: "steel_bar",
    display_name: "Barra de Aço",
    emoji: Emoji::from_unicode("⬜"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 260,
        base_sell_price: 80,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const ETHEREAL_INGOT: Item = Item {
    identifier: "ethereal_ingot",
    display_name: "Lingote Etéreo",
    emoji: Emoji::from_unicode("💎"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 1800,
        base_sell_price: 480,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const STARDUST: Item = Item {
    identifier: "stardust",
    display_name: "Poeira Estelar",
    emoji: Emoji::from_unicode("🌠"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 90,
        base_sell_price: 30,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const ETHER_DUST: Item = Item {
    identifier: "ether_dust",
    display_name: "Pó Etéreo",
    emoji: Emoji::from_unicode("🔮"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 240,
        base_sell_price: 75,
        is_sellable: true,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const AMELIA_CROWN_SHARD: Item = Item {
    identifier: "amelia_crown_shard",
    display_name: "Fragmento da Coroa de Amelia",
    emoji: Emoji::from_unicode("👑"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 2200,
        base_sell_price: 750,
        is_buyable: false,
        is_sellable: true,
    },
    ..Item::default()
};

pub const ABNEGATION_VEIL_CLOTH: Item = Item {
    identifier: "abnegation_veil_cloth",
    display_name: "Tecido do Véu da Abnegação",
    emoji: Emoji::from_unicode("🧵"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 2600,
        base_sell_price: 900,
        is_buyable: false,
        is_sellable: true,
    },
    ..Item::default()
};

pub const RIFT_ESSENCE: Item = Item {
    identifier: "rift_essence",
    display_name: "Essência da Fenda",
    emoji: Emoji::from_unicode("🌀"),
    tags: MATERIAL_TAGS,
    purchase_properties: PurchaseProperties {
        base_price: 3200,
        base_sell_price: 1100,
        is_buyable: false,
        is_sellable: true,
    },
    ..Item::default()
};
