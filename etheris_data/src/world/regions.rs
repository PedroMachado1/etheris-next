use std::fmt::Display;

use etheris_macros::List;
use serde::{Deserialize, Serialize};

use crate::ShopItem;

use super::city_shops;

#[derive(
    List, Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum WorldRegion {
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

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RegionKind {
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

impl Display for RegionKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Plains => f.write_str("Planície"),
            Self::Forest => f.write_str("Floresta"),
            Self::Swamp => f.write_str("Pântano"),
            Self::Desert => f.write_str("Deserto"),
            Self::EtherealForest => f.write_str("Floresta Etérea"),
            Self::City => f.write_str("Cidade"),
            Self::Mountains => f.write_str("Montanhas"),
            Self::Savannah => f.write_str("Savana"),
            Self::Tundra => f.write_str("Tundra"),
            Self::Citadel => f.write_str("Cidadela"),
            Self::Rift => f.write_str("Fenda Etérea"),
        }
    }
}

impl RegionKind {
    pub const fn emoji_str(&self) -> &'static str {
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

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RegionNeighbors {
    pub up: Option<WorldRegion>,
    pub left: Option<WorldRegion>,
    pub right: Option<WorldRegion>,
    pub down: Option<WorldRegion>,
}

impl Display for WorldRegion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Greenagis => f.write_str("Greenagis"),
            Self::Emerelis => f.write_str("Emerelis"),
            Self::Gloomwood => f.write_str("Gloomwood"),
            Self::Metrolis => f.write_str("Metrolis"),
            Self::Mudland => f.write_str("Mudland"),
            Self::Murkswamp => f.write_str("Murkswamp"),
            Self::Sunreach => f.write_str("Sunreach"),
            Self::Tenypt => f.write_str("Tenypt"),
            Self::Ethergrove => f.write_str("Ethergrove"),
            Self::Starbreeze => f.write_str("Starbreeze"),
            Self::SwordTown => f.write_str("Sword Town"),
            Self::Sandywater => f.write_str("Sandywater"),
            Self::Midgrass => f.write_str("Midgrass"),
            Self::Wornpeaks => f.write_str("Wornpeaks"),
            Self::Icefields => f.write_str("Icefields"),
            Self::AmeliaCitadel => f.write_str("Cidadela de Amelia"),
            Self::AbnegationVeil => f.write_str("Véu da Abnegação"),
            Self::PrimordialRift => f.write_str("Fenda Primordial"),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RegionData {
    pub kind: RegionKind,
    pub first_travel_price: i64,
    pub after_travel_price: i64,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct RegionCity {
    pub sell_multiplier: f32,
    pub wage: (i64, i64),
    pub work_strength_xp_gain: (u32, u32),
    pub work_health_xp_gain: (u32, u32),
    pub work_intelligence_xp_gain: (u32, u32),
    pub work_ap_cost: u32,
    pub shop_items: Vec<ShopItem>,
}

impl WorldRegion {
    pub const fn data(&self) -> RegionData {
        match self {
            Self::Greenagis => RegionData {
                kind: RegionKind::Plains,
                first_travel_price: 100,
                after_travel_price: 0,
            },
            Self::Emerelis => RegionData {
                kind: RegionKind::Plains,
                first_travel_price: 300,
                after_travel_price: 150,
            },
            Self::Gloomwood => RegionData {
                kind: RegionKind::Forest,
                first_travel_price: 500,
                after_travel_price: 200,
            },
            Self::Metrolis => RegionData {
                kind: RegionKind::City,
                first_travel_price: 800,
                after_travel_price: 100,
            },
            Self::Mudland => RegionData {
                kind: RegionKind::Forest,
                first_travel_price: 800,
                after_travel_price: 300,
            },
            Self::Murkswamp => RegionData {
                kind: RegionKind::Swamp,
                first_travel_price: 1100,
                after_travel_price: 450,
            },
            Self::Sunreach => RegionData {
                kind: RegionKind::Savannah,
                first_travel_price: 1300,
                after_travel_price: 550,
            },
            Self::Tenypt => RegionData {
                kind: RegionKind::Desert,
                first_travel_price: 1200,
                after_travel_price: 600,
            },
            Self::Ethergrove => RegionData {
                kind: RegionKind::EtherealForest,
                first_travel_price: 1500,
                after_travel_price: 800,
            },
            Self::Starbreeze => RegionData {
                kind: RegionKind::EtherealForest,
                first_travel_price: 1800,
                after_travel_price: 800,
            },
            Self::SwordTown => RegionData {
                kind: RegionKind::City,
                first_travel_price: 2000,
                after_travel_price: 500,
            },
            Self::Sandywater => RegionData {
                kind: RegionKind::Desert,
                first_travel_price: 2000,
                after_travel_price: 500,
            },
            Self::Midgrass => RegionData {
                kind: RegionKind::Plains,
                first_travel_price: 2500,
                after_travel_price: 750,
            },
            Self::Wornpeaks => RegionData {
                kind: RegionKind::Mountains,
                first_travel_price: 3500,
                after_travel_price: 1000,
            },
            Self::Icefields => RegionData {
                kind: RegionKind::Tundra,
                first_travel_price: 3000,
                after_travel_price: 600,
            },
            Self::AmeliaCitadel => RegionData {
                kind: RegionKind::Citadel,
                first_travel_price: 4500,
                after_travel_price: 1200,
            },
            Self::AbnegationVeil => RegionData {
                kind: RegionKind::Rift,
                first_travel_price: 5200,
                after_travel_price: 1500,
            },
            Self::PrimordialRift => RegionData {
                kind: RegionKind::Rift,
                first_travel_price: 6500,
                after_travel_price: 1800,
            },
        }
    }

    pub const fn kind(&self) -> RegionKind {
        self.data().kind
    }

    pub fn city(&self) -> Option<RegionCity> {
        match self {
            Self::Metrolis => Some(RegionCity {
                sell_multiplier: 0.8,
                wage: (10, 30),
                work_ap_cost: 1,
                work_health_xp_gain: (2, 6),
                work_strength_xp_gain: (3, 7),
                work_intelligence_xp_gain: (1, 4),
                shop_items: city_shops::METROLIS.to_vec(),
            }),
            Self::SwordTown => Some(RegionCity {
                sell_multiplier: 1.2,
                wage: (25, 60),
                work_ap_cost: 2,
                work_health_xp_gain: (6, 10),
                work_strength_xp_gain: (8, 12),
                work_intelligence_xp_gain: (5, 8),
                shop_items: city_shops::SWORD_TOWN.to_vec(),
            }),
            _ => None,
        }
    }

    pub fn neighbors(&self) -> RegionNeighbors {
        use WorldRegion::*;

        match self {
            Greenagis => RegionNeighbors {
                up: Some(Mudland),
                left: Some(Murkswamp),
                right: Some(Gloomwood),
                down: Some(Emerelis),
            },

            Emerelis => RegionNeighbors {
                up: Some(Greenagis),
                left: Some(Ethergrove),
                right: Some(Metrolis),
                down: None,
            },

            Gloomwood => RegionNeighbors {
                up: Some(Sunreach),
                left: Some(Greenagis),
                right: Some(Starbreeze),
                down: Some(Metrolis),
            },

            Metrolis => RegionNeighbors {
                up: Some(Gloomwood),
                left: Some(Emerelis),
                right: Some(Icefields),
                down: None,
            },

            Mudland => RegionNeighbors {
                up: None,
                left: Some(SwordTown),
                right: Some(Sunreach),
                down: Some(Greenagis),
            },

            Murkswamp => RegionNeighbors {
                up: Some(SwordTown),
                left: Some(Sandywater),
                right: Some(Greenagis),
                down: Some(Ethergrove),
            },

            Sunreach => RegionNeighbors {
                up: None,
                left: Some(Mudland),
                right: Some(Tenypt),
                down: Some(Gloomwood),
            },

            Tenypt => RegionNeighbors {
                up: None,
                left: Some(Sunreach),
                right: None,
                down: Some(Starbreeze),
            },

            Ethergrove => RegionNeighbors {
                up: Some(Murkswamp),
                left: Some(Wornpeaks),
                right: Some(Emerelis),
                down: None,
            },

            Starbreeze => RegionNeighbors {
                up: Some(Tenypt),
                left: Some(Gloomwood),
                right: None,
                down: Some(Icefields),
            },

            SwordTown => RegionNeighbors {
                up: None,
                left: Some(Midgrass),
                right: Some(Mudland),
                down: Some(Murkswamp),
            },

            Sandywater => RegionNeighbors {
                up: Some(Midgrass),
                left: None,
                right: Some(Murkswamp),
                down: Some(Wornpeaks),
            },

            Midgrass => RegionNeighbors {
                up: None,
                left: None,
                right: Some(SwordTown),
                down: Some(Sandywater),
            },

            Wornpeaks => RegionNeighbors {
                up: Some(Sandywater),
                left: None,
                right: Some(Ethergrove),
                down: Some(AmeliaCitadel),
            },

            Icefields => RegionNeighbors {
                up: Some(Starbreeze),
                left: Some(Metrolis),
                right: None,
                down: Some(AbnegationVeil),
            },

            AmeliaCitadel => RegionNeighbors {
                up: Some(Wornpeaks),
                left: None,
                right: Some(PrimordialRift),
                down: None,
            },

            AbnegationVeil => RegionNeighbors {
                up: Some(Icefields),
                left: Some(PrimordialRift),
                right: None,
                down: None,
            },

            PrimordialRift => RegionNeighbors {
                up: None,
                left: Some(AmeliaCitadel),
                right: Some(AbnegationVeil),
                down: None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashSet, VecDeque};

    use super::*;

    fn check_neighbors_consistency(
        region: WorldRegion,
        direction_fn: fn(&RegionNeighbors) -> Option<WorldRegion>,
        opposite_direction_fn: fn(&RegionNeighbors) -> Option<WorldRegion>,
        direction_str: &str,
        opposite_direction_str: &str,
    ) {
        if let Some(neighbor_region) = direction_fn(&region.neighbors()) {
            let neighbor_opposite_region = opposite_direction_fn(&neighbor_region.neighbors())
                .unwrap_or_else(|| {
                    panic!(
                        "Asymmetric neighbor relationship: {} {} is {}, but {} {} is None",
                        region,
                        direction_str,
                        neighbor_region,
                        neighbor_region,
                        opposite_direction_str
                    )
                });
            assert_eq!(
                region,
                neighbor_opposite_region,
                "Invalid neighbor relationship: {} {} is {}, but {} {} is not {}",
                region,
                direction_str,
                neighbor_region,
                neighbor_region,
                opposite_direction_str,
                region
            );
        }
    }

    #[test]
    fn test_region_neighbors() {
        // Iterate through each WorldRegion
        for &region in WorldRegion::LIST.iter() {
            // Check left and right consistency
            check_neighbors_consistency(region, |n| n.left, |n| n.right, "left", "right");
            check_neighbors_consistency(region, |n| n.right, |n| n.left, "right", "left");

            // Check up and down consistency
            check_neighbors_consistency(region, |n| n.up, |n| n.down, "up", "down");
            check_neighbors_consistency(region, |n| n.down, |n| n.up, "down", "up");
        }
    }

    #[test]
    fn test_all_18_regions_connected_and_metadata() {
        assert_eq!(WorldRegion::LIST.len(), 18);
        assert_eq!(RegionKind::Citadel.to_string(), "Cidadela");
        assert_eq!(RegionKind::Citadel.emoji_str(), "🏛️");
        assert_eq!(RegionKind::Rift.to_string(), "Fenda Etérea");
        assert_eq!(RegionKind::Rift.emoji_str(), "🌀");

        assert_eq!(WorldRegion::AmeliaCitadel.to_string(), "Cidadela de Amelia");
        assert_eq!(WorldRegion::AmeliaCitadel.kind(), RegionKind::Citadel);
        assert_eq!(WorldRegion::AbnegationVeil.to_string(), "Véu da Abnegação");
        assert_eq!(WorldRegion::AbnegationVeil.kind(), RegionKind::Rift);
        assert_eq!(WorldRegion::PrimordialRift.to_string(), "Fenda Primordial");
        assert_eq!(WorldRegion::PrimordialRift.kind(), RegionKind::Rift);

        let mut visited = HashSet::new();
        let mut queue = VecDeque::from([WorldRegion::Greenagis]);
        while let Some(region) = queue.pop_front() {
            if !visited.insert(region) {
                continue;
            }
            let n = region.neighbors();
            for next in [n.up, n.down, n.left, n.right].into_iter().flatten() {
                if !visited.contains(&next) {
                    queue.push_back(next);
                }
            }
        }
        assert_eq!(visited.len(), WorldRegion::LIST.len());
    }
}
