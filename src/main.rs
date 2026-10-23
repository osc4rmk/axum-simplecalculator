use axum::{
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index_handler))
        .route("/calculate", post(calculate_handler));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Server running at http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn index_handler() -> impl IntoResponse {
    match tokio::fs::read_to_string("index.html").await {
        Ok(html) => Html(html).into_response(),
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error loading index.html file",
        )
        .into_response(),
    }
}

#[derive(Deserialize)]
struct CalcRequest {
    a: f64,
    b: f64,
    op: String,
}

#[derive(Serialize)]
struct CalcResponse {
    result: f64,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

async fn calculate_handler(
    Json(payload): Json<CalcRequest>,
) -> Result<Json<CalcResponse>, (StatusCode, Json<ErrorResponse>)> {
    let result = match payload.op.as_str() {
        "+" => payload.a + payload.b,
        "-" => payload.a - payload.b,
        "*" => payload.a * payload.b,
        "/" => {
            if payload.b == 0.0 {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(ErrorResponse { error: "Division by zero".to_string() }),
                ));
            }
            payload.a / payload.b
        }
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse { error: "Invalid operator".to_string() }),
            ));
        }
    };

    Ok(Json(CalcResponse { result }))
}