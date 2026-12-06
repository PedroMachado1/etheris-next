use std::sync::Arc;

use etheris_database::EtherisDatabase;

use crate::config::ApiConfig;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<EtherisDatabase>,
    pub config: Arc<ApiConfig>,
    pub http: reqwest::Client,
}

impl AppState {
    pub fn new(db: Arc<EtherisDatabase>, config: Arc<ApiConfig>) -> Self {
        Self {
            db,
            config,
            http: reqwest::Client::new(),
        }
    }
}
