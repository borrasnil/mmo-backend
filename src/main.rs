use axum::{
        routing::get,
        response::Html,
        Json,
        Router,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() {
        tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer())
            .init();

        let app = Router::new()
                .route("/", get(home))
                .layer(TraceLayer::new_for_http());

        let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
                .await
                .unwrap();

        tracing::debug!("listening on {}", listener.local_addr().unwrap());

        axum::serve(listener, app).await;
}

async fn home() -> Html<&'static str> {
        Html("<h1>Hello world</h1>")
}

