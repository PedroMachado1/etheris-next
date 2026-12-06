use super::super::prelude::*;
use etheris_data::{items, BossKind};

const QUEST_ID: &str = "boss_yiuricat_abnegation";

make_event!(
    yiuricat_first_encounter,
    Event {
        identifier: "yiuricat_first_encounter",
        emoji: Emoji::from_unicode("🌑"),
        spawn: EventSpawn {
            base_probability: Probability::new(25),
            weighted_regions: vec![(WorldRegion::AbnegationVeil, 4)],
            conditions: vec![
                Condition::Or(
                    Box::new(Condition::DefeatedBoss(BossKind::AmeliaEcho)),
                    Box::new(Condition::QuestActive(QUEST_ID)),
                ),
                Condition::Not(Box::new(Condition::QuestFlag(QUEST_ID, "fighting_yiuricat"))),
                Condition::Not(Box::new(Condition::DefeatedBoss(BossKind::Yiuricat))),
            ],
        },
        message: EventMessage::Single(
            "além das cortinas cinzentas do Véu da Abnegação, o ar fica absoluto e imóvel. Sobre o Altar da Abnegação, Yiuricat observa silenciosamente a sua chegada. O que deseja fazer?"
        ),
        actions: vec![
            common::ignore_action(),
            Action {
                name: "Aproximar-se do Altar".to_string(),
                emoji: Some(Emoji::from_unicode("🌑")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(yiuricat_confrontation),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    yiuricat_confrontation,
    Event {
        identifier: "yiuricat_confrontation",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("🌑"),
        message: EventMessage::Single(
            "Yiuricat ergue os olhos além do véu etéreo: \"Você recusou o esquecimento até agora, viajante. Venha provar se sua linhagem suporta a Era da Abnegação.\""
        ),
        actions: vec![
            Action {
                name: "Recuar pelo Véu".to_string(),
                emoji: Some(Emoji::from_unicode("🏃")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Message {
                        message: "você recua cautelosamente entre as brumas do Véu da Abnegação.".to_string(),
                        emoji: None,
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
            Action {
                name: "Desafiar Yiuricat".to_string(),
                emoji: Some(Emoji::from_unicode("⚔️")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(yiuricat_boss_battle),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    yiuricat_rematch,
    Event {
        identifier: "yiuricat_rematch",
        spawn: EventSpawn {
            base_probability: Probability::new(75),
            weighted_regions: vec![(WorldRegion::AbnegationVeil, 4)],
            conditions: vec![
                Condition::QuestFlag(QUEST_ID, "fighting_yiuricat"),
                Condition::Not(Box::new(Condition::DefeatedBoss(BossKind::Yiuricat))),
            ],
        },
        emoji: Emoji::from_unicode("🌑"),
        message: EventMessage::Single(
            "o Altar da Abnegação pulsa em silêncio absoluto enquanto Yiuricat o aguarda no coração do Véu. Deseja enfrentá-la?"
        ),
        actions: vec![
            common::ignore_action(),
            Action {
                name: "Enfrentar".to_string(),
                emoji: Some(Emoji::from_unicode("⚔️")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(yiuricat_boss_battle),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    yiuricat_boss_battle,
    Event {
        identifier: "yiuricat_boss_battle",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("🌑"),
        message: EventMessage::Single(
            "o manto da Rainha da Abnegação se desdobra em centenas de projéteis espectrais. \"Que o Véu julgue seu nome!\""
        ),
        actions: vec![Action {
            name: "Enfrentar".to_string(),
            emoji: None,
            consequences: vec![Consequence {
                kind: ConsequenceKind::Battle(BattleConsequence {
                    allies: vec![],
                    enemies: vec![bosses::yiuricat()],
                    prompt: true,
                    on_win_kill_event: Some(yiuricat_defeated),
                    on_win_knockout_event: Some(yiuricat_defeated),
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
                    kind: ConsequenceKind::SetQuestFlag(QUEST_ID, "fighting_yiuricat"),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }],
    }
);

fn yiuricat_defeated(_: EventBuildState) -> Event {
    Event {
        identifier: "yiuricat_defeated",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("🏆"),
        message: EventMessage::Single(
            "o Véu da Abnegação se rasga com um clarão sereno quando Yiuricat cai de joelhos diante de **[NAME]**. O caminho para o destino final de Etheris agora está completamente aberto."
        ),
        actions: vec![Action {
            name: "Reivindicar o Tecido do Véu".to_string(),
            emoji: Some(Emoji::from_unicode("🧵")),
            consequences: vec![Consequence {
                kind: ConsequenceKind::Rewards {
                    message: "você recolhe os segredos tecidos além do Véu da Abnegação!".to_string(),
                    iterations: 2,
                    items: vec![
                        (Probability::ALWAYS, items::material::ABNEGATION_VEIL_CLOTH, (1, 2)),
                        (Probability::ALWAYS, items::material::RIFT_ESSENCE, (1, 2)),
                        (Probability::new(90), items::consumable::CURE_TONIC, (1, 2)),
                    ],
                    orbs: (900, 1400),
                    xp: XpReward::default(),
                },
                ..Default::default()
            }],
            extra_consequences: vec![
                Consequence {
                    kind: ConsequenceKind::RemoveQuestFlag(QUEST_ID, "fighting_yiuricat"),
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
