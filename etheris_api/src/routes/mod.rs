pub mod autofarm;
pub mod battle;
pub mod bestiary;
pub mod character;
pub mod cockpit;
pub mod economy;
pub mod equipment;
pub mod factions;
pub mod grid;
pub mod idle;
pub mod overview;
pub mod party;
pub mod rankings;

use axum::{http::StatusCode, response::IntoResponse, Json};
use chrono::Utc;
use etheris_common::clear_string;
use etheris_core::{BattleTurnAction, CombatStyle, EtherBlessingKind, PartyComboKind, RegionId};
use etheris_data::{
    items::{Item, UiInventoryCategory},
    world::regions::WorldRegion,
};
use etheris_database::{
    account_model::AccountModel,
    character_model::{skill_kind_from_str, skill_kind_to_key, CharacterModel},
    idle_service::core_region_to_world,
    EtherisDatabase,
};
use etheris_rpg::{skills::list::get_boxed_skill_from_kind, Fighter};
use serde::{Deserialize, Serialize};

use crate::{
    error::{map_db_error, ApiError},
    routes::cockpit::{build_cockpit_response, CockpitResponse},
};

#[derive(Serialize)]
struct HealthResponse<'a> {
    status: &'a str,
    service: &'a str,
}

pub async fn api_health() -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(HealthResponse {
            status: "ok",
            service: "etheris_api",
        }),
    )
}

pub async fn api_not_found() -> ApiError {
    ApiError::NotFound("Endpoint da API não encontrado.".to_string())
}

pub async fn require_alive_character(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<CharacterModel, ApiError> {
    db.characters()
        .get_by_user(user_id)
        .await
        .map_err(map_db_error)?
        .ok_or_else(|| {
            ApiError::NotFound(
                "Nenhum personagem vivo encontrado para esta conta. Crie um personagem primeiro."
                    .to_string(),
            )
        })
}

pub async fn require_alive_character_and_account(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<(CharacterModel, AccountModel), ApiError> {
    let character = require_alive_character(db, user_id).await?;
    let account = db
        .accounts()
        .get_or_create_by_user(user_id)
        .await
        .map_err(map_db_error)?;
    Ok((character, account))
}

pub async fn load_daily_cooldown_secs(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<i64, ApiError> {
    let cd = db
        .cooldowns()
        .get_user_cooldown(user_id.to_string(), "DAILY".to_string())
        .await
        .map_err(map_db_error)?;
    Ok(cd
        .map(|c| (c.ends_at.0 - Utc::now()).num_seconds().max(0))
        .unwrap_or(0))
}

pub async fn build_cockpit_with_character(
    db: &EtherisDatabase,
    user_id: &str,
    character: Option<&CharacterModel>,
) -> Result<CockpitResponse, ApiError> {
    let account = db
        .accounts()
        .get_or_create_by_user(user_id)
        .await
        .map_err(map_db_error)?;
    let daily_secs = load_daily_cooldown_secs(db, user_id).await?;
    Ok(build_cockpit_response(
        &account.state,
        character,
        daily_secs,
    ))
}

pub async fn load_cockpit_for_user(
    db: &EtherisDatabase,
    user_id: &str,
) -> Result<CockpitResponse, ApiError> {
    let character = db
        .characters()
        .get_by_user(user_id)
        .await
        .map_err(map_db_error)?;
    build_cockpit_with_character(db, user_id, character.as_ref()).await
}

#[derive(Serialize)]
pub struct CharacterActionResult {
    pub message: String,
    pub cockpit: CockpitResponse,
}

pub const fn ui_category_key(cat: UiInventoryCategory) -> &'static str {
    match cat {
        UiInventoryCategory::Weapons => "weapons",
        UiInventoryCategory::Armor => "armor",
        UiInventoryCategory::Apparel => "apparel",
        UiInventoryCategory::Potions => "potions",
    }
}

pub fn describe_item(item: &Item) -> String {
    if let Some(props) = item.consumption_properties {
        let mut parts = Vec::new();
        if props.health_regenation > 0 {
            parts.push(format!("+{} Resistência", props.health_regenation));
        }
        if props.ether_regeneration > 0 {
            parts.push(format!("+{} Éter", props.ether_regeneration));
        }
        if !parts.is_empty() {
            return format!("Consumível ({}).", parts.join(", "));
        }
    }
    if item.identifier == "intelligence_crystal" {
        return "Concede +500 XP de Inteligência ao usar.".to_string();
    }
    if item.identifier == "invigorating_crystal" {
        return "Restaura PA, Resistência, Vitalidade e Éter ao máximo.".to_string();
    }
    if !item.pages.is_empty() {
        return format!("Documento com {} página(s) de lore.", item.pages.len());
    }
    if item.identifier == "recipe_book" {
        return "Livro pessoal com receitas aprendidas.".to_string();
    }
    if let Some(weapon) = item.weapon {
        return format!("Arma ({weapon:?}).");
    }
    "Item de expedição e artesanato.".to_string()
}

pub fn infer_skill_combat_style(skill_id: &str) -> CombatStyle {
    match skill_id {
        "icy_shot" | "paralyzing_bet" | "tornado_kick" | "cyclone_push" | "flaming_ball" => {
            CombatStyle::Ranged
        }
        "ether_flow" | "water_blessing" | "refresh" | "wound_healing" | "icy_breath"
        | "water_jet" | "poisonous_gas" | "ether_shadow" | "cursed_blood" | "atomic_hollow"
        | "yinyang" | "hakikotenchou" | "skill_mirror" | "pyrotransmutation" | "tenku_kikan"
        | "blood_donation" | "blood_spear" => CombatStyle::Ether,
        _ => CombatStyle::Melee,
    }
}

pub struct SkillMetadata {
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub style: CombatStyle,
    pub ether_cost: i32,
    pub knowledge_cost: u32,
}

pub fn skill_metadata(skill_id: &str) -> SkillMetadata {
    if let Some(kind) = skill_kind_from_str(skill_id) {
        let canonical_id = skill_kind_to_key(&kind).to_string();
        let boxed = get_boxed_skill_from_kind(kind.clone());
        let data = boxed.data(&Fighter::default());
        return SkillMetadata {
            style: infer_skill_combat_style(&canonical_id),
            id: canonical_id,
            display_name: data.name.to_string(),
            description: data.description.to_string(),
            ether_cost: data.use_cost.ether,
            knowledge_cost: kind.knowledge_cost(),
        };
    }

    SkillMetadata {
        id: skill_id.to_string(),
        display_name: skill_id.replace('_', " "),
        description: "Técnica de combate.".to_string(),
        style: infer_skill_combat_style(skill_id),
        ether_cost: 10,
        knowledge_cost: 1,
    }
}

pub const fn combo_description(combo: PartyComboKind) -> &'static str {
    match combo {
        PartyComboKind::BarrierShatter => {
            "Vanguarda e retaguarda atacam em uníssono, estilhaçando Barreiras inimigas."
        }
        PartyComboKind::SynchronizedFlank => {
            "Pressão cruzada de frente e flanco abre brechas na defesa (+22% dano)."
        }
        PartyComboKind::EtherealResonance => {
            "Fluxos etéreos convergem em Ressonância (+20% dano e +10 Éter restaurado)."
        }
        PartyComboKind::LivingBulwark => {
            "Múltiplos defensores na Linha de Frente erguem um Baluarte Vivo (+8% cura)."
        }
        PartyComboKind::CoordinatedExecution => {
            "Todo o grupo converge contra o alvo enfraquecido (+30% dano de execução)."
        }
    }
}

pub fn parse_world_region_flexible(raw: &str) -> Option<WorldRegion> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let norm = clear_string(trimmed).replace(['-', '_'], " ");
    if let Some(found) = WorldRegion::LIST.iter().copied().find(|r| {
        clear_string(&format!("{r:?}")) == norm.replace(' ', "")
            || clear_string(&r.to_string()) == norm
    }) {
        return Some(found);
    }
    RegionId::from_str_flexible(trimmed).map(core_region_to_world)
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum BattleTurnActionDto {
    BasicAttack {
        actor_id: String,
        target_id: String,
    },
    UseSkill {
        actor_id: String,
        skill_id: String,
        target_id: String,
    },
    Guard {
        actor_id: String,
    },
    UseItem {
        actor_id: String,
        item_id: String,
        target_id: String,
    },
    SwapRow {
        actor_id: String,
    },
    ToggleBlessing {
        actor_id: String,
        blessing: String,
    },
    AcceptRiskLife,
    RefuseRiskLifeFlee,
    Flee,
}

pub fn parse_battle_turn_action(dto: BattleTurnActionDto) -> Result<BattleTurnAction, ApiError> {
    Ok(match dto {
        BattleTurnActionDto::BasicAttack {
            actor_id,
            target_id,
        } => BattleTurnAction::BasicAttack {
            actor_id,
            target_id,
        },
        BattleTurnActionDto::UseSkill {
            actor_id,
            skill_id,
            target_id,
        } => BattleTurnAction::UseSkill {
            actor_id,
            skill_id,
            target_id,
        },
        BattleTurnActionDto::Guard { actor_id } => BattleTurnAction::Guard { actor_id },
        BattleTurnActionDto::UseItem {
            actor_id,
            item_id,
            target_id,
        } => BattleTurnAction::UseItem {
            actor_id,
            item_id,
            target_id,
        },
        BattleTurnActionDto::SwapRow { actor_id } => BattleTurnAction::SwapRow { actor_id },
        BattleTurnActionDto::ToggleBlessing { actor_id, blessing } => {
            let parsed = EtherBlessingKind::from_str_flexible(&blessing).ok_or_else(|| {
                ApiError::BadRequest(format!("Bênção de Éter desconhecida: '{blessing}'."))
            })?;
            BattleTurnAction::ToggleBlessing {
                actor_id,
                blessing: parsed,
            }
        }
        BattleTurnActionDto::AcceptRiskLife => BattleTurnAction::AcceptRiskLife,
        BattleTurnActionDto::RefuseRiskLifeFlee => BattleTurnAction::RefuseRiskLifeFlee,
        BattleTurnActionDto::Flee => BattleTurnAction::Flee,
    })
}
