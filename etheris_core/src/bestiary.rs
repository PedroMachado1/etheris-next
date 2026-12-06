use std::fmt::Display;

use etheris_common::clear_string;

use crate::{account::AccountState, dungeons::dungeon_bestiary_key, event_log::EventLogKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BestiaryCategory {
    All,
    Discovered,
    Bosses,
    Dungeons,
    AutoFarm,
    Undiscovered,
    Lore,
}

impl BestiaryCategory {
    pub const ALL: [Self; 7] = [
        Self::All,
        Self::Discovered,
        Self::Bosses,
        Self::Dungeons,
        Self::AutoFarm,
        Self::Undiscovered,
        Self::Lore,
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::All => "Todos",
            Self::Discovered => "Descobertos",
            Self::Bosses => "Bosses",
            Self::Dungeons => "Dungeons",
            Self::AutoFarm => "Auto-Farm Liberado",
            Self::Undiscovered => "Pendentes",
            Self::Lore => "Códice de Lore",
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim()).replace(['-', '_'], " ");
        match norm.as_str() {
            "todos" | "all" | "tudo" | "" => Some(Self::All),
            "descobertos" | "discovered" | "vistos" | "derrotados" => Some(Self::Discovered),
            "boss" | "bosses" | "chefes" => Some(Self::Bosses),
            "dungeon" | "dungeons" | "masmorras" => Some(Self::Dungeons),
            "autofarm" | "auto farm" | "auto" | "farm" | "liberados" => Some(Self::AutoFarm),
            "pendentes" | "undiscovered" | "faltando" | "bloqueados" => Some(Self::Undiscovered),
            "lore" | "codice" | "historia" | "livros" => Some(Self::Lore),
            _ => None,
        }
    }
}

impl Display for BestiaryCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BestiaryOverview {
    pub discovered_enemies: usize,
    pub total_enemies: usize,
    pub defeated_bosses: usize,
    pub total_bosses: usize,
    pub cleared_dungeons: usize,
    pub total_dungeons: usize,
    pub autofarm_unlocked_count: usize,
    pub total_kills: u64,
    pub completion_pct: u8,
}

pub fn compute_bestiary_overview(
    account: &AccountState,
    enemy_ids: &[&str],
    boss_ids: &[&str],
    dungeon_ids: &[&str],
) -> BestiaryOverview {
    let discovered_enemies = enemy_ids
        .iter()
        .filter(|id| {
            account
                .bestiary
                .get(**id)
                .is_some_and(|entry| entry.kills > 0)
        })
        .count();

    let defeated_bosses = boss_ids
        .iter()
        .filter(|id| {
            account
                .bestiary
                .get(**id)
                .is_some_and(|entry| entry.kills > 0)
        })
        .count();

    let cleared_dungeons = dungeon_ids
        .iter()
        .filter(|id| {
            let key = dungeon_bestiary_key(id);
            account
                .bestiary
                .get(&key)
                .is_some_and(|entry| entry.kills > 0)
        })
        .count();

    let autofarm_unlocked_count = account
        .bestiary
        .values()
        .filter(|entry| entry.auto_farm_unlocked)
        .count();

    let total_kills = account
        .bestiary
        .values()
        .map(|entry| entry.kills)
        .fold(0u64, u64::saturating_add);

    let total_targets = enemy_ids.len() + dungeon_ids.len();
    let total_discovered = discovered_enemies + cleared_dungeons;
    let completion_pct = if total_targets == 0 {
        0
    } else {
        ((total_discovered.saturating_mul(100)) / total_targets).min(100) as u8
    };

    BestiaryOverview {
        discovered_enemies,
        total_enemies: enemy_ids.len(),
        defeated_bosses,
        total_bosses: boss_ids.len(),
        cleared_dungeons,
        total_dungeons: dungeon_ids.len(),
        autofarm_unlocked_count,
        total_kills,
        completion_pct,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoreCodexEntry {
    pub id: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
}

pub const LORE_ENTRIES: &[LoreCodexEntry] = &[
    LoreCodexEntry {
        id: "bestiary_primer",
        title: "Tratado dos Rastreadores de Greenagis",
        summary: "Anotações antigas catalogando fraquezas elementais das feras e os corredores das Catacumbas dos Ratos.",
    },
    LoreCodexEntry {
        id: "shredders_dossier",
        title: "Dossiê Secreto dos Retalhadores",
        summary: "Registros da rede criminosa erguida sob Gloomwood e Mudland por Garhyan, o autoproclamado Senhor dos Ratos.",
    },
    LoreCodexEntry {
        id: "vinizi_chronicles",
        title: "Crônicas do Viajante Errante",
        summary: "Relatos fragmentados de Vinizi sobre sua anomalia de teleporte espontâneo e ecos de heróis congelados pelo mundo.",
    },
    LoreCodexEntry {
        id: "agorath_oath",
        title: "O Juramento do Duelista",
        summary: "Inscrições deixadas por Agorath em Sunreach: uma busca incessante por um oponente digno de vencer sua lâmina.",
    },
    LoreCodexEntry {
        id: "orsinium_memory",
        title: "Memória do Colosso Forjado",
        summary: "Fragmentos de núcleo rúnico revelando a lealdade eterna de Orsinium à Soberana Amelia muito após a queda de seu império.",
    },
    LoreCodexEntry {
        id: "ethria_manifesto",
        title: "Manifesto da Evolução Etérea",
        summary: "Tratado proibido de Ethria descrevendo a adaptação corporal infinita através da sobrecarga controlada de éter.",
    },
    LoreCodexEntry {
        id: "yiuricat_prophecy",
        title: "Profecia de Yiuricat e a Era da Abnegação",
        summary: "Pergaminhos de Corlyn sobre a queda da lâmina profanada de Ethria e os presságios do retorno da rainha esquecida.",
    },
    LoreCodexEntry {
        id: "diabolius_confession",
        title: "Confissão do Microlorde Diabolius",
        summary: "Diários gélidos escondidos em Icefields revelando o temor de Diabolius diante dos experimentos de ascensão de seu irmão.",
    },
    LoreCodexEntry {
        id: "vastorrant_ascension_codex",
        title: "Códice da Ascensão de Vastorránt",
        summary: "Os registros finais da Fenda Celestial de Starbreeze — o plano insano de Macrolorde Vastorránt para romper o próprio céu de Etheris.",
    },
    LoreCodexEntry {
        id: "amelia_chronicle",
        title: "Crônica da Soberana Amelia",
        summary: "Testamentos gravados nos pilares partidos da Cidadela de Amelia, narrando o sacrifício da última rainha para conter a fenda primordial.",
    },
    LoreCodexEntry {
        id: "yiuricat_awakening",
        title: "O Despertar de Yiuricat",
        summary: "Tábua oculta do Altar da Abnegação revelando a verdadeira face de Yiuricat, o arauto silencioso além dos gelos eternos.",
    },
    LoreCodexEntry {
        id: "metrolis_order_charter",
        title: "Carta da Ordem de Metrolis",
        summary: "O juramento cívico e militar firmado entre Metrolis e Sword Town para proteger os viajantes contra cultos e sindicatos criminosos.",
    },
    LoreCodexEntry {
        id: "ether_guardians_codex",
        title: "Códice dos Guardiões do Éter",
        summary: "Tratados astrais preservados em Ethergrove sobre a harmonização de bênçãos, sobrecarga controlada e contenção de fendas.",
    },
    LoreCodexEntry {
        id: "primordial_rift_log",
        title: "Registros da Fenda Primordial",
        summary: "Diários das expedições pioneiras à fissura central onde ecos de linhagens tombadas e forças primordiais convergem.",
    },
];

pub fn get_lore_entry(id: &str) -> Option<&'static LoreCodexEntry> {
    LORE_ENTRIES.iter().find(|entry| entry.id == id)
}

pub fn record_lore_discovery(
    account: &mut AccountState,
    lore_id: &str,
    display_title: &str,
) -> bool {
    if account
        .discovered_lore
        .iter()
        .any(|existing| existing == lore_id)
    {
        return false;
    }

    account.discovered_lore.push(lore_id.to_string());
    account.event_log.push(
        EventLogKind::Quest,
        format!("Lore descoberto no Códice: '{display_title}'."),
    );
    true
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use crate::combat_v2::record_bestiary_victory;

    use super::*;

    #[test]
    fn test_bestiary_overview_counts_and_completion_pct() {
        let mut acc = AccountState::new("u1".into());
        let now = Utc::now();

        record_bestiary_victory(&mut acc, "giant_rat", now, &[], true);
        record_bestiary_victory(&mut acc, "garhyan", now, &[], true);
        record_bestiary_victory(&mut acc, "dungeon:rat_catacombs", now, &[], true);

        let overview = compute_bestiary_overview(
            &acc,
            &["giant_rat", "garhyan", "agorath"],
            &["garhyan", "agorath"],
            &["rat_catacombs", "sunken_bastion"],
        );

        assert_eq!(overview.discovered_enemies, 2);
        assert_eq!(overview.total_enemies, 3);
        assert_eq!(overview.defeated_bosses, 1);
        assert_eq!(overview.total_bosses, 2);
        assert_eq!(overview.cleared_dungeons, 1);
        assert_eq!(overview.total_dungeons, 2);
        assert_eq!(overview.autofarm_unlocked_count, 3);
        assert_eq!(overview.total_kills, 3);
        assert_eq!(overview.completion_pct, 60);
    }

    #[test]
    fn test_record_lore_discovery_is_idempotent() {
        let mut acc = AccountState::new("u1".into());
        assert!(record_lore_discovery(
            &mut acc,
            "ethria_manifesto",
            "Manifesto da Evolução Etérea"
        ));
        assert!(!record_lore_discovery(
            &mut acc,
            "ethria_manifesto",
            "Manifesto da Evolução Etérea"
        ));
        assert_eq!(acc.discovered_lore.len(), 1);
        assert_eq!(acc.event_log.entries().len(), 1);
    }

    #[test]
    fn test_bestiary_category_parsing() {
        assert_eq!(
            BestiaryCategory::from_str_flexible("Auto-Farm"),
            Some(BestiaryCategory::AutoFarm)
        );
        assert_eq!(
            BestiaryCategory::from_str_flexible("códice"),
            Some(BestiaryCategory::Lore)
        );
        assert!(BestiaryCategory::from_str_flexible("desconhecido").is_none());
    }
}
