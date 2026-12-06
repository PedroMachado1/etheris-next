use super::super::prelude::*;
use etheris_data::{items, BossKind};

const QUEST_ID: &str = "boss_amelia_citadel";

make_event!(
    amelia_echo_first_encounter,
    Event {
        identifier: "amelia_echo_first_encounter",
        emoji: Emoji::from_unicode("🏛️"),
        spawn: EventSpawn {
            base_probability: Probability::new(25),
            weighted_regions: vec![(WorldRegion::AmeliaCitadel, 4)],
            conditions: vec![
                Condition::Or(
                    Box::new(Condition::DefeatedBoss(BossKind::MacrolordVastorrant)),
                    Box::new(Condition::QuestActive(QUEST_ID)),
                ),
                Condition::Not(Box::new(Condition::QuestFlag(QUEST_ID, "fighting_amelia"))),
                Condition::Not(Box::new(Condition::DefeatedBoss(BossKind::AmeliaEcho))),
            ],
        },
        message: EventMessage::Single(
            "os pilares rachados da Cidadela de Amelia vibram em uníssono enquanto uma figura luminosa de éter cristalizado emerge sobre o trono partido. O que deseja fazer?"
        ),
        actions: vec![
            common::ignore_action(),
            Action {
                name: "Subir ao Trono Partido".to_string(),
                emoji: Some(Emoji::from_unicode("🏛️")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(amelia_echo_confrontation),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    amelia_echo_confrontation,
    Event {
        identifier: "amelia_echo_confrontation",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("👑"),
        message: EventMessage::Single(
            "o Eco da Soberana Amelia ergue a coroa partida, sua voz ressoando em ecos antigos: \"Somente quem carrega a verdade além das ruínas merece atravessar a Fenda.\""
        ),
        actions: vec![
            Action {
                name: "Recuar dos salões".to_string(),
                emoji: Some(Emoji::from_unicode("🏃")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Message {
                        message: "você se afasta do salão do trono enquanto os ecos se dissipam.".to_string(),
                        emoji: None,
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
            Action {
                name: "Enfrentar Eco de Amelia".to_string(),
                emoji: Some(Emoji::from_unicode("⚔️")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(amelia_echo_boss_battle),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    amelia_echo_rematch,
    Event {
        identifier: "amelia_echo_rematch",
        spawn: EventSpawn {
            base_probability: Probability::new(75),
            weighted_regions: vec![(WorldRegion::AmeliaCitadel, 4)],
            conditions: vec![
                Condition::QuestFlag(QUEST_ID, "fighting_amelia"),
                Condition::Not(Box::new(Condition::DefeatedBoss(BossKind::AmeliaEcho))),
            ],
        },
        emoji: Emoji::from_unicode("👑"),
        message: EventMessage::Single(
            "o Eco de Amelia permanece vigilante sobre o trono partido da Cidadela. Deseja desafiá-lo novamente?"
        ),
        actions: vec![
            common::ignore_action(),
            Action {
                name: "Enfrentar".to_string(),
                emoji: Some(Emoji::from_unicode("⚔️")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Event(amelia_echo_boss_battle),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    amelia_echo_boss_battle,
    Event {
        identifier: "amelia_echo_boss_battle",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("👑"),
        message: EventMessage::Single(
            "lâminas espectrais e runas de éter cercam o Trono Partido. \"Mostre se sua vontade supera séculos de silêncio!\""
        ),
        actions: vec![Action {
            name: "Enfrentar".to_string(),
            emoji: None,
            consequences: vec![Consequence {
                kind: ConsequenceKind::Battle(BattleConsequence {
                    allies: vec![],
                    enemies: vec![bosses::amelia_echo()],
                    prompt: true,
                    on_win_kill_event: Some(amelia_echo_defeated),
                    on_win_knockout_event: Some(amelia_echo_defeated),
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
                    kind: ConsequenceKind::SetQuestFlag(QUEST_ID, "fighting_amelia"),
                    ..Default::default()
                },
            ],
            ..Default::default()
        }],
    }
);

fn amelia_echo_defeated(_: EventBuildState) -> Event {
    Event {
        identifier: "amelia_echo_defeated",
        spawn: EventSpawn::never(),
        emoji: Emoji::from_unicode("🏆"),
        message: EventMessage::Single(
            "os estilhaços cristalinos da coroa antiga se acalmam diante de **[NAME]**. O Eco de Amelia curva a cabeça em reconhecimento antes de se dissipar em luz suave."
        ),
        actions: vec![Action {
            name: "Recolher o fragmento da coroa".to_string(),
            emoji: Some(Emoji::from_unicode("👑")),
            consequences: vec![Consequence {
                kind: ConsequenceKind::Rewards {
                    message: "você recolhe os fragmentos luminosos deixados pela antiga Soberana!".to_string(),
                    iterations: 2,
                    items: vec![
                        (Probability::ALWAYS, items::material::AMELIA_CROWN_SHARD, (1, 2)),
                        (Probability::ALWAYS, items::consumable::PARTY_ELIXIR, (1, 1)),
                        (Probability::new(85), items::material::ETHEREAL_INGOT, (1, 2)),
                    ],
                    orbs: (600, 1000),
                    xp: XpReward::default(),
                },
                ..Default::default()
            }],
            extra_consequences: vec![
                Consequence {
                    kind: ConsequenceKind::RemoveQuestFlag(QUEST_ID, "fighting_amelia"),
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
