use axum::{
    async_trait,
    extract::{FromRequestParts, Query, State},
    http::{header, request::Parts, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Redirect, Response},
    Json,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::Utc;
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::{error::ApiError, state::AppState};

type HmacSha256 = Hmac<Sha256>;

pub const SESSION_COOKIE_NAME: &str = "etheris_session";
pub const OAUTH_STATE_COOKIE_NAME: &str = "etheris_oauth_state";
pub const SESSION_TTL_SECS: i64 = 60 * 60 * 24 * 7;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionUser {
    pub user_id: String,
    pub username: String,
    pub avatar_url: Option<String>,
    pub exp: i64,
}

pub fn sign_session(user: &SessionUser, secret: &str) -> String {
    let payload_json = serde_json::to_vec(user).unwrap_or_default();
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload_json);

    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts arbitrary key lengths");
    mac.update(payload_b64.as_bytes());
    let sig_b64 = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    format!("{payload_b64}.{sig_b64}")
}

pub fn verify_session(token: &str, secret: &str, now_ts: i64) -> Option<SessionUser> {
    let (payload_b64, sig_b64) = token.split_once('.')?;
    if payload_b64.is_empty() || sig_b64.is_empty() {
        return None;
    }

    let sig_bytes = URL_SAFE_NO_PAD.decode(sig_b64.as_bytes()).ok()?;
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts arbitrary key lengths");
    mac.update(payload_b64.as_bytes());
    mac.verify_slice(&sig_bytes).ok()?;

    let payload_bytes = URL_SAFE_NO_PAD.decode(payload_b64.as_bytes()).ok()?;
    let user: SessionUser = serde_json::from_slice(&payload_bytes).ok()?;
    if user.exp <= now_ts || user.user_id.trim().is_empty() {
        return None;
    }

    Some(user)
}

pub fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    for header_value in headers.get_all(header::COOKIE) {
        let Ok(raw) = header_value.to_str() else {
            continue;
        };
        for part in raw.split(';') {
            let trimmed = part.trim();
            if let Some((k, v)) = trimmed.split_once('=') {
                if k.trim() == name {
                    let val = v.trim();
                    if !val.is_empty() {
                        return Some(val.to_string());
                    }
                }
            }
        }
    }
    None
}

fn format_cookie(name: &str, value: &str, max_age_secs: i64, secure: bool) -> String {
    let mut cookie =
        format!("{name}={value}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age_secs}");
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

fn append_set_cookie(headers: &mut HeaderMap, cookie: &str) -> Result<(), ApiError> {
    let value = HeaderValue::from_str(cookie)
        .map_err(|_| ApiError::Internal("Falha ao formatar cookie de sessão.".to_string()))?;
    headers.append(header::SET_COOKIE, value);
    Ok(())
}

fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            b => {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}

fn generate_random_state() -> String {
    let mut bytes = [0u8; 24];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

pub struct AuthUser(pub SessionUser);

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = extract_cookie(&parts.headers, SESSION_COOKIE_NAME).ok_or_else(|| {
            ApiError::Unauthorized("Sessão não encontrada. Faça login.".to_string())
        })?;

        let now = Utc::now().timestamp();
        let user = verify_session(&token, &state.config.session_secret, now)
            .ok_or_else(|| ApiError::Unauthorized("Sessão expirada ou inválida.".to_string()))?;

        Ok(AuthUser(user))
    }
}

#[derive(Serialize)]
pub struct AuthMeResponse {
    pub authenticated: bool,
    pub user: Option<SessionUser>,
    pub oauth_configured: bool,
    pub dev_login_enabled: bool,
}

pub async fn auth_me(State(state): State<AppState>, headers: HeaderMap) -> Json<AuthMeResponse> {
    let now = Utc::now().timestamp();
    let user = extract_cookie(&headers, SESSION_COOKIE_NAME)
        .and_then(|token| verify_session(&token, &state.config.session_secret, now));

    Json(AuthMeResponse {
        authenticated: user.is_some(),
        user,
        oauth_configured: state.config.oauth_configured(),
        dev_login_enabled: state.config.dev_login_enabled,
    })
}

pub async fn auth_login(State(state): State<AppState>) -> Result<Response, ApiError> {
    let client_id = state.config.discord_client_id.as_deref().ok_or_else(|| {
        ApiError::BadRequest(
            "Discord OAuth2 não está configurado (DISCORD_CLIENT_ID / DISCORD_CLIENT_SECRET)."
                .to_string(),
        )
    })?;
    if state.config.discord_client_secret.is_none() {
        return Err(ApiError::BadRequest(
            "Discord OAuth2 não está configurado (DISCORD_CLIENT_SECRET ausente).".to_string(),
        ));
    }

    let oauth_state = generate_random_state();
    let authorize_url = format!(
        "https://discord.com/api/oauth2/authorize?client_id={}&redirect_uri={}&response_type=code&scope=identify&state={}",
        encode_uri_component(client_id),
        encode_uri_component(&state.config.discord_redirect_uri),
        encode_uri_component(&oauth_state),
    );

    let mut headers = HeaderMap::new();
    append_set_cookie(
        &mut headers,
        &format_cookie(
            OAUTH_STATE_COOKIE_NAME,
            &oauth_state,
            600,
            state.config.cookie_secure,
        ),
    )?;

    Ok((headers, Redirect::temporary(&authorize_url)).into_response())
}

#[derive(Deserialize)]
pub struct OAuthCallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

#[derive(Deserialize)]
struct DiscordTokenResponse {
    access_token: String,
}

#[derive(Deserialize)]
struct DiscordUserResponse {
    id: String,
    username: String,
    global_name: Option<String>,
    avatar: Option<String>,
}

pub async fn auth_callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<OAuthCallbackQuery>,
) -> Result<Response, ApiError> {
    if let Some(err) = query.error {
        return Err(ApiError::Unauthorized(format!(
            "Autorização Discord cancelada ou recusada: {err}"
        )));
    }

    let code = query
        .code
        .filter(|c| !c.trim().is_empty())
        .ok_or_else(|| ApiError::BadRequest("Parâmetro OAuth 'code' ausente.".to_string()))?;
    let returned_state = query
        .state
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| ApiError::BadRequest("Parâmetro OAuth 'state' ausente.".to_string()))?;

    let cookie_state = extract_cookie(&headers, OAUTH_STATE_COOKIE_NAME)
        .ok_or_else(|| ApiError::Unauthorized("Estado OAuth expirado ou ausente.".to_string()))?;

    if cookie_state != returned_state {
        return Err(ApiError::Unauthorized(
            "Falha na verificação de segurança OAuth (state inválido).".to_string(),
        ));
    }

    let client_id =
        state.config.discord_client_id.as_deref().ok_or_else(|| {
            ApiError::BadRequest("DISCORD_CLIENT_ID não configurado.".to_string())
        })?;
    let client_secret = state
        .config
        .discord_client_secret
        .as_deref()
        .ok_or_else(|| {
            ApiError::BadRequest("DISCORD_CLIENT_SECRET não configurado.".to_string())
        })?;

    let token_res = state
        .http
        .post("https://discord.com/api/oauth2/token")
        .form(&[
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("grant_type", "authorization_code"),
            ("code", code.as_str()),
            ("redirect_uri", state.config.discord_redirect_uri.as_str()),
        ])
        .send()
        .await
        .map_err(|err| {
            tracing::error!(error = %err, "Failed to contact Discord token endpoint");
            ApiError::Internal("Falha ao comunicar com o Discord OAuth2.".to_string())
        })?;

    if !token_res.status().is_success() {
        let status = token_res.status();
        tracing::warn!(status = %status, "Discord OAuth token exchange rejected");
        return Err(ApiError::Unauthorized(
            "Falha ao validar código de autorização com o Discord.".to_string(),
        ));
    }

    let token_body: DiscordTokenResponse = token_res.json().await.map_err(|err| {
        tracing::error!(error = %err, "Failed to decode Discord OAuth token response");
        ApiError::Internal("Resposta inválida do Discord OAuth2.".to_string())
    })?;

    let user_res = state
        .http
        .get("https://discord.com/api/v10/users/@me")
        .bearer_auth(&token_body.access_token)
        .send()
        .await
        .map_err(|err| {
            tracing::error!(error = %err, "Failed to fetch Discord user profile");
            ApiError::Internal("Falha ao consultar perfil do usuário no Discord.".to_string())
        })?;

    if !user_res.status().is_success() {
        return Err(ApiError::Unauthorized(
            "Não foi possível obter os dados do usuário no Discord.".to_string(),
        ));
    }

    let discord_user: DiscordUserResponse = user_res.json().await.map_err(|err| {
        tracing::error!(error = %err, "Failed to parse Discord user JSON");
        ApiError::Internal("Resposta de usuário inválida do Discord.".to_string())
    })?;

    let avatar_url = discord_user.avatar.map(|hash| {
        format!(
            "https://cdn.discordapp.com/avatars/{}/{hash}.png?size=128",
            discord_user.id
        )
    });
    let session_user = SessionUser {
        user_id: discord_user.id,
        username: discord_user.global_name.unwrap_or(discord_user.username),
        avatar_url,
        exp: Utc::now().timestamp() + SESSION_TTL_SECS,
    };

    let signed = sign_session(&session_user, &state.config.session_secret);
    let mut out_headers = HeaderMap::new();
    append_set_cookie(
        &mut out_headers,
        &format_cookie(
            SESSION_COOKIE_NAME,
            &signed,
            SESSION_TTL_SECS,
            state.config.cookie_secure,
        ),
    )?;
    append_set_cookie(
        &mut out_headers,
        &format_cookie(OAUTH_STATE_COOKIE_NAME, "", 0, state.config.cookie_secure),
    )?;

    Ok((out_headers, Redirect::temporary("/")).into_response())
}

pub async fn auth_logout(State(state): State<AppState>) -> Result<Response, ApiError> {
    let mut headers = HeaderMap::new();
    append_set_cookie(
        &mut headers,
        &format_cookie(SESSION_COOKIE_NAME, "", 0, state.config.cookie_secure),
    )?;
    Ok((
        StatusCode::OK,
        headers,
        Json(serde_json::json!({ "ok": true })),
    )
        .into_response())
}

#[derive(Deserialize)]
pub struct DevLoginRequest {
    pub user_id: String,
    pub username: Option<String>,
}

#[derive(Serialize)]
pub struct DevLoginResponse {
    pub user: SessionUser,
}

pub async fn auth_dev_login(
    State(state): State<AppState>,
    Json(payload): Json<DevLoginRequest>,
) -> Result<Response, ApiError> {
    if !state.config.dev_login_enabled {
        return Err(ApiError::Forbidden(
            "Dev login está desativado neste ambiente.".to_string(),
        ));
    }

    let user_id = payload.user_id.trim().to_string();
    if user_id.is_empty() || user_id.len() > 64 {
        return Err(ApiError::BadRequest(
            "Informe um user_id válido (1..=64 caracteres).".to_string(),
        ));
    }

    let username = payload
        .username
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| format!("Jogador #{user_id}"));

    let user = SessionUser {
        user_id,
        username,
        avatar_url: None,
        exp: Utc::now().timestamp() + SESSION_TTL_SECS,
    };

    let signed = sign_session(&user, &state.config.session_secret);
    let mut headers = HeaderMap::new();
    append_set_cookie(
        &mut headers,
        &format_cookie(
            SESSION_COOKIE_NAME,
            &signed,
            SESSION_TTL_SECS,
            state.config.cookie_secure,
        ),
    )?;

    Ok((StatusCode::OK, headers, Json(DevLoginResponse { user })).into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_hmac_roundtrip_and_tamper_detection() {
        let secret = "test-secret-key-at-least-16-bytes";
        let now = 1_700_000_000;
        let user = SessionUser {
            user_id: "123456789".to_string(),
            username: "Kael".to_string(),
            avatar_url: Some("https://cdn.discordapp.com/embed/avatars/0.png".to_string()),
            exp: now + 3600,
        };

        let token = sign_session(&user, secret);
        let decoded = verify_session(&token, secret, now + 100).unwrap();
        assert_eq!(decoded, user);

        // Wrong secret
        assert!(verify_session(&token, "other-secret-key-at-least-16-bytes", now + 100).is_none());

        // Expired token
        assert!(verify_session(&token, secret, now + 4000).is_none());

        // Tampered payload
        let mut tampered = token.clone();
        tampered.replace_range(0..1, if tampered.starts_with('a') { "b" } else { "a" });
        assert!(verify_session(&tampered, secret, now + 100).is_none());
    }

    #[test]
    fn extract_cookie_reads_target_cookie_from_header() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("foo=bar; etheris_session=abc.123; theme=dark"),
        );

        assert_eq!(
            extract_cookie(&headers, "etheris_session").as_deref(),
            Some("abc.123")
        );
        assert_eq!(extract_cookie(&headers, "missing"), None);
    }
}
