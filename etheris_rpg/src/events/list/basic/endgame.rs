use etheris_data::items;

use super::prelude::*;

make_event!(
    basic_amelia_citadel_exploration,
    Event {
        identifier: "basic_amelia_citadel_exploration",
        spawn: EventSpawn {
            weighted_regions: vec![(WorldRegion::AmeliaCitadel, 5)],
            ..Default::default()
        },
        emoji: Emoji::from_unicode("🏛️"),
        message: EventMessage::Multiple(&[
            "você percorre as galerias partidas da Cidadela de Amelia entre estátuas silenciosas de cristal. O que deseja fazer?",
            "arcos dourados cobertos por fendas de éter cercam o pátio real de Amelia. Como deseja avançar?",
        ]),
        actions: vec![
            Action {
                name: "Investigar Ruínas".to_string(),
                emoji: Some(Emoji::from_unicode("🔍")),
                consequences: vec![
                    common::consequence_didnt_find_anything(Probability::new(5)),
                    Consequence {
                        kind: ConsequenceKind::FindARegionEnemy,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
            Action {
                name: "Vasculhar Cofres Quebrados".to_string(),
                emoji: Some(Emoji::from_unicode("👑")),
                consequences: vec![
                    common::consequence_didnt_find_anything(Probability::new(15)),
                    Consequence {
                        probability: Probability::new(75),
                        kind: ConsequenceKind::Rewards {
                            message: "você recuperou relíquias e provisões esquecidas nos cofres reais!".to_string(),
                            iterations: 2,
                            items: vec![
                                (Probability::new(65), items::material::AMELIA_CROWN_SHARD, (1, 1)),
                                (Probability::new(45), items::consumable::CAMP_RATION, (1, 1)),
                                (Probability::new(35), items::consumable::PARTY_ELIXIR, (1, 1)),
                                (Probability::new(50), items::material::ETHEREAL_INGOT, (1, 1)),
                            ],
                            orbs: (120, 260),
                            xp: XpReward {
                                health: (20, 45),
                                strength: (20, 45),
                                intelligence: (25, 55),
                                knowledge: (30, 60),
                            },
                        },
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    basic_amelia_citadel_archive,
    Event {
        identifier: "basic_amelia_citadel_archive",
        spawn: EventSpawn {
            base_probability: Probability::new(40),
            weighted_regions: vec![(WorldRegion::AmeliaCitadel, 3)],
            ..Default::default()
        },
        emoji: Emoji::from_unicode("📜"),
        message: EventMessage::Single(
            "um mural inscrito por antigos arquivistas preserva memórias da última Soberana e marcas de quem ousou desafiar o Véu. Deseja estudá-lo?"
        ),
        actions: vec![
            common::ignore_action(),
            Action {
                name: "Decifrar Inscrições".to_string(),
                emoji: Some(Emoji::from_unicode("📖")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Rewards {
                        message: "as inscrições reais ampliam sua compreensão do éter ancestral!".to_string(),
                        iterations: 1,
                        items: vec![
                            (Probability::new(40), items::material::AMELIA_CROWN_SHARD, (1, 1)),
                        ],
                        orbs: (40, 120),
                        xp: XpReward {
                            health: (0, 0),
                            strength: (0, 0),
                            intelligence: (60, 120),
                            knowledge: (80, 140),
                        },
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    basic_abnegation_veil_exploration,
    Event {
        identifier: "basic_abnegation_veil_exploration",
        spawn: EventSpawn {
            weighted_regions: vec![(WorldRegion::AbnegationVeil, 5)],
            ..Default::default()
        },
        emoji: Emoji::from_unicode("🌑"),
        message: EventMessage::Multiple(&[
            "névoas silenciosas do Véu da Abnegação distorcem o horizonte ao redor dos monólitos. Como deseja prosseguir?",
            "o Véu da Abnegação consome todo som desnecessário à sua volta. Qual será seu próximo passo?",
        ]),
        actions: vec![
            Action {
                name: "Rastrear Guardiões".to_string(),
                emoji: Some(Emoji::from_unicode("🔍")),
                consequences: vec![
                    common::consequence_didnt_find_anything(Probability::new(5)),
                    Consequence {
                        kind: ConsequenceKind::FindARegionEnemy,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
            Action {
                name: "Seguir Fios do Véu".to_string(),
                emoji: Some(Emoji::from_unicode("🧵")),
                consequences: vec![
                    common::consequence_didnt_find_anything(Probability::new(15)),
                    Consequence {
                        probability: Probability::new(75),
                        kind: ConsequenceKind::Rewards {
                            message: "você coletou fragmentos tecidos no umbral do Véu!".to_string(),
                            iterations: 2,
                            items: vec![
                                (Probability::new(65), items::material::ABNEGATION_VEIL_CLOTH, (1, 1)),
                                (Probability::new(40), items::consumable::CURE_TONIC, (1, 1)),
                                (Probability::new(35), items::consumable::CAMP_RATION, (1, 1)),
                            ],
                            orbs: (160, 320),
                            xp: XpReward {
                                health: (30, 60),
                                strength: (30, 60),
                                intelligence: (35, 70),
                                knowledge: (35, 70),
                            },
                        },
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    basic_abnegation_veil_altar_whisper,
    Event {
        identifier: "basic_abnegation_veil_altar_whisper",
        spawn: EventSpawn {
            base_probability: Probability::new(40),
            weighted_regions: vec![(WorldRegion::AbnegationVeil, 3)],
            ..Default::default()
        },
        emoji: Emoji::from_unicode("🕯️"),
        message: EventMessage::Single(
            "um pequeno braseiro sem chama arde diante de um espelho partido no Véu, oferecendo vigor ou sabedoria a quem suporta seu silêncio."
        ),
        actions: vec![
            common::ignore_action(),
            Action {
                name: "Meditar Diante do Braseiro".to_string(),
                emoji: Some(Emoji::from_unicode("🧘")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Rewards {
                        message: "sua mente se estabiliza apesar da pressão do Véu!".to_string(),
                        iterations: 1,
                        items: vec![
                            (Probability::new(45), items::consumable::CURE_TONIC, (1, 1)),
                        ],
                        orbs: (60, 140),
                        xp: XpReward {
                            health: (45, 90),
                            strength: (20, 50),
                            intelligence: (60, 110),
                            knowledge: (60, 110),
                        },
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    basic_primordial_rift_exploration,
    Event {
        identifier: "basic_primordial_rift_exploration",
        spawn: EventSpawn {
            weighted_regions: vec![(WorldRegion::PrimordialRift, 5)],
            ..Default::default()
        },
        emoji: Emoji::from_unicode("🌀"),
        message: EventMessage::Multiple(&[
            "correntes de éter bruto colidem sobre a Fenda Primordial, entre fragmentos flutuantes de mundos antigos. O que deseja fazer?",
            "o coração da Fenda Primordial pulsa entre ruínas e constelações caídas. Como deseja explorar?",
        ]),
        actions: vec![
            Action {
                name: "Enfrentar Anomalias".to_string(),
                emoji: Some(Emoji::from_unicode("⚔️")),
                consequences: vec![
                    common::consequence_didnt_find_anything(Probability::new(5)),
                    Consequence {
                        kind: ConsequenceKind::FindARegionEnemy,
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
            Action {
                name: "Condensar Essência".to_string(),
                emoji: Some(Emoji::from_unicode("🌀")),
                consequences: vec![
                    common::consequence_didnt_find_anything(Probability::new(15)),
                    Consequence {
                        probability: Probability::new(75),
                        kind: ConsequenceKind::Rewards {
                            message: "você condensou essência primordial sem despertar o colosso da fenda!".to_string(),
                            iterations: 2,
                            items: vec![
                                (Probability::new(65), items::material::RIFT_ESSENCE, (1, 1)),
                                (Probability::new(40), items::consumable::PARTY_ELIXIR, (1, 1)),
                                (Probability::new(40), items::consumable::CURE_TONIC, (1, 1)),
                            ],
                            orbs: (200, 420),
                            xp: XpReward {
                                health: (40, 80),
                                strength: (40, 80),
                                intelligence: (50, 95),
                                knowledge: (50, 95),
                            },
                        },
                        ..Default::default()
                    },
                ],
                ..Default::default()
            },
        ],
    }
);

make_event!(
    basic_primordial_rift_convergence,
    Event {
        identifier: "basic_primordial_rift_convergence",
        spawn: EventSpawn {
            base_probability: Probability::new(45),
            weighted_regions: vec![(WorldRegion::PrimordialRift, 3)],
            ..Default::default()
        },
        emoji: Emoji::from_unicode("✨"),
        message: EventMessage::Single(
            "uma convergência de ecos mostra os caminhos possíveis do mundo — ordem, harmonia, abnegação ou conquista solitária. Você pode canalizar parte da energia da Fenda."
        ),
        actions: vec![
            common::ignore_action(),
            Action {
                name: "Canalizar Convergência".to_string(),
                emoji: Some(Emoji::from_unicode("🔮")),
                consequences: vec![Consequence {
                    kind: ConsequenceKind::Rewards {
                        message: "a Fenda Primordial responde ao seu vínculo de linhagem!".to_string(),
                        iterations: 1,
                        items: vec![
                            (Probability::new(60), items::material::RIFT_ESSENCE, (1, 2)),
                            (Probability::new(35), items::consumable::PARTY_ELIXIR, (1, 1)),
                        ],
                        orbs: (150, 350),
                        xp: XpReward {
                            health: (35, 70),
                            strength: (35, 70),
                            intelligence: (70, 140),
                            knowledge: (80, 150),
                        },
                    },
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
    }
);
