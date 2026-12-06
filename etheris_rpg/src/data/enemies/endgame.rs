use etheris_data::items;

use crate::ImmunityKind;

use super::*;

make_enemy!(
    citadel_sentinel,
    Enemy {
        identifier: "citadel_sentinel",
        name: "Sentinela da Cidadela",
        base_probability: Probability::ALWAYS,
        brain: BrainKind::Simple,
        boss: None,
        regions: &[(WorldRegion::AmeliaCitadel, 6)],
        personalities: &[Personality::Courage, Personality::Calm],
        potential: EnemyPotential::High,
        immunities: BodyImmunities::new()
            .with_resistance(ImmunityKind::Physical, 0.5)
            .with_resistance(ImmunityKind::Cut, 0.4)
            .with_little_weakness(ImmunityKind::Electric),
        strength: 85,
        intelligence: 45,
        resistance: 1150,
        vitality: 520,
        ether: 90,
        weapon: None,
        allies: None,
        skills: vec![
            SkillKind::Charge,
            SkillKind::ResplendentPunch,
            SkillKind::DefensiveJump,
            SkillKind::SimpleCut,
        ],
        drop: EnemyReward {
            orbs: (160, 290),
            xp: (190, 320),
            items: vec![
                EnemyRewardItem {
                    amount: (1, 1),
                    item: items::material::AMELIA_CROWN_SHARD,
                    probability: Probability::new(40),
                },
                EnemyRewardItem {
                    amount: (1, 1),
                    item: items::consumable::CAMP_RATION,
                    probability: Probability::new(35),
                },
            ],
        },
    }
);

make_enemy!(
    shattered_archivist,
    Enemy {
        identifier: "shattered_archivist",
        name: "Arquivista Partido",
        base_probability: Probability::ALWAYS,
        brain: BrainKind::Simple,
        boss: None,
        regions: &[(WorldRegion::AmeliaCitadel, 5)],
        personalities: &[Personality::Intelligence, Personality::Calm],
        potential: EnemyPotential::High,
        immunities: BodyImmunities::new()
            .with_resistance(ImmunityKind::Ice, 0.45)
            .with_resistance(ImmunityKind::Electric, 0.35)
            .with_little_weakness(ImmunityKind::Cut),
        strength: 45,
        intelligence: 105,
        resistance: 1050,
        vitality: 480,
        ether: 180,
        weapon: None,
        allies: None,
        skills: vec![
            SkillKind::YinYang,
            SkillKind::IcyShot,
            SkillKind::FlamingBall,
            SkillKind::WoundHealing,
            SkillKind::Refresh,
        ],
        drop: EnemyReward {
            orbs: (180, 320),
            xp: (210, 340),
            items: vec![
                EnemyRewardItem {
                    amount: (1, 1),
                    item: items::material::AMELIA_CROWN_SHARD,
                    probability: Probability::new(45),
                },
                EnemyRewardItem {
                    amount: (1, 1),
                    item: items::consumable::PARTY_ELIXIR,
                    probability: Probability::new(25),
                },
            ],
        },
    }
);

make_enemy!(
    veil_warden,
    Enemy {
        identifier: "veil_warden",
        name: "Guardião do Véu",
        base_probability: Probability::ALWAYS,
        brain: BrainKind::Simple,
        boss: None,
        regions: &[(WorldRegion::AbnegationVeil, 6)],
        personalities: &[Personality::Calm, Personality::Arrogance],
        potential: EnemyPotential::High,
        immunities: BodyImmunities::new()
            .with_resistance(ImmunityKind::Poison, 0.8)
            .with_resistance(ImmunityKind::Ice, 0.4)
            .with_little_weakness(ImmunityKind::Fire),
        strength: 95,
        intelligence: 95,
        resistance: 1350,
        vitality: 620,
        ether: 160,
        weapon: None,
        allies: None,
        skills: vec![
            SkillKind::IcyShot,
            SkillKind::WaterJet,
            SkillKind::CyclonePush,
            SkillKind::MirrorDamage,
            SkillKind::InstinctiveReaction,
        ],
        drop: EnemyReward {
            orbs: (220, 380),
            xp: (260, 420),
            items: vec![
                EnemyRewardItem {
                    amount: (1, 1),
                    item: items::material::ABNEGATION_VEIL_CLOTH,
                    probability: Probability::new(45),
                },
                EnemyRewardItem {
                    amount: (1, 1),
                    item: items::consumable::CURE_TONIC,
                    probability: Probability::new(35),
                },
            ],
        },
    }
);

make_enemy!(
    abnegation_zealot,
    Enemy {
        identifier: "abnegation_zealot",
        name: "Zelote da Abnegação",
        base_probability: Probability::ALWAYS,
        brain: BrainKind::Simple,
        boss: None,
        regions: &[(WorldRegion::AbnegationVeil, 5)],
        personalities: &[Personality::Insanity, Personality::Aggressiveness],
        potential: EnemyPotential::High,
        immunities: BodyImmunities::new()
            .with_resistance(ImmunityKind::Fire, 0.5)
            .with_resistance(ImmunityKind::Cut, 0.3)
            .with_little_weakness(ImmunityKind::Water),
        strength: 70,
        intelligence: 120,
        resistance: 1280,
        vitality: 640,
        ether: 200,
        weapon: None,
        allies: None,
        skills: vec![
            SkillKind::FlamingBall,
            SkillKind::ThermalFists,
            SkillKind::ElectricSlap,
            SkillKind::Overcoming,
            SkillKind::WoundHealing,
        ],
        drop: EnemyReward {
            orbs: (240, 400),
            xp: (280, 440),
            items: vec![
                EnemyRewardItem {
                    amount: (1, 1),
                    item: items::material::ABNEGATION_VEIL_CLOTH,
                    probability: Probability::new(50),
                },
                EnemyRewardItem {
                    amount: (1, 1),
                    item: items::consumable::PARTY_ELIXIR,
                    probability: Probability::new(30),
                },
            ],
        },
    }
);

make_enemy!(
    rift_stalker,
    Enemy {
        identifier: "rift_stalker",
        name: "Espreitador da Fenda",
        base_probability: Probability::ALWAYS,
        brain: BrainKind::Simple,
        boss: None,
        regions: &[(WorldRegion::PrimordialRift, 6)],
        personalities: &[Personality::Courage, Personality::Insanity],
        potential: EnemyPotential::High,
        immunities: BodyImmunities::new()
            .with_resistance(ImmunityKind::Cut, 0.5)
            .with_resistance(ImmunityKind::Electric, 0.5)
            .with_little_weakness(ImmunityKind::Ice),
        strength: 115,
        intelligence: 110,
        resistance: 1450,
        vitality: 700,
        ether: 180,
        weapon: None,
        allies: None,
        skills: vec![
            SkillKind::SimpleCut,
            SkillKind::IcyShot,
            SkillKind::CyclonePush,
            SkillKind::DefensiveJump,
            SkillKind::AtomicHollow,
        ],
        drop: EnemyReward {
            orbs: (260, 440),
            xp: (310, 480),
            items: vec![
                EnemyRewardItem {
                    amount: (1, 1),
                    item: items::material::RIFT_ESSENCE,
                    probability: Probability::new(50),
                },
                EnemyRewardItem {
                    amount: (1, 1),
                    item: items::consumable::CURE_TONIC,
                    probability: Probability::new(35),
                },
            ],
        },
    }
);

make_enemy!(
    primordial_colossus,
    Enemy {
        identifier: "primordial_colossus",
        name: "Colosso Primordial",
        base_probability: Probability::new(65),
        brain: BrainKind::Simple,
        boss: None,
        regions: &[(WorldRegion::PrimordialRift, 4)],
        personalities: &[Personality::Arrogance, Personality::Courage],
        potential: EnemyPotential::VeryHigh,
        immunities: BodyImmunities::new()
            .with_resistance(ImmunityKind::Physical, 0.65)
            .with_resistance(ImmunityKind::Fire, 0.45)
            .with_resistance(ImmunityKind::Ice, 0.45)
            .with_little_weakness(ImmunityKind::Electric),
        strength: 135,
        intelligence: 95,
        resistance: 1850,
        vitality: 900,
        ether: 140,
        weapon: None,
        allies: None,
        skills: vec![
            SkillKind::Earthquake,
            SkillKind::ResplendentPunch,
            SkillKind::Suplex,
            SkillKind::Charge,
            SkillKind::AtomicHollow,
            SkillKind::Intimidation,
        ],
        drop: EnemyReward {
            orbs: (340, 560),
            xp: (390, 620),
            items: vec![
                EnemyRewardItem {
                    amount: (1, 2),
                    item: items::material::RIFT_ESSENCE,
                    probability: Probability::new(65),
                },
                EnemyRewardItem {
                    amount: (1, 1),
                    item: items::consumable::PARTY_ELIXIR,
                    probability: Probability::new(40),
                },
            ],
        },
    }
);
