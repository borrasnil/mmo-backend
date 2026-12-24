mod db;

use std::sync::{Arc, Mutex};
use axum::{
    extract::State,
    routing::get,
    response::Html,
    Json,
    Router,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use tower_http::trace::TraceLayer;
use anyhow::{Result, Context};

#[derive(Clone)]
pub struct AppState {
    db: db::DbPool,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    let db = db::init_db("sqlite:///tmp/backend.db").await?;

    let state = AppState {
        db,
    };

    // Unprotected routes
    let unprotected = Router::new();
        
    // Protected routes with auth layer
    let protected = Router::new();

    // Merge the two routes and add tracing layer
    let app = Router::new()
        .merge(unprotected)
        .merge(protected)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;

    tracing::debug!("listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await;

    Ok(())
}
