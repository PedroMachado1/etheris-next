use super::super::prelude::*;
use etheris_data::{items, BossKind};

const QUEST_ID: &str = "boss_diabolius_sanctum";

make_event!(
    diabolius_first_encounter,
    Event {
        identifier: "diabolius_first_encounter",
        emoji: Emoji::from_unicode("❄️"),
        spawn: EventSpawn {
            base_probability: Probability::new(25),
            weighted_regions: vec![(WorldRegion::Icefields, 2)],
            conditions: vec![
                Condition::Or(
                    Box::new(Condition::DefeatedBoss(BossKind::Ethria)),
                    Box::new(Condition::QuestActive(QUEST_ID)),
                ),
                Condition::Not(Box::new(Condition::QuestFlag(QUEST_ID, "fighting_diabolius"))),
                Condition::Not(Box::new(Condition::DefeatedBoss(BossKind::MicrolordDiabolius))),
            ],
        },
        message: EventMessage::Single(
            "sob uma nevasca antinatural em Icefields, um santuário de gelo negro pulsa com runas de éter comprimido. Você sente uma presença nervosa escondida lá dentro. O que deseja fazer?"
        ),
        actions: vec![
            common::ignore_action(),
            Action {
                name: "Invadir o santuário".to_string(),
                emoji: Some(Emoji::from_unicode("🚶‍♂️")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(diabolius_first_meeting),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    diabolius_first_meeting,
    Event {
        identifier: "diabolius_first_meeting",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("❄️"),
        message: EventMessage::Single(
            "em meio a cristais congelados, um homem miúdo coberto por mantos de obsidiana recua assustado — é Microlorde Diabolius. \"Você... você derrotou Ethria?! Não chegue perto! Vastorránt precisa do meu éter... eu vou congelar até os ossos quem cruzar este salão!\""
        ),
        actions: vec![
            Action {
                name: "Recuar por enquanto".to_string(),
                emoji: Some(Emoji::from_unicode("🏃")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Message {
                        message: "você se afasta do santuário gélido antes que os selos se fechem.".to_string(),
                        emoji: None,
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
            Action {
                name: "Confrontar Diabolius".to_string(),
                emoji: Some(Emoji::from_unicode("⚔️")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(diabolius_boss_battle),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    diabolius_rematch,
    Event {
        identifier: "diabolius_rematch",
        spawn: EventSpawn {
            base_probability: Probability::new(80),
            weighted_regions: vec![(WorldRegion::Icefields, 2)],
            conditions: vec![
                Condition::QuestFlag(QUEST_ID, "fighting_diabolius"),
                Condition::Not(Box::new(Condition::DefeatedBoss(BossKind::MicrolordDiabolius))),
            ],
        },
        emoji: Emoji::from_unicode("❄️"),
        message: EventMessage::Single(
            "você reencontra o santuário gélido de Microlorde Diabolius em Icefields. Deseja enfrentá-lo agora?"
        ),
        actions: vec![
            common::ignore_action(),
            Action {
                name: "Entrar no confronto".to_string(),
                emoji: Some(Emoji::from_unicode("⚔️")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(diabolius_boss_battle),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    diabolius_boss_battle,
    Event {
        identifier: "diabolius_boss_battle",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("❄️"),
        message: EventMessage::Single(
            "Diabolius ergue uma barreira abissal enquanto conjura lâminas de gelo. \"Fique longe de Starbreeze, intruso!\""
        ),
        actions: vec![Action {
            name: "Enfrentar".to_string(),
            emoji: None,
            consequences: vec![Consequence {
                kind: ConsequenceKind::Battle(BattleConsequence {
                    allies: vec![],
                    enemies: vec![bosses::microlord_diabolius()],
                    prompt: true,
                    on_win_kill_event: Some(diabolius_defeated),
                    on_win_knockout_event: Some(diabolius_defeated),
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
                    kind: ConsequenceKind::SetQuestFlag(QUEST_ID, "fighting_diabolius"),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }],
    }
);

fn diabolius_defeated(_: EventBuildState) -> Event {
    Event {
        identifier: "diabolius_defeated",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("💎"),
        message: EventMessage::Single(
            "Diabolius desaba sobre o gelo estilhaçado. Com sua voz trêmula, ele murmura: \"Tarde demais... Vastorránt já abriu a Fenda Celestial sobre Starbreeze...\" antes de perder os sentidos."
        ),
        actions: vec![Action {
            name: "Vasculhar o santuário".to_string(),
            emoji: Some(Emoji::from_unicode("🧊")),
            consequences: vec![Consequence {
                kind: ConsequenceKind::Rewards {
                    message: "você recolhe cristais raros e anotações apontando para a Fenda em **Starbreeze**.".to_string(),
                    iterations: 2,
                    items: vec![
                        (Probability::ALWAYS, items::special::INTELLIGENCE_CRYSTAL, (1, 1)),
                        (Probability::new(80), items::material::STARDUST, (2, 4)),
                    ],
                    orbs: (200, 350),
                    xp: XpReward::default(),
                },
                ..Default::default()
            }],
            extra_consequences: vec![Consequence {
                kind: ConsequenceKind::RemoveQuestFlag(QUEST_ID, "fighting_diabolius"),
                ..Default::default()
            }],
            ..Default::default()
        }],
    }
}
