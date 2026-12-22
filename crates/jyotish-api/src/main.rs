//! `jyotish-api`: serve the API on `0.0.0.0:$PORT` (default 8080).

use jyotish_api::{app, Config};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("admin") {
        let config = Config::from_env();
        let result = jyotish_api::db::Db::open(&config.db_path).and_then(|db| {
            jyotish_api::admin::run(&db, &args[1..], jyotish_api::Clock::now(&jyotish_api::SystemClock))
        });
        match result {
            Ok(out) => println!("{out}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return;
    }
    serve();
}

#[tokio::main]
async fn serve() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();
    let config = Config::from_env();
    for warning in jyotish_api::startup_warnings(&config) {
        tracing::warn!("{warning}");
    }
    match &config.ephe_path {
        Some(path) => jyotish_ephemeris::set_ephemeris_path(path),
        None => tracing::warn!("JYOTISH_EPHE_PATH not set: using the built-in Moshier ephemeris"),
    }
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8080);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.expect("bind the port");
    tracing::info!("jyotish-api {} listening on port {port}", env!("CARGO_PKG_VERSION"));
    let app = app(config).into_make_service_with_connect_info::<std::net::SocketAddr>();
    axum::serve(listener, app).with_graceful_shutdown(shutdown()).await.expect("serve");
}

/// Resolves on Ctrl-C or SIGTERM, so in-flight requests finish first.
async fn shutdown() {
    let ctrl_c = async { tokio::signal::ctrl_c().await.expect("listen for Ctrl-C") };
    #[cfg(unix)]
    let term = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("listen for SIGTERM")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
}
