use std::fmt::Display;

use etheris_common::clear_string;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BiomeKind {
    Plains,
    Forest,
    Swamp,
    Desert,
    EtherealForest,
    City,
    Mountains,
    Savannah,
    Tundra,
    Citadel,
    Rift,
}

impl BiomeKind {
    pub const ALL: [Self; 11] = [
        Self::Plains,
        Self::Forest,
        Self::Swamp,
        Self::Desert,
        Self::EtherealForest,
        Self::City,
        Self::Mountains,
        Self::Savannah,
        Self::Tundra,
        Self::Citadel,
        Self::Rift,
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Plains => "Planície",
            Self::Forest => "Floresta",
            Self::Swamp => "Pântano",
            Self::Desert => "Deserto",
            Self::EtherealForest => "Floresta Etérea",
            Self::City => "Cidade",
            Self::Mountains => "Montanhas",
            Self::Savannah => "Savana",
            Self::Tundra => "Tundra",
            Self::Citadel => "Cidadela",
            Self::Rift => "Fenda Etérea",
        }
    }

    pub const fn emoji(self) -> &'static str {
        match self {
            Self::Plains => "🍃",
            Self::Forest => "🌳",
            Self::Swamp => "☘️",
            Self::Desert => "🏜️",
            Self::EtherealForest => "🎄",
            Self::City => "🏙️",
            Self::Mountains => "⛰️",
            Self::Savannah => "🌳",
            Self::Tundra => "🌫️",
            Self::Citadel => "🏛️",
            Self::Rift => "🌀",
        }
    }
}

impl Display for BiomeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RegionId {
    Greenagis,
    Emerelis,
    Gloomwood,
    Metrolis,
    Mudland,
    Murkswamp,
    Sunreach,
    Tenypt,
    Ethergrove,
    Starbreeze,
    Icefields,
    SwordTown,
    Sandywater,
    Midgrass,
    Wornpeaks,
    AmeliaCitadel,
    AbnegationVeil,
    PrimordialRift,
}

impl RegionId {
    pub const ALL: [RegionId; 18] = [
        Self::Greenagis,
        Self::Emerelis,
        Self::Gloomwood,
        Self::Metrolis,
        Self::Mudland,
        Self::Murkswamp,
        Self::Sunreach,
        Self::Tenypt,
        Self::Ethergrove,
        Self::Starbreeze,
        Self::Icefields,
        Self::SwordTown,
        Self::Sandywater,
        Self::Midgrass,
        Self::Wornpeaks,
        Self::AmeliaCitadel,
        Self::AbnegationVeil,
        Self::PrimordialRift,
    ];

    pub const fn biome(self) -> BiomeKind {
        match self {
            Self::Greenagis | Self::Emerelis | Self::Midgrass => BiomeKind::Plains,
            Self::Gloomwood | Self::Mudland => BiomeKind::Forest,
            Self::Metrolis | Self::SwordTown => BiomeKind::City,
            Self::Murkswamp => BiomeKind::Swamp,
            Self::Sunreach => BiomeKind::Savannah,
            Self::Tenypt | Self::Sandywater => BiomeKind::Desert,
            Self::Ethergrove | Self::Starbreeze => BiomeKind::EtherealForest,
            Self::Wornpeaks => BiomeKind::Mountains,
            Self::Icefields => BiomeKind::Tundra,
            Self::AmeliaCitadel => BiomeKind::Citadel,
            Self::AbnegationVeil | Self::PrimordialRift => BiomeKind::Rift,
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Greenagis => "Greenagis",
            Self::Emerelis => "Emerelis",
            Self::Gloomwood => "Gloomwood",
            Self::Metrolis => "Metrolis",
            Self::Mudland => "Mudland",
            Self::Murkswamp => "Murkswamp",
            Self::Sunreach => "Sunreach",
            Self::Tenypt => "Tenypt",
            Self::Ethergrove => "Ethergrove",
            Self::Starbreeze => "Starbreeze",
            Self::Icefields => "Icefields",
            Self::SwordTown => "Sword Town",
            Self::Sandywater => "Sandywater",
            Self::Midgrass => "Midgrass",
            Self::Wornpeaks => "Wornpeaks",
            Self::AmeliaCitadel => "Cidadela de Amelia",
            Self::AbnegationVeil => "Véu da Abnegação",
            Self::PrimordialRift => "Fenda Primordial",
        }
    }

    pub fn from_str_flexible(input: &str) -> Option<Self> {
        let norm = clear_string(input.trim()).replace(['-', '_'], " ");
        match norm.as_str() {
            "greenagis" => Some(Self::Greenagis),
            "emerelis" => Some(Self::Emerelis),
            "gloomwood" => Some(Self::Gloomwood),
            "metrolis" => Some(Self::Metrolis),
            "mudland" => Some(Self::Mudland),
            "murkswamp" => Some(Self::Murkswamp),
            "sunreach" => Some(Self::Sunreach),
            "tenypt" => Some(Self::Tenypt),
            "ethergrove" => Some(Self::Ethergrove),
            "starbreeze" => Some(Self::Starbreeze),
            "icefields" => Some(Self::Icefields),
            "sword town" | "swordtown" => Some(Self::SwordTown),
            "sandywater" => Some(Self::Sandywater),
            "midgrass" => Some(Self::Midgrass),
            "wornpeaks" => Some(Self::Wornpeaks),
            "amelia citadel" | "ameliacitadel" | "cidadela de amelia" | "cidadela" | "amelia" => {
                Some(Self::AmeliaCitadel)
            }
            "abnegation veil" | "abnegationveil" | "veu da abnegacao" | "veu" | "abnegacao" => {
                Some(Self::AbnegationVeil)
            }
            "primordial rift" | "primordialrift" | "fenda primordial" | "fenda" => {
                Some(Self::PrimordialRift)
            }
            _ => None,
        }
    }

    pub const fn recommended_pl(self) -> i64 {
        match self {
            Self::Greenagis => 10,
            Self::Emerelis => 25,
            Self::Metrolis => 30,
            Self::Gloomwood => 55,
            Self::Mudland => 75,
            Self::Murkswamp => 120,
            Self::Sunreach => 140,
            Self::SwordTown => 200,
            Self::Tenypt => 220,
            Self::Sandywater => 260,
            Self::Midgrass => 280,
            Self::Wornpeaks => 300,
            Self::Ethergrove => 380,
            Self::Icefields => 420,
            Self::Starbreeze => 520,
            Self::AmeliaCitadel => 650,
            Self::AbnegationVeil => 780,
            Self::PrimordialRift => 900,
        }
    }

    pub const fn scene_asset_key(self) -> &'static str {
        match self {
            Self::Greenagis | Self::Emerelis | Self::Midgrass => "plains",
            Self::Gloomwood | Self::Mudland => "forest",
            Self::Murkswamp => "swamp",
            Self::Sunreach => "savannah",
            Self::Tenypt | Self::Sandywater => "desert",
            Self::Wornpeaks => "mountains",
            Self::Icefields => "tundra",
            Self::Ethergrove | Self::Starbreeze => "ethereal_forest",
            Self::Metrolis | Self::SwordTown => "city",
            Self::AmeliaCitadel => "citadel",
            Self::AbnegationVeil | Self::PrimordialRift => "dungeon_rift",
        }
    }

    pub const fn world_coords(self) -> (i32, i32) {
        match self {
            Self::Midgrass => (0, 0),
            Self::SwordTown => (1, 0),
            Self::Mudland => (2, 0),
            Self::Sunreach => (3, 0),
            Self::Tenypt => (4, 0),
            Self::Sandywater => (0, 1),
            Self::Murkswamp => (1, 1),
            Self::Greenagis => (2, 1),
            Self::Gloomwood => (3, 1),
            Self::Starbreeze => (4, 1),
            Self::Wornpeaks => (0, 2),
            Self::Ethergrove => (1, 2),
            Self::Emerelis => (2, 2),
            Self::Metrolis => (3, 2),
            Self::Icefields => (4, 2),
            Self::AmeliaCitadel => (0, 3),
            Self::PrimordialRift => (2, 3),
            Self::AbnegationVeil => (4, 3),
        }
    }

    pub const fn is_city(self) -> bool {
        matches!(self, Self::Metrolis | Self::SwordTown)
    }

    pub const fn city_production_speed_bonus(self) -> f64 {
        match self {
            Self::Metrolis => 0.10,
            Self::SwordTown => 0.15,
            _ => 0.0,
        }
    }

    pub const fn city_production_preservation_bonus(self) -> f64 {
        match self {
            Self::Metrolis => 0.05,
            Self::SwordTown => 0.08,
            _ => 0.0,
        }
    }

    pub const fn astrology_speed_bonus(self) -> f64 {
        match self {
            Self::Ethergrove | Self::Starbreeze => 0.15,
            Self::AbnegationVeil | Self::PrimordialRift => 0.20,
            _ => 0.0,
        }
    }
}

impl Display for RegionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn test_all_18_regions_metadata_and_unique_coords() {
        assert_eq!(RegionId::ALL.len(), 18);
        assert_eq!(BiomeKind::ALL.len(), 11);

        let mut coords = HashSet::new();
        for region in RegionId::ALL {
            assert!(
                coords.insert(region.world_coords()),
                "Duplicate world coords for {:?}",
                region
            );
            assert!(region.recommended_pl() > 0);
            assert!(!region.scene_asset_key().is_empty());
            assert_eq!(
                RegionId::from_str_flexible(region.display_name()),
                Some(region)
            );
        }

        assert_eq!(RegionId::AmeliaCitadel.biome(), BiomeKind::Citadel);
        assert_eq!(RegionId::AbnegationVeil.biome(), BiomeKind::Rift);
        assert_eq!(RegionId::PrimordialRift.biome(), BiomeKind::Rift);
        assert_eq!(
            RegionId::from_str_flexible("veu da abnegacao"),
            Some(RegionId::AbnegationVeil)
        );
        assert_eq!(
            RegionId::from_str_flexible("fenda primordial"),
            Some(RegionId::PrimordialRift)
        );
    }
}
