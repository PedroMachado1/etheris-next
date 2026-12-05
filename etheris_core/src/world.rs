use std::fmt::Display;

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
}

impl BiomeKind {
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
}

impl RegionId {
    pub const ALL: [RegionId; 15] = [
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
            _ => 0.0,
        }
    }
}

impl Display for RegionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}
