use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use common::{ApiResponse, Subdomain, UpdateSubdomainResponseRequest};
use uuid::Uuid;

use crate::{
    AppState,
    handlers::utils::{error_response, success_response},
    models::SubdomainDb,
    services::subdomain_generator,
};

pub async fn create_subdomain(
    State(state): State<AppState>,
    user_id: Uuid,
) -> Result<Json<ApiResponse<Subdomain>>, StatusCode> {
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM subdomains WHERE user_id = $1")
        .bind(user_id)
        .fetch_one(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if count.0 >= state.config.limits.max_subdomains_per_user {
        return error_response("Subdomain limit reached");
    }

    let mut attempts = 0;
    let max_attempts = 10;
    let subdomain_name = loop {
        let generated = subdomain_generator::generate_subdomain();

        let existing =
            sqlx::query_as::<_, SubdomainDb>("SELECT * FROM subdomains WHERE subdomain = $1")
                .bind(&generated)
                .fetch_optional(&state.db)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

        if existing.is_none() {
            break generated;
        }

        attempts += 1;
        if attempts >= max_attempts {
            return error_response("Failed to generate unique subdomain");
        }
    };

    let subdomain_id = Uuid::new_v4();
    let subdomain = sqlx::query_as::<_, SubdomainDb>(
        "INSERT INTO subdomains (id, user_id, subdomain) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(subdomain_id)
    .bind(user_id)
    .bind(&subdomain_name)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let ws_message = common::websocket::WsMessage::SubdomainCreated {
        subdomain: subdomain.clone().into(),
    };

    if let Ok(json) = serde_json::to_string(&ws_message) {
        let _ = state.request_tx.send(json);
    }

    success_response(subdomain.into())
}

pub async fn list_subdomains(
    State(state): State<AppState>,
    user_id: Uuid,
) -> Result<Json<ApiResponse<Vec<Subdomain>>>, StatusCode> {
    let subdomains = sqlx::query_as::<_, SubdomainDb>(
        "SELECT * FROM subdomains WHERE user_id = $1 ORDER BY created_at DESC",
    )
    .bind(user_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut subdomains: Vec<Subdomain> = subdomains.into_iter().map(|s| s.into()).collect();

    // If subdomain configuration is disabled, normalize all response settings to 200 OK
    if !state.config.auth.enable_subdomain_configuration {
        for subdomain in &mut subdomains {
            subdomain.response_status_code = 200;
            subdomain.response_headers.clear();
            subdomain.response_body = None;
        }
    }

    success_response(subdomains)
}

pub async fn delete_subdomain(
    State(state): State<AppState>,
    user_id: Uuid,
    Path(subdomain_id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    let subdomain =
        sqlx::query_as::<_, SubdomainDb>("SELECT * FROM subdomains WHERE id = $1 AND user_id = $2")
            .bind(subdomain_id)
            .bind(user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if subdomain.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    sqlx::query("DELETE FROM subdomains WHERE id = $1")
        .bind(subdomain_id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    success_response(())
}

pub async fn delete_all_subdomains(
    State(state): State<AppState>,
    user_id: Uuid,
) -> Result<Json<ApiResponse<()>>, StatusCode> {
    sqlx::query("DELETE FROM subdomains WHERE user_id = $1")
        .bind(user_id)
        .execute(&state.db)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    success_response(())
}

pub async fn update_subdomain_response(
    State(state): State<AppState>,
    user_id: Uuid,
    Path(subdomain_id): Path<Uuid>,
    Json(payload): Json<UpdateSubdomainResponseRequest>,
) -> Result<Json<ApiResponse<Subdomain>>, StatusCode> {
    // Check if subdomain configuration is enabled
    if !state.config.auth.enable_subdomain_configuration {
        return error_response("Subdomain configuration is disabled.");
    }

    // Verify ownership
    let subdomain =
        sqlx::query_as::<_, SubdomainDb>("SELECT * FROM subdomains WHERE id = $1 AND user_id = $2")
            .bind(subdomain_id)
            .bind(user_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if subdomain.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    // Validate status code
    if payload.response_status_code < 100 || payload.response_status_code > 599 {
        return error_response("Invalid status code. Must be between 100 and 599");
    }

    // Update subdomain response configuration
    let updated_subdomain = sqlx::query_as::<_, SubdomainDb>(
        "UPDATE subdomains 
         SET response_status_code = $1, response_headers = $2, response_body = $3 
         WHERE id = $4 
         RETURNING *",
    )
    .bind(payload.response_status_code)
    .bind(sqlx::types::Json(&payload.response_headers))
    .bind(&payload.response_body)
    .bind(subdomain_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    success_response(updated_subdomain.into())
}
