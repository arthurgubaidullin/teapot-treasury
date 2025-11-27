use axum::{extract::MatchedPath, http::Request};
use sqlx::{
    migrate,
    sqlite::{SqliteAutoVacuum, SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};
use std::{env, error::Error, str::FromStr as _};
use tower_http::trace::TraceLayer;
use tracing::info_span;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

static DEFAULT_HOST: &str = "127.0.0.1";
static DEFAULT_PORT: &str = "3000";
static DEFAULT_DATABASE_FILE: &str = "teapot-treasury.db";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                format!(
                    "{}=debug,tower_http=debug,axum::rejection=trace",
                    env!("CARGO_CRATE_NAME")
                )
                .into()
            }),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_file =
        env::var("DATABASE_FILE").unwrap_or_else(|_| DEFAULT_DATABASE_FILE.to_string());

    let options = SqliteConnectOptions::from_str(&database_file)?
        .create_if_missing(true)
        .foreign_keys(true)
        .auto_vacuum(SqliteAutoVacuum::Full)
        .journal_mode(SqliteJournalMode::Persist);

    let connections = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(options);

    migrate!("../migrations").run(&connections).await?;

    let sqlite_repository = sqlite_repository::SqliteRepository::new(connections);

    let router = web_service::router(service::Service::new(sqlite_repository));

    let app = router.layer(
        TraceLayer::new_for_http().make_span_with(|request: &Request<_>| {
            let matched_path = request
                .extensions()
                .get::<MatchedPath>()
                .map(MatchedPath::as_str);

            info_span!(
                "http_request",
                method = ?request.method(),
                matched_path,
                some_other_field = tracing::field::Empty,
            )
        }),
    );

    let host = env::var("HOST").unwrap_or_else(|_| DEFAULT_HOST.to_string());

    let port = env::var("PORT").unwrap_or_else(|_| DEFAULT_PORT.to_string());

    let addr = format!("{host}:{port}");

    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::debug!("listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}
