use std::mem::discriminant;

use axum::{
    extract::{Query, State},
    http::{header, HeaderValue, StatusCode},
    response::IntoResponse,
    Json,
};
use etheris_common::{clear_string, Color};
use etheris_core::{
    compute_ending_lineage_bonuses, effective_offline_cap_hours, CombatStyle, EtherBlessingKind,
    MAX_ACTIVE_BLESSINGS,
};
use etheris_data::{
    appearance::{
        CharacterAppearance, Cosmetic, EYEBROWS, EYES, EYE_COLORS, FACE_COSMETICS, HAIRS,
        HAIR_COLORS, HEAD_COSMETICS, SCARS, SKIN_COLORS,
    },
    personality::Personality,
    SkillKind,
};
use etheris_database::{
    character_model::{skill_kind_to_key, CharacterModel},
    session_service::{
        allocate_points, claim_daily, create_character_for_user, deallocate_points, learn_skill,
        meditate_character, rest_character, study_character, toggle_blessing,
        toggle_equipped_skill, train_character, CreateCharacterInput, TrainStat,
    },
};
use etheris_util::character_image::generate_character_image_buffer;
use serde::{Deserialize, Serialize};

use crate::{
    auth::AuthUser,
    error::{map_db_error, map_session_error, ApiError},
    routes::{
        build_cockpit_with_character, cockpit::CockpitResponse, load_daily_cooldown_secs,
        require_alive_character, skill_metadata, CharacterActionResult,
    },
    state::AppState,
};

#[derive(Serialize)]
pub struct PersonalityOptionDto {
    pub key: String,
    pub display_name: String,
    pub description: String,
    pub exclusive_keys: Vec<String>,
    pub initial_skill: String,
}

#[derive(Serialize)]
pub struct CombatStyleOptionDto {
    pub key: CombatStyle,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub description: &'static str,
}

#[derive(Serialize)]
pub struct AppearanceOptionsDto {
    pub hairs: Vec<&'static str>,
    pub eyes: Vec<&'static str>,
    pub eyebrows: Vec<&'static str>,
    pub scars: Vec<&'static str>,
    pub face_cosmetics: Vec<&'static str>,
    pub head_cosmetics: Vec<&'static str>,
    pub skin_colors: Vec<String>,
    pub eye_colors: Vec<String>,
    pub hair_colors: Vec<String>,
}

#[derive(Serialize)]
pub struct LineageCreationSummaryDto {
    pub generation: u32,
    pub lineage_points: u64,
    pub starting_orbs: i64,
    pub offline_cap_hours: u32,
    pub unlocked_endings: Vec<&'static str>,
    pub bonus_summary: Vec<String>,
}

#[derive(Serialize)]
pub struct CharacterCreationOptionsResponse {
    pub personalities: Vec<PersonalityOptionDto>,
    pub combat_styles: Vec<CombatStyleOptionDto>,
    pub appearance_options: AppearanceOptionsDto,
    pub lineage_summary: LineageCreationSummaryDto,
}

#[derive(Debug, Deserialize)]
pub struct CharacterAppearanceInput {
    pub hair: String,
    pub eyes: String,
    pub eyebrow: String,
    #[serde(default)]
    pub scar: Option<String>,
    pub face_cosmetic: String,
    pub head_cosmetic: String,
    pub skin_color: String,
    pub eye_color: String,
    pub hair_color: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateCharacterRequest {
    pub name: String,
    pub personalities: Vec<String>,
    pub combat_style: String,
    pub appearance: CharacterAppearanceInput,
}

#[derive(Serialize)]
pub struct CreateCharacterResponse {
    pub character_id: String,
    pub message: String,
    pub cockpit: CockpitResponse,
}

#[derive(Serialize)]
pub struct MeditateResponse {
    pub won: bool,
    pub mental_level: String,
    pub potential: f64,
    pub message: String,
    pub cockpit: CockpitResponse,
}

#[derive(Debug, Deserialize)]
pub struct TrainRequest {
    pub stat: String,
}

#[derive(Debug, Deserialize)]
pub struct AllocateRequest {
    pub item_id: String,
    #[serde(default = "default_qty_one")]
    pub quantity: usize,
}

fn default_qty_one() -> usize {
    1
}

#[derive(Serialize)]
pub struct SkillDto {
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub style: CombatStyle,
    pub ether_cost: i32,
    pub knowledge_cost: u32,
    pub equipped: boolean_alias::Bool,
    pub learned: bool,
    pub can_learn: bool,
}

mod boolean_alias {
    pub type Bool = bool;
}

#[derive(Serialize)]
pub struct EtherBlessingDto {
    pub key: &'static str,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub description: &'static str,
    pub ether_per_turn: i32,
    pub active: bool,
}

#[derive(Serialize)]
pub struct SkillsOverviewResponse {
    pub knowledge_points: u32,
    pub knowledge_xp: u32,
    pub equipped_skills: Vec<SkillDto>,
    pub learned_skills: Vec<SkillDto>,
    pub learnable_skills: Vec<SkillDto>,
    pub active_blessings: Vec<String>,
    pub all_blessings: Vec<EtherBlessingDto>,
    pub max_active_blessings: usize,
}

#[derive(Debug, Deserialize)]
pub struct SkillActionRequest {
    pub skill_id: String,
}

#[derive(Serialize)]
pub struct LearnSkillResponse {
    pub message: String,
    pub skills: SkillsOverviewResponse,
    pub cockpit: CockpitResponse,
}

#[derive(Serialize)]
pub struct ToggleSkillResponse {
    pub equipped: bool,
    pub message: String,
    pub skills: SkillsOverviewResponse,
    pub cockpit: CockpitResponse,
}

#[derive(Debug, Deserialize)]
pub struct ToggleBlessingRequest {
    pub blessing: String,
}

#[derive(Serialize)]
pub struct ToggleBlessingResponse {
    pub active: bool,
    pub message: String,
    pub skills: SkillsOverviewResponse,
    pub cockpit: CockpitResponse,
}

#[derive(Debug, Deserialize)]
pub struct AppearancePreviewQuery {
    pub hair: Option<String>,
    pub eyes: Option<String>,
    pub eyebrow: Option<String>,
    pub scar: Option<String>,
    pub face_cosmetic: Option<String>,
    pub head_cosmetic: Option<String>,
    pub skin_color: Option<String>,
    pub eye_color: Option<String>,
    pub hair_color: Option<String>,
}

fn color_to_hex(color: &Color) -> String {
    let rgb = color.to_rgb_u8();
    format!("#{:02x}{:02x}{:02x}", rgb.0[0], rgb.0[1], rgb.0[2])
}

fn parse_hex_color(raw: &str, field_name: &str) -> Result<Color, ApiError> {
    let hex = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if hex.len() != 6 {
        return Err(ApiError::BadRequest(format!(
            "Cor inválida em `{field_name}`: use formato hexadecimal #RRGGBB."
        )));
    }
    let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| {
        ApiError::BadRequest(format!("Cor hexadecimal inválida em `{field_name}`."))
    })?;
    let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| {
        ApiError::BadRequest(format!("Cor hexadecimal inválida em `{field_name}`."))
    })?;
    let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| {
        ApiError::BadRequest(format!("Cor hexadecimal inválida em `{field_name}`."))
    })?;
    Ok(Color::Rgb(r, g, b))
}

fn personality_description(p: Personality) -> &'static str {
    match p {
        Personality::Calm => "Mente serena; prefere controle e técnica equilibrada.",
        Personality::Courage => "Alta disposição para arriscar a vida nos momentos críticos.",
        Personality::Cowardice => "Instinto defensivo elevado; prioriza esquiva e sobrevivência.",
        Personality::Aggressiveness => "Impulso ofensivo feroz que favorece golpes de impacto.",
        Personality::Arrogance => "Confiança extrema em combate e foco em precisão letal.",
        Personality::Intelligence => "Afinidade natural com Éter, estudo e domínio tático.",
        Personality::Insanity => "Imprevisível e letal; nunca recua diante do risco mortal.",
    }
}

fn parse_personality(raw: &str) -> Option<Personality> {
    let norm = clear_string(raw.trim()).replace(['-', '_'], " ");
    Personality::LIST.iter().copied().find(|p| {
        clear_string(&format!("{p:?}")) == norm.replace(' ', "")
            || clear_string(&p.to_string()) == norm
    })
}

fn default_cosmetic_color(identifier: &str) -> Color {
    if identifier == "glasses_1" {
        Color::Rgb(50, 50, 50)
    } else {
        Color::WHITE
    }
}

fn validate_and_build_appearance(
    input: &CharacterAppearanceInput,
) -> Result<CharacterAppearance, ApiError> {
    let hair = input.hair.trim();
    if hair == "short_7_variant" || !HAIRS.iter().any(|h| h.name == hair) {
        return Err(ApiError::BadRequest(format!("Cabelo `{hair}` inválido.")));
    }

    let eyes = input.eyes.trim();
    if !EYES.iter().any(|e| e.name == eyes) {
        return Err(ApiError::BadRequest(format!("Olhos `{eyes}` inválidos.")));
    }

    let eyebrow = input.eyebrow.trim();
    if !EYEBROWS.iter().any(|e| e.name == eyebrow) {
        return Err(ApiError::BadRequest(format!(
            "Sobrancelha `{eyebrow}` inválida."
        )));
    }

    let scars = match input
        .scar
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "none" && *s != "empty")
    {
        Some(scar) => {
            if !SCARS.iter().any(|s| s.name == scar) {
                return Err(ApiError::BadRequest(format!("Cicatriz `{scar}` inválida.")));
            }
            vec![scar.to_string()]
        }
        None => Vec::new(),
    };

    let face_cosmetic = input.face_cosmetic.trim();
    if !FACE_COSMETICS.iter().any(|c| c.name == face_cosmetic) {
        return Err(ApiError::BadRequest(format!(
            "Cosmético facial `{face_cosmetic}` inválido."
        )));
    }

    let head_cosmetic = input.head_cosmetic.trim();
    if !HEAD_COSMETICS.iter().any(|c| c.name == head_cosmetic) {
        return Err(ApiError::BadRequest(format!(
            "Cosmético de cabeça `{head_cosmetic}` inválido."
        )));
    }

    let skin_color = parse_hex_color(&input.skin_color, "skin_color")?;
    let eyes_color = parse_hex_color(&input.eye_color, "eye_color")?;
    let hair_color = parse_hex_color(&input.hair_color, "hair_color")?;

    Ok(CharacterAppearance {
        neck: "1".to_string(),
        head: "default".to_string(),
        mouth: "1".to_string(),
        nose: "1".to_string(),
        scars,
        eyes: eyes.to_string(),
        pupils: "1".to_string(),
        eyebrow: eyebrow.to_string(),
        hair: hair.to_string(),
        face_cosmetic: Cosmetic {
            identifier: face_cosmetic.to_string(),
            color: default_cosmetic_color(face_cosmetic),
        },
        head_cosmetic: Cosmetic {
            identifier: head_cosmetic.to_string(),
            color: default_cosmetic_color(head_cosmetic),
        },
        skin_color,
        eyes_color,
        hair_color,
    })
}

fn contains_skill(list: &[SkillKind], target: &SkillKind) -> bool {
    list.iter().any(|s| discriminant(s) == discriminant(target))
}

fn build_skill_dto(
    skill: &SkillKind,
    equipped: bool,
    learned: bool,
    knowledge_points: u32,
    action_points: u32,
) -> SkillDto {
    let key = skill_kind_to_key(skill);
    let meta = skill_metadata(key);
    SkillDto {
        id: meta.id,
        display_name: meta.display_name,
        description: meta.description,
        style: meta.style,
        ether_cost: meta.ether_cost,
        knowledge_cost: meta.knowledge_cost,
        equipped,
        learned,
        can_learn: !learned && knowledge_points >= meta.knowledge_cost && action_points >= 1,
    }
}

pub fn build_skills_overview(character: &CharacterModel) -> SkillsOverviewResponse {
    let equipped_skills = character
        .skills
        .iter()
        .map(|sk| {
            build_skill_dto(
                sk,
                true,
                true,
                character.knowledge_points,
                character.action_points,
            )
        })
        .collect::<Vec<_>>();

    let learned_skills = character
        .learned_skills
        .iter()
        .map(|sk| {
            build_skill_dto(
                sk,
                contains_skill(&character.skills, sk),
                true,
                character.knowledge_points,
                character.action_points,
            )
        })
        .collect::<Vec<_>>();

    let mut learnable_pool = Vec::new();
    for sk in character
        .learnable_skills
        .iter()
        .chain(character.study_skills_cache.iter())
    {
        let already_learned =
            contains_skill(&character.learned_skills, sk) || contains_skill(&character.skills, sk);
        if !already_learned && !contains_skill(&learnable_pool, sk) {
            learnable_pool.push(sk.clone());
        }
    }

    let learnable_skills = learnable_pool
        .iter()
        .map(|sk| {
            build_skill_dto(
                sk,
                false,
                false,
                character.knowledge_points,
                character.action_points,
            )
        })
        .collect::<Vec<_>>();

    let active_blessings = character
        .active_blessings
        .active
        .iter()
        .map(|b| b.key().to_string())
        .collect::<Vec<_>>();

    let all_blessings = EtherBlessingKind::ALL
        .iter()
        .copied()
        .map(|kind| EtherBlessingDto {
            key: kind.key(),
            display_name: kind.display_name(),
            emoji: kind.emoji(),
            description: kind.description(),
            ether_per_turn: kind.ether_per_turn(),
            active: character.active_blessings.contains(kind),
        })
        .collect::<Vec<_>>();

    SkillsOverviewResponse {
        knowledge_points: character.knowledge_points,
        knowledge_xp: character.knowledge_xp,
        equipped_skills,
        learned_skills,
        learnable_skills,
        active_blessings,
        all_blessings,
        max_active_blessings: MAX_ACTIVE_BLESSINGS,
    }
}

pub async fn get_creation_options(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<CharacterCreationOptionsResponse>, ApiError> {
    let account = state
        .db
        .accounts()
        .get_or_create_by_user(&user.user_id)
        .await
        .map_err(map_db_error)?;
    let acc = &account.state;
    let ending_bonuses = compute_ending_lineage_bonuses(&acc.unlocked_endings);

    let personalities = Personality::LIST
        .iter()
        .copied()
        .map(|p| {
            let exclusive_keys = p
                .exclusive_personality()
                .iter()
                .map(|ex| format!("{ex:?}"))
                .collect();
            let initial_skill = p
                .initial_learnable_skills()
                .into_iter()
                .next()
                .map(|sk| skill_metadata(skill_kind_to_key(&sk)).display_name)
                .unwrap_or_else(|| "Golpe Simples".to_string());
            PersonalityOptionDto {
                key: format!("{p:?}"),
                display_name: p.to_string(),
                description: personality_description(p).to_string(),
                exclusive_keys,
                initial_skill,
            }
        })
        .collect();

    let combat_styles = vec![
        CombatStyleOptionDto {
            key: CombatStyle::Melee,
            display_name: "Corpo a Corpo",
            emoji: "⚔️",
            description: "Espada inicial de bronze e postura na Linha de Frente. Forte contra Distância.",
        },
        CombatStyleOptionDto {
            key: CombatStyle::Ranged,
            display_name: "Longo Alcance",
            emoji: "🏹",
            description: "Arco curto inicial e disparo de gelo na Retaguarda. Forte contra Éter.",
        },
        CombatStyleOptionDto {
            key: CombatStyle::Ether,
            display_name: "Éter / Arcano",
            emoji: "🔮",
            description: "Cajado de carvalho e manipulação de Éter na Retaguarda. Forte contra Corpo a Corpo.",
        },
    ];

    let appearance_options = AppearanceOptionsDto {
        hairs: HAIRS
            .iter()
            .filter(|h| h.name != "short_7_variant")
            .map(|h| h.name)
            .collect(),
        eyes: EYES.iter().map(|e| e.name).collect(),
        eyebrows: EYEBROWS.iter().map(|e| e.name).collect(),
        scars: SCARS.iter().map(|s| s.name).collect(),
        face_cosmetics: FACE_COSMETICS.iter().map(|c| c.name).collect(),
        head_cosmetics: HEAD_COSMETICS.iter().map(|c| c.name).collect(),
        skin_colors: SKIN_COLORS.iter().map(color_to_hex).collect(),
        eye_colors: EYE_COLORS.iter().map(|c| color_to_hex(&c.color)).collect(),
        hair_colors: HAIR_COLORS.iter().map(|c| color_to_hex(&c.color)).collect(),
    };

    let starting_orbs = acc.lineage_bonuses.starting_orbs + ending_bonuses.starting_orbs_bonus;
    let offline_cap_hours = effective_offline_cap_hours(acc);
    let total_xp_bonus_pct =
        ((acc.lineage_bonuses.xp_multiplier_bonus + ending_bonuses.xp_multiplier_bonus) * 100.0)
            .round() as i64;

    let mut bonus_summary = Vec::new();
    if acc.generation > 1 {
        bonus_summary.push(format!("Geração #{} da linhagem", acc.generation));
    }
    if starting_orbs > 0 {
        bonus_summary.push(format!("Herança inicial: +{starting_orbs} ◎ Orbs"));
    }
    if total_xp_bonus_pct > 0 {
        bonus_summary.push(format!("Bônus permanente de XP: +{total_xp_bonus_pct}%"));
    }
    if offline_cap_hours > 12 {
        bonus_summary.push(format!("Teto offline expandido: {offline_cap_hours}h"));
    }
    if ending_bonuses.combat_damage_bonus > 0.0 {
        bonus_summary.push(format!(
            "Bônus de dano em combate: +{}%",
            (ending_bonuses.combat_damage_bonus * 100.0).round() as i64
        ));
    }
    if !acc.unlocked_recipes.is_empty() {
        bonus_summary.push(format!(
            "{} receita(s) herdada(s) da linhagem",
            acc.unlocked_recipes.len()
        ));
    }

    Ok(Json(CharacterCreationOptionsResponse {
        personalities,
        combat_styles,
        appearance_options,
        lineage_summary: LineageCreationSummaryDto {
            generation: acc.generation,
            lineage_points: acc.lineage_points,
            starting_orbs,
            offline_cap_hours,
            unlocked_endings: acc.unlocked_endings.iter().map(|e| e.key()).collect(),
            bonus_summary,
        },
    }))
}

pub async fn preview_appearance(
    Query(query): Query<AppearancePreviewQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let default_skin = color_to_hex(&SKIN_COLORS[0]);
    let default_eye = color_to_hex(&EYE_COLORS[0].color);
    let default_hair = color_to_hex(&HAIR_COLORS[0].color);

    let input = CharacterAppearanceInput {
        hair: query.hair.unwrap_or_else(|| "short_1".to_string()),
        eyes: query.eyes.unwrap_or_else(|| "1".to_string()),
        eyebrow: query.eyebrow.unwrap_or_else(|| "default".to_string()),
        scar: query.scar,
        face_cosmetic: query.face_cosmetic.unwrap_or_else(|| "empty".to_string()),
        head_cosmetic: query.head_cosmetic.unwrap_or_else(|| "empty".to_string()),
        skin_color: query.skin_color.unwrap_or(default_skin),
        eye_color: query.eye_color.unwrap_or(default_eye),
        hair_color: query.hair_color.unwrap_or(default_hair),
    };

    let appearance = validate_and_build_appearance(&input)?;
    let png = tokio::task::spawn_blocking(move || generate_character_image_buffer(&appearance))
        .await
        .map_err(|e| ApiError::Internal(format!("Falha ao gerar preview da aparência: {e}")))?;

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("image/png")),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=3600"),
            ),
        ],
        png,
    ))
}

pub async fn create_character(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<CreateCharacterRequest>,
) -> Result<Json<CreateCharacterResponse>, ApiError> {
    let mut personalities = Vec::with_capacity(body.personalities.len());
    for raw in &body.personalities {
        let p = parse_personality(raw)
            .ok_or_else(|| ApiError::BadRequest(format!("Personalidade `{raw}` desconhecida.")))?;
        personalities.push(p);
    }

    let combat_style = CombatStyle::from_str_flexible(&body.combat_style).ok_or_else(|| {
        ApiError::BadRequest(format!(
            "Estilo de combate `{}` inválido. Use Melee, Ranged ou Ether.",
            body.combat_style
        ))
    })?;

    let appearance = validate_and_build_appearance(&body.appearance)?;

    let outcome = create_character_for_user(
        &state.db,
        &user.user_id,
        CreateCharacterInput {
            name: body.name,
            personalities,
            combat_style,
            appearance: Some(appearance),
        },
    )
    .await
    .map_err(map_session_error)?;

    let daily_secs = load_daily_cooldown_secs(&state.db, &user.user_id).await?;
    let cockpit = crate::routes::cockpit::build_cockpit_response(
        &outcome.account.state,
        Some(&outcome.character),
        daily_secs,
    );

    Ok(Json(CreateCharacterResponse {
        character_id: outcome.character.id.to_hex(),
        message: format!(
            "Personagem {} criado na Geração #{}!",
            outcome.character.name, outcome.character.generation
        ),
        cockpit,
    }))
}

pub async fn rest(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let outcome = rest_character(&state.db, &user.user_id)
        .await
        .map_err(map_session_error)?;

    let mut msg = if outcome.ap_spent > 0 {
        format!(
            "🏕️ Descanso concluído (-{} PA): Vitalidade, Resistência e Éter restaurados ao máximo.",
            outcome.ap_spent
        )
    } else {
        "🏕️ Descanso gratuito na cidade concluído: grupo restaurado ao máximo.".to_string()
    };
    if outcome.revived_members > 0 {
        msg.push_str(&format!(
            " {} companheiro(s) reanimado(s).",
            outcome.revived_members
        ));
    }

    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(CharacterActionResult {
        message: msg,
        cockpit,
    }))
}

pub async fn meditate(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<MeditateResponse>, ApiError> {
    let outcome = meditate_character(&state.db, &user.user_id)
        .await
        .map_err(map_session_error)?;
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(MeditateResponse {
        won: outcome.won,
        mental_level: outcome.mental_level_after.to_string(),
        potential: outcome.character.potential,
        message: outcome.message,
        cockpit,
    }))
}

pub async fn daily(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let outcome = claim_daily(&state.db, &user.user_id)
        .await
        .map_err(map_session_error)?;
    let mut message =
        "🌅 Recompensa diária resgatada: PA, Vitalidade, Resistência e Éter restaurados ao máximo!"
            .to_string();
    if outcome.revived_members > 0 {
        message.push_str(&format!(
            " {} aliado(s) reanimado(s).",
            outcome.revived_members
        ));
    }
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(CharacterActionResult { message, cockpit }))
}

pub async fn study(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let outcome = study_character(&state.db, &user.user_id)
        .await
        .map_err(map_session_error)?;
    let mut message = outcome.message;
    if !outcome.discovered_skills.is_empty() {
        let names = outcome
            .discovered_skills
            .iter()
            .map(|sk| skill_metadata(skill_kind_to_key(sk)).display_name)
            .collect::<Vec<_>>()
            .join(", ");
        message.push_str(&format!(
            " Novas técnicas disponíveis para aprender: {names}."
        ));
    }
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(CharacterActionResult { message, cockpit }))
}

pub async fn train(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<TrainRequest>,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let stat = match clear_string(body.stat.trim()).as_str() {
        "strength" | "forca" => TrainStat::Strength,
        "health" | "vida" | "vitality" => TrainStat::Health,
        _ => {
            return Err(ApiError::BadRequest(format!(
                "Atributo de treino `{}` inválido. Use `strength` ou `health`.",
                body.stat
            )));
        }
    };

    let outcome = train_character(&state.db, &user.user_id, stat)
        .await
        .map_err(map_session_error)?;
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(CharacterActionResult {
        message: outcome.message,
        cockpit,
    }))
}

pub async fn allocate_battle_item(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<AllocateRequest>,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let qty = body.quantity.max(1);
    let outcome = allocate_points(&state.db, &user.user_id, &body.item_id, qty)
        .await
        .map_err(map_session_error)?;
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(CharacterActionResult {
        message: format!(
            "🎒 Alocado {}x {} para o inventário de batalha.",
            outcome.quantity_allocated, outcome.display_name
        ),
        cockpit,
    }))
}

pub async fn deallocate_battle_item(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<AllocateRequest>,
) -> Result<Json<CharacterActionResult>, ApiError> {
    let qty = body.quantity.max(1);
    let outcome = deallocate_points(&state.db, &user.user_id, &body.item_id, Some(qty))
        .await
        .map_err(map_session_error)?;
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(CharacterActionResult {
        message: format!(
            "🎒 Removido {}x {} do inventário de batalha.",
            outcome.quantity_deallocated, outcome.display_name
        ),
        cockpit,
    }))
}

pub async fn get_skills(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<SkillsOverviewResponse>, ApiError> {
    let character = require_alive_character(&state.db, &user.user_id).await?;
    Ok(Json(build_skills_overview(&character)))
}

pub async fn post_learn_skill(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<SkillActionRequest>,
) -> Result<Json<LearnSkillResponse>, ApiError> {
    let outcome = learn_skill(&state.db, &user.user_id, &body.skill_id)
        .await
        .map_err(map_session_error)?;
    let meta = skill_metadata(outcome.skill_key);
    let message = if outcome.auto_equipped {
        format!(
            "✨ Habilidade `{}` aprendida (-{} pt conhecimento) e equipada automaticamente!",
            meta.display_name, outcome.knowledge_cost
        )
    } else {
        format!(
            "✨ Habilidade `{}` aprendida (-{} pt conhecimento).",
            meta.display_name, outcome.knowledge_cost
        )
    };
    let skills = build_skills_overview(&outcome.character);
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(LearnSkillResponse {
        message,
        skills,
        cockpit,
    }))
}

pub async fn post_toggle_skill(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<SkillActionRequest>,
) -> Result<Json<ToggleSkillResponse>, ApiError> {
    let outcome = toggle_equipped_skill(&state.db, &user.user_id, &body.skill_id)
        .await
        .map_err(map_session_error)?;
    let meta = skill_metadata(outcome.skill_key);
    let message = if outcome.equipped {
        format!("⚔️ Habilidade `{}` equipada.", meta.display_name)
    } else {
        format!("📦 Habilidade `{}` desequipada.", meta.display_name)
    };
    let skills = build_skills_overview(&outcome.character);
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(ToggleSkillResponse {
        equipped: outcome.equipped,
        message,
        skills,
        cockpit,
    }))
}

pub async fn post_toggle_blessing(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<ToggleBlessingRequest>,
) -> Result<Json<ToggleBlessingResponse>, ApiError> {
    let outcome = toggle_blessing(&state.db, &user.user_id, &body.blessing)
        .await
        .map_err(map_session_error)?;
    let message = if outcome.active {
        format!("✨ Bênção `{}` ativada.", outcome.blessing.display_name())
    } else {
        format!(
            "🌑 Bênção `{}` desativada.",
            outcome.blessing.display_name()
        )
    };
    let skills = build_skills_overview(&outcome.character);
    let cockpit =
        build_cockpit_with_character(&state.db, &user.user_id, Some(&outcome.character)).await?;
    Ok(Json(ToggleBlessingResponse {
        active: outcome.active,
        message,
        skills,
        cockpit,
    }))
}
