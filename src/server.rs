use crate::handlers::{AppState, init};
use actix_web::{App, HttpServer, web};
use dotenv::dotenv;
use reqwest::Client;
use std::{env, time::Duration};

#[derive(Clone, Debug)]
pub struct Settings {
    pub host: String,
    pub port: u16,
    /// Адрес основного сервиса (FastAPI), куда вносится результат.
    pub main_service_url: String,
    /// Ключ на 8 байт для псевдоавторизации в основном сервисе.
    pub token: String,
}

impl Settings {
    pub fn new() -> Self {
        dotenv().ok();
        let var = |name: &str, default: &str| env::var(name).unwrap_or_else(|_| default.to_string());
        Self {
            host: var("HOST", "127.0.0.1"),
            port: var("LISTEN_PORT", "8001").parse().expect("LISTEN_PORT must be a port number"),
            main_service_url: var("MAIN_SERVICE_URL", "http://127.0.0.1:8000").trim_end_matches('/').to_string(),
            token: var("ASYNC_TOKEN", "IsoArch8"),
        }
    }
}

pub async fn start_server(settings: Settings) -> std::io::Result<()> {
    let client = Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .expect("HTTP client");
    let state = AppState { settings: settings.clone(), client };
    println!(
        "Async rotation service on http://{}:{} → main service {}",
        settings.host, settings.port, settings.main_service_url
    );
    HttpServer::new(move || App::new().app_data(web::Data::new(state.clone())).configure(init))
        .bind((settings.host.clone(), settings.port))?
        .run()
        .await
}
