use crate::node_interfaces::{MatcherNode, RegistrarNode};
use crate::utils::{calculate_primary_node, error_response_helper, success_response_helper};

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use rustis::{client::Client, commands::ListCommands};
use serde::Deserialize;

#[derive(Clone)]
pub struct DirectorState {
    pub redis_client: Client,
}

#[derive(Debug, Deserialize)]
struct FindRegistrarPayload {
    pub client_id: String,
}

#[derive(Debug, Deserialize)]
struct FindMatcherPayload {
    pub object_id: String,
}

// in redis registrar_nodes = LIST OF { address: string, capacity: int }
// in redis matcher_nodes = LIST OF { address: string, capacity: int }

async fn find_registrar(
    State(director_state): State<DirectorState>,
    Json(payload): Json<FindRegistrarPayload>,
) -> impl IntoResponse {
    // validation
    if payload.client_id.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(error_response_helper("client-id is empty")),
        );
    }

    let registrar_nodes_from_redis: Vec<String> = match director_state
        .redis_client
        .lrange("registrar_nodes", 0, -1)
        .await
    {
        Ok(nodes) => nodes,
        Err(error) => {
            tracing::error!("Redis error: {:?}", error);
            // crash even if atleast one node entry from redis is malformed
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(error_response_helper("Internal server error")),
            );
        }
    };

    let nodes: Result<Vec<RegistrarNode>, _> = registrar_nodes_from_redis
        .iter()
        .map(|node| serde_json::from_str(node))
        .collect();

    let nodes = match nodes {
        Ok(parsed_nodes) => parsed_nodes,
        Err(err) => {
            tracing::error!("Parsing error: {:?}", err);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(error_response_helper("Failed to parse node data")),
            );
        }
    };

    let primary_node = calculate_primary_node(nodes, payload.client_id);

    if let Some(node) = primary_node {
        (StatusCode::OK, Json(success_response_helper(&node.address)))
    } else {
        tracing::warn!("no registrar node found!");
        (StatusCode::NOT_FOUND, Json(success_response_helper("")))
    }
}

async fn find_matcher(
    State(director_state): State<DirectorState>,
    Json(payload): Json<FindMatcherPayload>,
) -> impl IntoResponse {
    // validation
    if payload.object_id.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(error_response_helper("object-id is empty")),
        );
    }

    let matcher_nodes_from_redis: Vec<String> = match director_state
        .redis_client
        .lrange("matcher_nodes", 0, -1)
        .await
    {
        Ok(nodes) => nodes,
        Err(error) => {
            tracing::error!("Redis error: {:?}", error);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(error_response_helper("Internal server error")),
            );
        }
    };

    let nodes: Result<Vec<MatcherNode>, _> = matcher_nodes_from_redis
        .iter()
        .map(|node| serde_json::from_str(node))
        .collect();

    let nodes = match nodes {
        Ok(parsed_nodes) => parsed_nodes,
        Err(err) => {
            tracing::error!("Parsing error: {:?}", err);
            // crash even if atleast one node entry from redis is malformed
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(error_response_helper("Failed to parse node data")),
            );
        }
    };

    let primary_node = calculate_primary_node(nodes, payload.object_id);

    if let Some(node) = primary_node {
        (StatusCode::OK, Json(success_response_helper(&node.address)))
    } else {
        tracing::warn!("no matcher node found");
        (StatusCode::NOT_FOUND, Json(success_response_helper("")))
    }
}

async fn root() -> &'static str {
    "ida directory service"
}

pub fn create_app_with_state(state: DirectorState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/find_registrar", post(find_registrar))
        .route("/find_matcher", post(find_matcher))
        .with_state(state)
}
