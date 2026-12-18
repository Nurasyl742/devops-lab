use axum::{extract::State, routing::get, Json, Router};
use rusqlite::Connection;
use serde::Serialize;
use std::env;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

type DbState = Arc<Mutex<Connection>>;

#[derive(Serialize)]
struct ApiResponse{
	status: &'static str,
	service: &'static str,
	language: &'static str,
	container: String,
	timestamp: u64,
	total_hits: i64,
}

async fn root(State(db): State<DbState>) -> Json<ApiResponse> {
    let container = env::var("HOSTNAME").unwrap_or_else(|_| "dori-api".to_string());
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let total_hits = {
        let conn = db.lock().unwrap();
        conn.execute(
            "INSERT INTO hits (container, timestamp) VALUES (?1, ?2)",
            (&container, timestamp as i64),
        )
        .ok();
        conn.query_row("SELECT COUNT(*) FROM hits", [], |row| row.get(0))
            .unwrap_or(0)
    };

    Json(ApiResponse {
        status: "ok",
        service: "dori-api",
        language: "rust",
        container,
        timestamp,
        total_hits,
    })
}

async fn health() -> &'static str {
    "OK"
}

#[tokio::main]
async fn main() {
    let db_path = env::var("DB_PATH").unwrap_or_else(|_| "/data/dori.db".to_string());
    let conn = Connection::open(&db_path).expect("SQLite базасын ашу мүмкін болмады");

    conn.execute(
        "CREATE TABLE IF NOT EXISTS hits (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            container TEXT NOT NULL,
            timestamp INTEGER NOT NULL
        )",
        [],
    )
    .expect("hits кестесін құру мүмкін болмады");

    let state: DbState = Arc::new(Mutex::new(conn));

    let app = Router::new()
        .route("/", get(root))
        .route("/api", get(root))
        .route("/api/", get(root))
        .route("/health", get(health))
        .route("/api/health", get(health))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:80").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
