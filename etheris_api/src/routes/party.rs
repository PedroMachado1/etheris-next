use axum::{extract::State, Json};
use etheris_core::{
    check_companion_unlock, CombatStyle, PartyMemberOrigin, PartyRow, ALL_COMPANIONS,
};
use etheris_database::{
    character_model::CharacterModel,
    equipment_service::boss_kind_to_key,
    session_service::{
        dismiss_party_member, heal_party, recruit_companion, recruit_lineage_echo, swap_party_slots,
    },
};
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    error::{map_session_error, ApiError},
    routes::{
        build_cockpit_with_character,
        cockpit::{build_party_state_dto, CockpitResponse, PartyStateDto},
        require_alive_character_and_account, skill_metadata,
    },
    state::AppState,
};

#[derive(Serialize)]
pub struct CompanionCatalogDto {
    pub id: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub style: CombatStyle,
    pub preferred_row: PartyRow,
    pub starting_region: String,
    pub starting_region_name: &'static str,
    pub lore: &'static str,
    pub skills: Vec<String>,
    pub base_resistance: i32,
    pub base_vitality: i32,
    pub base_ether: i32,
    pub base_attack: i32,
    pub base_defense: i32,
    pub recruit_cost_orbs: i64,
    pub faction_affinity: Option<&'static str>,
    pub portrait_url: String,
    pub unlocked: bool,
    pub unlock_reason: String,
    pub recruited: bool,
    pub in_party: bool,
}

#[derive(Serialize)]
pub struct FallenEchoOptionDto {
    pub character_id: String,
    pub name: String,
    pub generation: u32,
    pub power_level: i64,
    pub style: CombatStyle,
    pub skills: Vec<String>,
    pub appearance_summary: Option<String>,
    pub summon_cost_orbs: i64,
    pub in_party: bool,
    pub summoned_before: bool,
}

#[derive(Serialize)]
pub struct PartyOverviewResponse {
    pub party: PartyStateDto,
    pub companions: Vec<CompanionCatalogDto>,
    pub fallen_echoes: Vec<FallenEchoOptionDto>,
    pub orbs: i64,
    pub current_region: String,
}

#[derive(Serialize)]
pub struct PartyActionResponse {
    pub message: String,
    pub party: PartyOverviewResponse,
    pub cockpit: CockpitResponse,
}

#[derive(Debug, Deserialize)]
pub struct RecruitCompanionRequest {
    pub companion_id: String,
}

#[derive(Debug, Deserialize)]
pub struct SummonEchoRequest {
    pub fallen_character_id: String,
    #[serde(default)]
    pub row: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SwapPartyRequest {
    pub member_id: String,
    #[serde(default)]
    pub target_slot: Option<u8>,
    #[serde(default)]
    pub row: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DismissPartyRequest {
    pub member_id: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct HealPartyRequest {
    #[serde(default)]
    pub member_id: Option<String>,
}

fn parse_party_row(raw: &str) -> Result<PartyRow, ApiError> {
    PartyRow::from_str_flexible(raw).ok_or_else(|| {
        ApiError::BadRequest(format!(
            "Posição `{raw}` inválida. Use Frontline ou Backline."
        ))
    })
}

pub fn build_party_overview(
    character: &CharacterModel,
    account: &etheris_core::AccountState,
) -> PartyOverviewResponse {
    let defeated_bosses: Vec<String> = character
        .defeated_bosses
        .iter()
        .map(|b| boss_kind_to_key(*b).to_string())
        .collect();

    let companions = ALL_COMPANIONS
        .iter()
        .map(|c| {
            let unlock = check_companion_unlock(account, c, &defeated_bosses);
            let recruited = character
                .party
                .recruited_companions
                .iter()
                .any(|id| id == c.id);
            let in_party = character.party.members.iter().any(|m| {
                matches!(&m.origin, PartyMemberOrigin::Companion { companion_id } if companion_id == c.id)
            });

            CompanionCatalogDto {
                id: c.id,
                name: c.name,
                title: c.title,
                style: c.style,
                preferred_row: c.preferred_row,
                starting_region: format!("{:?}", c.starting_region),
                starting_region_name: c.starting_region.display_name(),
                lore: c.lore,
                skills: c
                    .skills
                    .iter()
                    .map(|sk| skill_metadata(sk).display_name)
                    .collect(),
                base_resistance: c.base_resistance,
                base_vitality: c.base_vitality,
                base_ether: c.base_ether,
                base_attack: c.base_attack,
                base_defense: c.base_defense,
                recruit_cost_orbs: c.recruit_cost_orbs,
                faction_affinity: c.faction_affinity.map(|f| f.key()),
                portrait_url: format!("/assets/portraits/{}.png", c.id),
                unlocked: unlock.unlocked,
                unlock_reason: unlock.reason,
                recruited,
                in_party,
            }
        })
        .collect();

    let fallen_echoes = account
        .fallen_characters
        .iter()
        .rev()
        .map(|f| {
            let in_party = character.party.members.iter().any(|m| {
                matches!(
                    &m.origin,
                    PartyMemberOrigin::LineageEcho { fallen_character_id, .. } if fallen_character_id == &f.character_id
                )
            });
            FallenEchoOptionDto {
                character_id: f.character_id.clone(),
                name: f.name.clone(),
                generation: f.generation,
                power_level: f.power_level,
                style: f.style,
                skills: f
                    .skills
                    .iter()
                    .map(|sk| skill_metadata(sk).display_name)
                    .collect(),
                appearance_summary: f.appearance_summary.clone(),
                summon_cost_orbs: 0,
                in_party,
                summoned_before: in_party,
            }
        })
        .collect();

    PartyOverviewResponse {
        party: build_party_state_dto(character),
        companions,
        fallen_echoes,
        orbs: character.orbs,
        current_region: character.region.to_string(),
    }
}

pub async fn get_party(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<PartyOverviewResponse>, ApiError> {
    let (character, account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    Ok(Json(build_party_overview(&character, &account.state)))
}

pub async fn post_party_recruit(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<RecruitCompanionRequest>,
) -> Result<Json<PartyActionResponse>, ApiError> {
    let outcome = recruit_companion(&state.db, &user.user_id, &body.companion_id)
        .await
        .map_err(map_session_error)?;

    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(crate::error::map_db_error)?;

    let party = build_party_overview(&outcome.character, &account.state);
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;

    let message = if outcome.cost_paid > 0 {
        format!(
            "🤝 {} entrou no seu grupo (-{} ◎).",
            outcome.companion_name, outcome.cost_paid
        )
    } else {
        format!("🤝 {} reingressou no seu grupo.", outcome.companion_name)
    };

    Ok(Json(PartyActionResponse {
        message,
        party,
        cockpit,
    }))
}

pub async fn post_party_summon_echo(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<SummonEchoRequest>,
) -> Result<Json<PartyActionResponse>, ApiError> {
    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(crate::error::map_db_error)?;

    let row = match body.row.as_deref() {
        Some(raw) => parse_party_row(raw)?,
        None => account
            .state
            .fallen_characters
            .iter()
            .find(|f| f.character_id == body.fallen_character_id)
            .map(|f| match f.style {
                CombatStyle::Melee => PartyRow::Frontline,
                CombatStyle::Ranged | CombatStyle::Ether => PartyRow::Backline,
            })
            .unwrap_or(PartyRow::Frontline),
    };

    let outcome = recruit_lineage_echo(&state.db, &user.user_id, &body.fallen_character_id, row)
        .await
        .map_err(map_session_error)?;

    let party = build_party_overview(&outcome.character, &account.state);
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;

    Ok(Json(PartyActionResponse {
        message: format!(
            "👻 Eco Ancestral invocado na {}!",
            outcome.row.display_name()
        ),
        party,
        cockpit,
    }))
}

pub async fn post_party_swap(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<SwapPartyRequest>,
) -> Result<Json<PartyActionResponse>, ApiError> {
    let row = match body.row.as_deref() {
        Some(raw) => Some(parse_party_row(raw)?),
        None => None,
    };

    swap_party_slots(
        &state.db,
        &user.user_id,
        &body.member_id,
        body.target_slot,
        row,
    )
    .await
    .map_err(map_session_error)?;

    let (character, account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    let party = build_party_overview(&character, &account.state);
    let cockpit = build_cockpit_with_character(&state.db, &user.user_id, Some(&character)).await?;

    Ok(Json(PartyActionResponse {
        message: "🔄 Formação do grupo atualizada.".to_string(),
        party,
        cockpit,
    }))
}

pub async fn post_party_dismiss(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<DismissPartyRequest>,
) -> Result<Json<PartyActionResponse>, ApiError> {
    let removed = dismiss_party_member(&state.db, &user.user_id, &body.member_id)
        .await
        .map_err(map_session_error)?;

    let (character, account) =
        require_alive_character_and_account(&state.db, &user.user_id).await?;
    let party = build_party_overview(&character, &account.state);
    let cockpit = build_cockpit_with_character(&state.db, &user.user_id, Some(&character)).await?;

    Ok(Json(PartyActionResponse {
        message: format!("👋 {} foi dispensado(a) do grupo ativo.", removed.name),
        party,
        cockpit,
    }))
}

pub async fn post_party_heal(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<HealPartyRequest>,
) -> Result<Json<PartyActionResponse>, ApiError> {
    let outcome = heal_party(&state.db, &user.user_id, body.member_id.as_deref())
        .await
        .map_err(map_session_error)?;

    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(crate::error::map_db_error)?;

    let party = build_party_overview(&outcome.character, &account.state);
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;

    Ok(Json(PartyActionResponse {
        message: outcome.message,
        party,
        cockpit,
    }))
}
