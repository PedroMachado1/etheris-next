use axum::{
    extract::{Query, State},
    Json,
};
use etheris_common::clear_string;
use etheris_data::world::regions::WorldRegion;
use etheris_database::character_model::CharacterModel;
use serde::{Deserialize, Serialize};

use crate::{
    error::{map_db_error, ApiError},
    state::AppState,
};

const ALL_WORLD_REGIONS: [WorldRegion; 15] = [
    WorldRegion::Greenagis,
    WorldRegion::Emerelis,
    WorldRegion::Gloomwood,
    WorldRegion::Metrolis,
    WorldRegion::Mudland,
    WorldRegion::Murkswamp,
    WorldRegion::Sunreach,
    WorldRegion::Tenypt,
    WorldRegion::Ethergrove,
    WorldRegion::Starbreeze,
    WorldRegion::Icefields,
    WorldRegion::SwordTown,
    WorldRegion::Sandywater,
    WorldRegion::Midgrass,
    WorldRegion::Wornpeaks,
];

fn region_key(region: WorldRegion) -> String {
    clear_string(&region.to_string()).replace(' ', "_")
}

fn parse_region_filter(raw: &str) -> Option<WorldRegion> {
    let norm = clear_string(raw.trim()).replace(['-', ' '], "_");
    ALL_WORLD_REGIONS.into_iter().find(|&r| {
        region_key(r) == norm
            || clear_string(&r.to_string()).replace(' ', "") == norm.replace('_', "")
    })
}

#[derive(Deserialize)]
pub struct RankingsQuery {
    pub region: Option<String>,
    pub limit: Option<i64>,
}

#[derive(Serialize)]
pub struct RegionOptionDto {
    pub key: String,
    pub label: String,
}

#[derive(Serialize)]
pub struct RankingEntryDto {
    pub rank: usize,
    pub name: String,
    pub pl: i64,
    pub orbs: i64,
    pub generation: u32,
    pub region: String,
    pub age: i32,
}

#[derive(Serialize)]
pub struct RankingsResponse {
    pub region: String,
    pub available_regions: Vec<RegionOptionDto>,
    pub pl_ranking: Vec<RankingEntryDto>,
    pub orbs_ranking: Vec<RankingEntryDto>,
}

fn map_entries(models: Vec<CharacterModel>) -> Vec<RankingEntryDto> {
    models
        .into_iter()
        .enumerate()
        .map(|(idx, ch)| RankingEntryDto {
            rank: idx + 1,
            name: ch.name.clone(),
            pl: ch.pl,
            orbs: ch.orbs,
            generation: ch.generation,
            region: ch.region.to_string(),
            age: ch.age(),
        })
        .collect()
}

pub async fn get_rankings(
    State(state): State<AppState>,
    Query(query): Query<RankingsQuery>,
) -> Result<Json<RankingsResponse>, ApiError> {
    let limit = query.limit.unwrap_or(10).clamp(1, 50);
    let region_raw = query
        .region
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("global"));

    let (selected_region_key, pl_models, orbs_models) = match region_raw {
        None => {
            let pl = state
                .db
                .characters()
                .get_global_pl_ranking(limit)
                .await
                .map_err(map_db_error)?;
            let orbs = state
                .db
                .characters()
                .get_global_orbs_ranking(limit)
                .await
                .map_err(map_db_error)?;
            ("global".to_string(), pl, orbs)
        }
        Some(raw) => {
            let region = parse_region_filter(raw).ok_or_else(|| {
                ApiError::BadRequest(format!("Região desconhecida para ranking: '{raw}'."))
            })?;
            let pl = state
                .db
                .characters()
                .get_pl_ranking(region)
                .await
                .map_err(map_db_error)?;
            let orbs = state
                .db
                .characters()
                .get_orbs_ranking(region)
                .await
                .map_err(map_db_error)?;
            (region_key(region), pl, orbs)
        }
    };

    let mut available_regions = vec![RegionOptionDto {
        key: "global".to_string(),
        label: "Global".to_string(),
    }];
    for r in ALL_WORLD_REGIONS {
        available_regions.push(RegionOptionDto {
            key: region_key(r),
            label: r.to_string(),
        });
    }

    Ok(Json(RankingsResponse {
        region: selected_region_key,
        available_regions,
        pl_ranking: map_entries(pl_models),
        orbs_ranking: map_entries(orbs_models),
    }))
}
