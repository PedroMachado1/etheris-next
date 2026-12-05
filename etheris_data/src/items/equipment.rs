use super::*;
use etheris_discord::Emoji;

const EQUIPMENT_TAGS: &[ItemTag] = &[ItemTag::Equipment];

pub const ALL_ITEMS: &[Item] = &[
    // MainHand (9)
    BRONZE_SWORD,
    STEEL_GREATSWORD,
    ETHEREAL_BLADE,
    OAK_SHORTBOW,
    WILLOW_LONGBOW,
    ETHEREAL_BOW,
    OAK_STAFF,
    FROST_WAND,
    ETHEREAL_STAFF,
    // OffHand (5)
    COPPER_BUCKLER,
    IRON_KITE_SHIELD,
    ETHEREAL_AEGIS,
    HUNTER_QUIVER,
    ASTRAL_FOCUS,
    // Head / Chest / Legs / Boots (16)
    COPPER_HELMET,
    COPPER_CHESTPLATE,
    COPPER_GREAVES,
    COPPER_BOOTS,
    LEATHER_HOOD,
    LEATHER_JERKIN,
    LEATHER_TROUSERS,
    LEATHER_BOOTS,
    STEEL_HELMET,
    STEEL_CHESTPLATE,
    STEEL_GREAVES,
    STEEL_BOOTS,
    ETHEREAL_CIRCLET,
    ETHEREAL_ROBE,
    ETHEREAL_LEGGINGS,
    ETHEREAL_BOOTS,
    // Ring (4)
    COPPER_RING,
    SILVER_RING,
    GOLD_SIGNET,
    ETHEREAL_BAND,
    // Amulet (4)
    BONE_AMULET,
    SUNLEAF_TALISMAN,
    FROST_PENDANT,
    ASTRAL_AMULET,
    // Slayer Environmental Protection (4)
    SLAYER_MIASMA_MASK,
    SLAYER_DESERT_VEIL,
    SLAYER_FROST_CLOAK,
    SLAYER_ETHER_LANTERN,
];

const fn equip_item(
    identifier: &'static str,
    display_name: &'static str,
    emoji: &'static str,
    base_price: i64,
    base_sell_price: i64,
) -> Item {
    Item {
        identifier,
        display_name,
        emoji: Emoji::from_unicode(emoji),
        tags: EQUIPMENT_TAGS,
        purchase_properties: PurchaseProperties {
            base_price,
            base_sell_price,
            is_buyable: true,
            is_sellable: true,
        },
        ..Item::default()
    }
}

// --- MainHand (9) ---
pub const BRONZE_SWORD: Item = equip_item("bronze_sword", "Espada de Bronze", "⚔️", 420, 140);
pub const STEEL_GREATSWORD: Item =
    equip_item("steel_greatsword", "Montante de Aço", "🗡️", 1450, 480);
pub const ETHEREAL_BLADE: Item =
    equip_item("ethereal_blade", "Lâmina Etérea", "⚔️", 6500, 2100);
pub const OAK_SHORTBOW: Item = equip_item("oak_shortbow", "Arco Curto de Carvalho", "🏹", 380, 125);
pub const WILLOW_LONGBOW: Item =
    equip_item("willow_longbow", "Arco Longo de Salgueiro", "🏹", 1320, 440);
pub const ETHEREAL_BOW: Item = equip_item("ethereal_bow", "Arco Etéreo", "🏹", 6200, 2000);
pub const OAK_STAFF: Item = equip_item("oak_staff", "Cajado de Carvalho", "🪄", 360, 120);
pub const FROST_WAND: Item = equip_item("frost_wand", "Varinha Glacial", "❄️", 1380, 460);
pub const ETHEREAL_STAFF: Item = equip_item("ethereal_staff", "Cajado Etéreo", "🔮", 6400, 2050);

// --- OffHand (5) ---
pub const COPPER_BUCKLER: Item = equip_item("copper_buckler", "Broquel de Cobre", "🛡️", 260, 85);
pub const IRON_KITE_SHIELD: Item =
    equip_item("iron_kite_shield", "Escudo de Ferro", "🛡️", 920, 300);
pub const ETHEREAL_AEGIS: Item = equip_item("ethereal_aegis", "Égide Etérea", "🛡️", 5200, 1700);
pub const HUNTER_QUIVER: Item =
    equip_item("hunter_quiver", "Aljava de Couro Tratado", "🎯", 680, 220);
pub const ASTRAL_FOCUS: Item = equip_item("astral_focus", "Foco Astral", "🔮", 2400, 780);

// --- Set Cobre (T1) ---
pub const COPPER_HELMET: Item = equip_item("copper_helmet", "Elmo de Cobre", "🪖", 220, 75);
pub const COPPER_CHESTPLATE: Item =
    equip_item("copper_chestplate", "Peitoral de Cobre", "🦺", 340, 115);
pub const COPPER_GREAVES: Item = equip_item("copper_greaves", "Grevas de Cobre", "👖", 280, 95);
pub const COPPER_BOOTS: Item = equip_item("copper_boots", "Botas de Cobre", "🥾", 210, 70);

// --- Set Couro (T2-T3) ---
pub const LEATHER_HOOD: Item = equip_item("leather_hood", "Capuz de Couro", "🥷", 480, 160);
pub const LEATHER_JERKIN: Item =
    equip_item("leather_jerkin", "Colete de Couro Tratado", "🧥", 720, 240);
pub const LEATHER_TROUSERS: Item =
    equip_item("leather_trousers", "Calças de Couro", "👖", 580, 195);
pub const LEATHER_BOOTS: Item = equip_item("leather_boots", "Botas de Couro", "🥾", 460, 155);

// --- Set Aço (T4) ---
pub const STEEL_HELMET: Item = equip_item("steel_helmet", "Elmo de Aço", "🪖", 1100, 360);
pub const STEEL_CHESTPLATE: Item =
    equip_item("steel_chestplate", "Peitoral de Aço", "🦺", 1650, 550);
pub const STEEL_GREAVES: Item = equip_item("steel_greaves", "Grevas de Aço", "👖", 1350, 450);
pub const STEEL_BOOTS: Item = equip_item("steel_boots", "Botas de Aço", "🥾", 1020, 340);

// --- Set Etéreo (T5) ---
pub const ETHEREAL_CIRCLET: Item =
    equip_item("ethereal_circlet", "Diadema Etéreo", "👑", 4800, 1550);
pub const ETHEREAL_ROBE: Item = equip_item("ethereal_robe", "Manto Etéreo", "👘", 6800, 2200);
pub const ETHEREAL_LEGGINGS: Item =
    equip_item("ethereal_leggings", "Perneiras Etéreas", "👖", 5600, 1850);
pub const ETHEREAL_BOOTS: Item = equip_item("ethereal_boots", "Botas Etéreas", "🥾", 4500, 1480);

// --- Ring (4) ---
pub const COPPER_RING: Item = equip_item("copper_ring", "Anel de Cobre", "💍", 240, 80);
pub const SILVER_RING: Item = equip_item("silver_ring", "Anel de Prata", "💍", 780, 260);
pub const GOLD_SIGNET: Item = equip_item("gold_signet", "Sinete de Ouro", "💍", 2400, 800);
pub const ETHEREAL_BAND: Item = equip_item("ethereal_band", "Aliança Etérea", "💍", 5400, 1780);

// --- Amulet (4) ---
pub const BONE_AMULET: Item = equip_item("bone_amulet", "Amuleto de Osso", "📿", 260, 85);
pub const SUNLEAF_TALISMAN: Item =
    equip_item("sunleaf_talisman", "Talismã de Folha Solar", "📿", 740, 245);
pub const FROST_PENDANT: Item = equip_item("frost_pendant", "Pingente Glacial", "📿", 2200, 720);
pub const ASTRAL_AMULET: Item = equip_item("astral_amulet", "Amuleto Astral", "📿", 5200, 1700);

// --- Slayer Environmental Protection (4) ---
pub const SLAYER_MIASMA_MASK: Item =
    equip_item("slayer_miasma_mask", "Máscara Anti-Miasma", "😷", 900, 300);
pub const SLAYER_DESERT_VEIL: Item =
    equip_item("slayer_desert_veil", "Véu do Deserto", "🧣", 1600, 520);
pub const SLAYER_FROST_CLOAK: Item =
    equip_item("slayer_frost_cloak", "Manto Contra-Gelo", "🧥", 2800, 920);
pub const SLAYER_ETHER_LANTERN: Item =
    equip_item("slayer_ether_lantern", "Lanterna Etérea", "🏮", 4600, 1500);
