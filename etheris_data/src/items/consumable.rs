use super::*;
use etheris_discord::Emoji;

const CONSUMABLE_TAGS: &[ItemTag] = &[ItemTag::Consumable];

pub const ALL_ITEMS: &[Item] = &[
    SALT,
    SUGAR,
    WATER,
    MILK,
    WHEAT,
    SLICE_OF_BREAD,
    BREAD,
    EGG,
    FRIED_EGG,
    CHEESE,
    APPLE,
    GREEN_APPLE,
    CORN,
    ORANGE,
    LEMON,
    WATERMELON,
    TOMATO,
    CHOCOLATE,
    CHOCOLATE_MILK,
    ORANGE_JUICE,
    LEMONADE,
    BEEF,
    CHICKEN_MEAT,
    BACON,
    COMMON_FISH,
    TROPICAL_FISH,
    GREEN_FISH,
    POPCORN,
    FROST_SALMON,
    ETHER_EEL,
    GRILLED_FISH,
    ROAST_STEAK,
    SEAFOOD_STEW,
    HUNTER_RATION,
    ETHER_FEAST,
    HEALING_POTION,
    ETHER_ELIXIR,
    VITAL_TONIC,
    CAMP_RATION,
    CURE_TONIC,
    PARTY_ELIXIR,
];

pub const SALT: Item = Item {
    identifier: "salt",
    display_name: "Sal",
    emoji: Emoji::from_emote(Some("salt"), 1076475138305953857),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 1,
        ether_regeneration: 0,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 2,
        base_sell_price: 1,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const SUGAR: Item = Item {
    identifier: "sugar",
    display_name: "Açúcar",
    emoji: Emoji::from_emote(Some("sugar"), 1075463702683328665),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        ether_regeneration: 1,
        health_regenation: 0,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 2,
        base_sell_price: 1,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const WHEAT: Item = Item {
    identifier: "wheat",
    display_name: "Trigo",
    emoji: Emoji::from_emote(Some("wheat"), 1076480042277797918),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        ether_regeneration: 1,
        health_regenation: 1,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 8,
        base_sell_price: 3,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const SLICE_OF_BREAD: Item = Item {
    identifier: "slice_of_bread",
    display_name: "Fatia de Pão",
    emoji: Emoji::from_emote(Some("slice_of_bread"), 1074706585022115940),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 10,
        ether_regeneration: 0,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 18,
        base_sell_price: 9,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const BREAD: Item = Item {
    identifier: "bread",
    display_name: "Pão",
    emoji: Emoji::from_emote(Some("bread"), 1074706636767240202),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 60,
        ether_regeneration: 0,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 40,
        base_sell_price: 15,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const WATER: Item = Item {
    identifier: "water",
    display_name: "Água",
    emoji: Emoji::from_emote(Some("water"), 1076492433497542696),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 0,
        ether_regeneration: 3,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 10,
        base_sell_price: 2,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const MILK: Item = Item {
    identifier: "milk",
    display_name: "Leite",
    emoji: Emoji::from_emote(Some("milk"), 1076492468645797989),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 5,
        ether_regeneration: 2,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 20,
        base_sell_price: 5,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const EGG: Item = Item {
    identifier: "egg",
    display_name: "Ovo",
    emoji: Emoji::from_emote(Some("egg"), 1075468833697050664),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 8,
        ether_regeneration: 4,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 5,
        base_sell_price: 2,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const FRIED_EGG: Item = Item {
    identifier: "fried_egg",
    display_name: "Ovo Frito",
    emoji: Emoji::from_emote(Some("fried_egg"), 1075468874121740429),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 20,
        ether_regeneration: 6,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 20,
        base_sell_price: 5,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const CHEESE: Item = Item {
    identifier: "cheese",
    display_name: "Queijo",
    emoji: Emoji::from_emote(Some("cheese"), 1173970030619283489),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 30,
        ether_regeneration: 5,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 30,
        base_sell_price: 9,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const APPLE: Item = Item {
    identifier: "apple",
    display_name: "Maçã",
    emoji: Emoji::from_emote(Some("apple"), 1074675013619290132),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 15,
        ether_regeneration: 0,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 12,
        base_sell_price: 5,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const GREEN_APPLE: Item = Item {
    identifier: "green_apple",
    display_name: "Maçã Verde",
    emoji: Emoji::from_emote(Some("green_apple"), 1075464813288894677),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 10,
        ether_regeneration: 5,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 12,
        base_sell_price: 5,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const CORN: Item = Item {
    identifier: "corn",
    display_name: "Milho",
    emoji: Emoji::from_emote(Some("corn"), 1075474488352837692),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 20,
        ether_regeneration: 0,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 15,
        base_sell_price: 6,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const ORANGE: Item = Item {
    identifier: "orange",
    display_name: "Laranja",
    emoji: Emoji::from_emote(Some("orange"), 1074675044426469377),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 25,
        ether_regeneration: 0,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 15,
        base_sell_price: 6,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const LEMON: Item = Item {
    identifier: "lemon",
    display_name: "Limão",
    emoji: Emoji::from_emote(Some("lemon"), 1074677203750633482),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 15,
        ether_regeneration: 10,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 18,
        base_sell_price: 7,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const WATERMELON: Item = Item {
    identifier: "watermelon",
    display_name: "Melancia",
    emoji: Emoji::from_emote(Some("watermelon"), 1076499133420023818),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 40,
        ether_regeneration: 10,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 25,
        base_sell_price: 10,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const TOMATO: Item = Item {
    identifier: "tomato",
    display_name: "Tomate",
    emoji: Emoji::from_emote(Some("tomato"), 1074687074587902042),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 30,
        ether_regeneration: 0,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 13,
        base_sell_price: 4,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const CHOCOLATE: Item = Item {
    identifier: "chocolate",
    display_name: "Chocolate",
    emoji: Emoji::from_emote(Some("chocolate"), 1075483317891235900),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 80,
        ether_regeneration: 10,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 23,
        base_sell_price: 11,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const CHOCOLATE_MILK: Item = Item {
    identifier: "chocolate_milk",
    display_name: "Achocolatado",
    emoji: Emoji::from_emote(Some("chocolate_milk"), 1076492726071218227),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 50,
        ether_regeneration: 30,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 26,
        base_sell_price: 12,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const ORANGE_JUICE: Item = Item {
    identifier: "orange_juice",
    display_name: "Suco de Laranja",
    emoji: Emoji::from_emote(Some("orange_juice"), 1076492513097023589),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 30,
        ether_regeneration: 10,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 32,
        base_sell_price: 18,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const LEMONADE: Item = Item {
    identifier: "lemonade",
    display_name: "Limonada",
    emoji: Emoji::from_emote(Some("lemonade"), 1076495924433539173),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 20,
        ether_regeneration: 20,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 37,
        base_sell_price: 21,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const BEEF: Item = Item {
    identifier: "beef",
    display_name: "Bife",
    emoji: Emoji::from_emote(Some("beef"), 1076502264753168545),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 95,
        ether_regeneration: 0,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 80,
        base_sell_price: 30,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const CHICKEN_MEAT: Item = Item {
    identifier: "chicken_meat",
    display_name: "Carne de Galinha",
    emoji: Emoji::from_unicode("🍗"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 60,
        ether_regeneration: 10,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 110,
        base_sell_price: 21,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const BACON: Item = Item {
    identifier: "bacon",
    display_name: "Bacon",
    emoji: Emoji::from_emote(Some("bacon"), 1076974186762862673),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 100,
        ether_regeneration: 0,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 329,
        base_sell_price: 115,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const COMMON_FISH: Item = Item {
    identifier: "common_fish",
    display_name: "Peixe",
    emoji: Emoji::from_emote(Some("common_fish"), 1076978186413408348),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 40,
        ether_regeneration: 15,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 25,
        base_sell_price: 10,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const TROPICAL_FISH: Item = Item {
    identifier: "tropical_fish",
    display_name: "Peixe-Tropical",
    emoji: Emoji::from_emote(Some("tropical_fish"), 1076980239160332329),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 60,
        ether_regeneration: 15,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 45,
        base_sell_price: 22,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const GREEN_FISH: Item = Item {
    identifier: "green_fish",
    display_name: "Peixe-Verde",
    emoji: Emoji::from_emote(Some("green_fish"), 1076979486073028720),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 80,
        ether_regeneration: 15,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 35,
        base_sell_price: 15,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const POPCORN: Item = Item {
    identifier: "popcorn",
    display_name: "Pipoca",
    emoji: Emoji::from_unicode("🍿"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 18,
        ether_regeneration: 4,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 20,
        base_sell_price: 10,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const FROST_SALMON: Item = Item {
    identifier: "frost_salmon",
    display_name: "Salmão Glacial",
    emoji: Emoji::from_unicode("🐟"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 95,
        ether_regeneration: 25,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 140,
        base_sell_price: 48,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const ETHER_EEL: Item = Item {
    identifier: "ether_eel",
    display_name: "Enguia Etérea",
    emoji: Emoji::from_unicode("⚡"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 115,
        ether_regeneration: 45,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 260,
        base_sell_price: 85,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const GRILLED_FISH: Item = Item {
    identifier: "grilled_fish",
    display_name: "Peixe Grelhado",
    emoji: Emoji::from_unicode("🐠"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 75,
        ether_regeneration: 20,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 55,
        base_sell_price: 22,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const ROAST_STEAK: Item = Item {
    identifier: "roast_steak",
    display_name: "Bife Assado",
    emoji: Emoji::from_unicode("🥩"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 135,
        ether_regeneration: 10,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 140,
        base_sell_price: 55,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const SEAFOOD_STEW: Item = Item {
    identifier: "seafood_stew",
    display_name: "Ensopado do Mar",
    emoji: Emoji::from_unicode("🍲"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 170,
        ether_regeneration: 40,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 210,
        base_sell_price: 78,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const HUNTER_RATION: Item = Item {
    identifier: "hunter_ration",
    display_name: "Ração do Caçador",
    emoji: Emoji::from_unicode("🍱"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 220,
        ether_regeneration: 35,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 380,
        base_sell_price: 135,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const ETHER_FEAST: Item = Item {
    identifier: "ether_feast",
    display_name: "Banquete Etéreo",
    emoji: Emoji::from_unicode("🍽️"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 300,
        ether_regeneration: 90,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 620,
        base_sell_price: 220,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const HEALING_POTION: Item = Item {
    identifier: "healing_potion",
    display_name: "Poção de Resistência",
    emoji: Emoji::from_unicode("🧪"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 140,
        ether_regeneration: 0,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 160,
        base_sell_price: 55,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const ETHER_ELIXIR: Item = Item {
    identifier: "ether_elixir",
    display_name: "Elixir de Éter",
    emoji: Emoji::from_unicode("🔷"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 0,
        ether_regeneration: 75,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 280,
        base_sell_price: 95,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const VITAL_TONIC: Item = Item {
    identifier: "vital_tonic",
    display_name: "Tônico Vital",
    emoji: Emoji::from_unicode("⚗️"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 240,
        ether_regeneration: 55,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 580,
        base_sell_price: 195,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const CAMP_RATION: Item = Item {
    identifier: "camp_ration",
    display_name: "Ração de Acampamento",
    emoji: Emoji::from_unicode("🍖"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 180,
        ether_regeneration: 40,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 290,
        base_sell_price: 100,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const CURE_TONIC: Item = Item {
    identifier: "cure_tonic",
    display_name: "Tônico Purificador",
    emoji: Emoji::from_unicode("🧴"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 180,
        ether_regeneration: 15,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 420,
        base_sell_price: 145,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};

pub const PARTY_ELIXIR: Item = Item {
    identifier: "party_elixir",
    display_name: "Elixir da Comitiva",
    emoji: Emoji::from_unicode("🏺"),
    tags: CONSUMABLE_TAGS,
    consumption_properties: Some(ConsumptionProperties {
        health_regenation: 20,
        ether_regeneration: 110,
        ..ConsumptionProperties::default()
    }),
    purchase_properties: PurchaseProperties {
        base_price: 640,
        base_sell_price: 220,
        ..PurchaseProperties::default()
    },
    ..Item::default()
};
