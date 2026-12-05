use super::super::prelude::*;
use etheris_data::{items, BossKind};

const QUEST_ID: &str = "boss_vastorrant_ascension";

make_event!(
    vastorrant_first_encounter,
    Event {
        identifier: "vastorrant_first_encounter",
        emoji: Emoji::from_unicode("🌌"),
        spawn: EventSpawn {
            base_probability: Probability::new(25),
            weighted_regions: vec![(WorldRegion::Starbreeze, 3), (WorldRegion::Ethergrove, 1)],
            conditions: vec![
                Condition::Or(
                    Box::new(Condition::DefeatedBoss(BossKind::MicrolordDiabolius)),
                    Box::new(Condition::QuestActive(QUEST_ID)),
                ),
                Condition::Not(Box::new(Condition::QuestFlag(QUEST_ID, "fighting_vastorrant"))),
                Condition::Not(Box::new(Condition::DefeatedBoss(BossKind::MacrolordVastorrant))),
            ],
        },
        message: EventMessage::Single(
            "o céu acima da floresta etérea rasga-se em espirais violetas e relâmpagos de éter puro. Uma voz colossal ecoa das nuvens — Macrolorde Vastorránt iniciou seu ritual de ascensão. O que deseja fazer?"
        ),
        actions: vec![
            common::ignore_action(),
            Action {
                name: "Subir à Fenda Celestial".to_string(),
                emoji: Some(Emoji::from_unicode("🌌")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(vastorrant_confrontation),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    vastorrant_confrontation,
    Event {
        identifier: "vastorrant_confrontation",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("🌌"),
        message: EventMessage::Single(
            "cercado por relâmpagos crepitantes, Macrolorde Vastorránt ri com insanidade: \"Então você derrubou meu covarde irmão! Maravilhoso! Sirva de combustível final para que eu rasgue os céus de Etheris!\""
        ),
        actions: vec![
            Action {
                name: "Recuar e se preparar".to_string(),
                emoji: Some(Emoji::from_unicode("🏃")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Message {
                        message: "você desce da fenda antes que a tempestade de éter o atinja.".to_string(),
                        emoji: None,
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
            Action {
                name: "Enfrentar o Tirano".to_string(),
                emoji: Some(Emoji::from_unicode("⚔️")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(vastorrant_boss_battle),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    vastorrant_rematch,
    Event {
        identifier: "vastorrant_rematch",
        spawn: EventSpawn {
            base_probability: Probability::new(80),
            weighted_regions: vec![(WorldRegion::Starbreeze, 3), (WorldRegion::Ethergrove, 1)],
            conditions: vec![
                Condition::QuestFlag(QUEST_ID, "fighting_vastorrant"),
                Condition::Not(Box::new(Condition::DefeatedBoss(BossKind::MacrolordVastorrant))),
            ],
        },
        emoji: Emoji::from_unicode("🌌"),
        message: EventMessage::Single(
            "a Fenda Celestial continua rugindo sobre a floresta enquanto Macrolorde Vastorránt te aguarda. Deseja desafiá-lo?"
        ),
        actions: vec![
            common::ignore_action(),
            Action {
                name: "Enfrentar".to_string(),
                emoji: Some(Emoji::from_unicode("⚔️")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(vastorrant_boss_battle),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    vastorrant_boss_battle,
    Event {
        identifier: "vastorrant_boss_battle",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("🌌"),
        message: EventMessage::Single(
            "Vastorránt envolve os punhos com éter instável e ativa uma carapaça de energia. \"Venha, mortal! Que o mundo trema!\""
        ),
        actions: vec![Action {
            name: "Enfrentar".to_string(),
            emoji: None,
            consequences: vec![Consequence {
                kind: ConsequenceKind::Battle(BattleConsequence {
                    allies: vec![],
                    enemies: vec![bosses::macrolord_vastorrant()],
                    prompt: true,
                    on_win_kill_event: Some(vastorrant_defeated),
                    on_win_knockout_event: Some(vastorrant_defeated),
                    ..Default::default()
                }),
                ..Default::default()
            }],
            extra_consequences: vec![
                Consequence {
                    kind: ConsequenceKind::StartQuest(QUEST_ID),
                    ..Default::default()
                },
                Consequence {
                    kind: ConsequenceKind::SetQuestFlag(QUEST_ID, "fighting_vastorrant"),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }],
    }
);

fn vastorrant_defeated(_: EventBuildState) -> Event {
    Event {
        identifier: "vastorrant_defeated",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("🏆"),
        message: EventMessage::Single(
            "com um último estrondo, a coroa de éter de Macrolorde Vastorránt se desfaz. A Fenda Celestial acima de Starbreeze começa a se fechar lentamente — o tirano que pretendia desafiar os céus foi derrotado por **[NAME]**!"
        ),
        actions: vec![Action {
            name: "Recolher o núcleo da Fenda".to_string(),
            emoji: Some(Emoji::from_unicode("🌟")),
            consequences: vec![Consequence {
                kind: ConsequenceKind::Rewards {
                    message: "você absorve os fragmentos estabilizados da Fenda Celestial!".to_string(),
                    iterations: 2,
                    items: vec![
                        (Probability::ALWAYS, items::special::INVIGORATING_CRYSTAL, (1, 1)),
                        (Probability::ALWAYS, items::special::INTELLIGENCE_CRYSTAL, (1, 1)),
                        (Probability::new(90), items::material::ETHEREAL_INGOT, (1, 2)),
                    ],
                    orbs: (400, 700),
                    xp: XpReward::default(),
                },
                ..Default::default()
            }],
            extra_consequences: vec![
                Consequence {
                    kind: ConsequenceKind::RemoveQuestFlag(QUEST_ID, "fighting_vastorrant"),
                    ..Default::default()
                },
                Consequence {
                    kind: ConsequenceKind::AddKarma(5),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }],
    }
}
