use crate::{
    config::{Config, Network},
    dune::DuneClient,
    score::{DormancySignals, assess},
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Serialize;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    networks: Vec<Network>,
    dune: Option<DuneClient>,
}

pub fn router(config: Config) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/networks", get(networks))
        .route("/v1/assess", post(assessment))
        .route("/v1/dune/{network}", get(dune_results))
        .with_state(Arc::new(AppState {
            networks: config.networks,
            dune: config.dune_api_key.map(DuneClient::new),
        }))
}

async fn health() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

async fn networks(State(state): State<Arc<AppState>>) -> Json<Vec<Network>> {
    Json(state.networks.clone())
}

async fn assessment(Json(signals): Json<DormancySignals>) -> Response {
    match assess(&signals) {
        Ok(result) => Json(result).into_response(),
        Err(message) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"error": message})),
        )
            .into_response(),
    }
}

#[derive(Serialize)]
struct DuneResult {
    network: &'static str,
    query_id: u64,
    data: Value,
}

async fn dune_results(Path(slug): Path<String>, State(state): State<Arc<AppState>>) -> Response {
    let Some(network) = state.networks.iter().find(|network| network.slug == slug) else {
        return error(StatusCode::NOT_FOUND, "unsupported network");
    };
    let Some(query_id) = network.dune_query_id else {
        return error(
            StatusCode::SERVICE_UNAVAILABLE,
            "network query is not configured",
        );
    };
    let Some(client) = &state.dune else {
        return error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Dune API key is not configured",
        );
    };

    match client.latest_query_result(query_id).await {
        Ok(data) => Json(DuneResult {
            network: network.slug,
            query_id,
            data,
        })
        .into_response(),
        Err(error_value) => {
            tracing::error!(error = %error_value, network = network.slug, "Dune request failed");
            error(StatusCode::BAD_GATEWAY, "Dune request failed")
        }
    }
}

fn error(status: StatusCode, message: &'static str) -> Response {
    (status, Json(json!({"error": message}))).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    fn test_config() -> Config {
        Config {
            bind: "127.0.0.1:0".parse().unwrap(),
            dune_api_key: None,
            networks: vec![Network {
                slug: "ethereum",
                name: "Ethereum",
                chain_id: 1,
                dune_query_id: None,
            }],
        }
    }

    #[tokio::test]
    async fn health_endpoint_works() {
        let response = router(test_config())
            .oneshot(Request::get("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn unsupported_network_is_not_found() {
        let response = router(test_config())
            .oneshot(Request::get("/v1/dune/base").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
