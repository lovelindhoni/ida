// DONE: gets client_id, returns the right registrar address
// DONE: gets object_id, returns the right matcher addresse

// active registrars, matchers is fetched via a single node redis (possibly zookeeper, consul, extendable via user??)

// TODO: better tracing and tests

mod http_server;
mod node_interfaces;
mod utils;

use crate::http_server::{DirectorState, create_app_with_state};

use rustis::client::Client;
use std::error::Error;

const _DEFAULT_REGISTRAR_NODE_WEIGHT: usize = 1;
const _DEFAULT_MATCHER_NODE_WEIGHT: usize = 1;

// TODO: MOVE TO ENV
const REDIS_ADDRESS: &str = "127.0.0.1";
const REDIS_PORT: u16 = 6379;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt::init();
    // TODO: implement client-side caching
    let redis_client = Client::connect(format!("{REDIS_ADDRESS}:{REDIS_PORT}")).await?;
    // TODO: might switch to pooled redis clients instead
    let director_state = DirectorState { redis_client };

    let app = create_app_with_state(director_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:6161").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
