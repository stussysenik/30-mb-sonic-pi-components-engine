mod materials;
mod sonic;
mod customizer;
mod audio;

use axum::{
    extract::{Json, State, Path},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tokio::sync::Mutex;
use serde::Deserialize;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

use materials::*;
use sonic::*;
use customizer::*;
use audio::*;

static LOOKBOOK_HTML: &str = include_str!("../templates/lookbook.html");
static CUSTOMIZER_HTML: &str = include_str!("../templates/customizer.html");
static TRANSCRIBER_HTML: &str = include_str!("../templates/transcriber.html");

struct AppState {
    library: Vec<Material>,
    outputs: Vec<GarmentOutput>,
}

#[tokio::main]
async fn main() {
    let state = Arc::new(Mutex::new(AppState {
        library: get_material_library(),
        outputs: Vec::new(),
    }));

    let app = Router::new()
        .route("/", get(serve_lookbook))
        .route("/customizer", get(serve_customizer))
        .route("/transcriber", get(serve_transcriber))
        .route("/output/:id", get(serve_output))
        .route("/api/materials", get(api_materials))
        .route("/api/customize", post(api_customize))
        .route("/api/outputs", get(api_outputs))
        .route("/api/play-material/:id", post(api_play_material))
        .route("/api/transcribe", post(api_transcribe))
        .nest_service("/static", ServeDir::new("static"))
        .layer(CorsLayer::permissive())
        .with_state(state);

    println!("╔══════════════════════════════════════════╗");
    println!("║   ATELIER ENGINE v0.2 — Audio→Sonic Pi   ║");
    println!("║   http://localhost:8080                  ║");
    println!("║                                          ║");
    println!("║   /           — Material Lookbook        ║");
    println!("║   /customizer — Garment Composer         ║");
    println!("║   /transcriber — Audio Transcription     ║");
    println!("╚══════════════════════════════════════════╝");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// ─── Route Handlers ─────────────────────────────────────────────────

async fn serve_lookbook() -> Html<String> {
    play_page_turn();
    let library = get_material_library();
    let library_json = serde_json::to_string(&library).unwrap_or_default();
    Html(LOOKBOOK_HTML.replace("{library_json}", &library_json))
}

async fn serve_customizer() -> Html<String> {
    let library = get_material_library();
    let library_json = serde_json::to_string(&library).unwrap_or_default();
    Html(CUSTOMIZER_HTML.replace("{library_json}", &library_json))
}

async fn serve_transcriber() -> Html<String> {
    Html(TRANSCRIBER_HTML.to_string())
}

async fn serve_output(id: Path<String>, State(state): State<Arc<Mutex<AppState>>>) -> Html<String> {
    let state = state.lock().await;
    match state.outputs.iter().find(|o| o.id == *id) {
        Some(output) => Html(format!("<html><body><pre>{}</pre><br><pre>{}</pre></body></html>",
            output.output_code, output.sound_composition)),
        None => Html("<html><body><h1>Not Found</h1><a href=\"/\">Home</a></body></html>".into()),
    }
}

async fn api_materials(State(state): State<Arc<Mutex<AppState>>>) -> Json<Vec<Material>> {
    let state = state.lock().await;
    Json(state.library.clone())
}

async fn api_customize(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(req): Json<CustomizerRequest>,
) -> impl IntoResponse {
    let mut state = state.lock().await;
    match build_output(req, &state.library) {
        Ok(response) => {
            play_customizer_build();
            state.outputs.push(response.output.clone());
            (StatusCode::OK, Json(serde_json::json!(response))).into_response()
        }
        Err(e) => (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": e }))).into_response(),
    }
}

async fn api_outputs(State(state): State<Arc<Mutex<AppState>>>) -> Json<Vec<GarmentOutput>> {
    let state = state.lock().await;
    Json(state.outputs.clone())
}

async fn api_play_material(
    Path(id): Path<String>,
    State(state): State<Arc<Mutex<AppState>>>,
) -> StatusCode {
    let state = state.lock().await;
    if let Some(mat) = state.library.iter().find(|m| m.id == id) {
        play_material_sound(
            mat.sound_profile.base_note,
            mat.sound_profile.overtone,
            &mat.sound_profile.synth_type,
            mat.sound_profile.release,
            mat.sound_profile.cutoff,
        );
        StatusCode::OK
    } else {
        StatusCode::NOT_FOUND
    }
}

// ─── Audio Transcription API ────────────────────────────────────────

#[derive(Deserialize)]
struct TranscribeRequest {
    audio_base64: String,
    sample_rate: Option<u32>,
}

async fn api_transcribe(
    Json(req): Json<TranscribeRequest>,
) -> impl IntoResponse {
    // Decode base64 audio
    let audio_bytes = match base64_decode(&req.audio_base64) {
        Some(b) => b,
        None => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "error": "Invalid audio data"
        }))).into_response(),
    };

    let sample_rate = req.sample_rate.unwrap_or(44100);

    // Convert bytes to samples (assume 16-bit signed PCM mono)
    let samples = bytes_to_samples(&audio_bytes);

    if samples.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({
            "error": "No audio samples decoded"
        }))).into_response();
    }

    // Run the transcription pipeline
    let result = transcribe_audio(&samples, sample_rate);

    (StatusCode::OK, Json(serde_json::json!(result))).into_response()
}

fn base64_decode(input: &str) -> Option<Vec<u8>> {
    // Strip data URL prefix if present
    let data = if input.contains(',') {
        input.split(',').next_back().unwrap_or(input)
    } else {
        input
    };

    // Simple base64 decoder
    let mut result = Vec::new();
    let mut buf: u32 = 0;
    let mut bits = 0;

    for c in data.bytes() {
        let val = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => continue,
        };
        buf = (buf << 6) | val as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            result.push((buf >> bits) as u8);
            buf &= (1 << bits) - 1;
        }
    }

    if result.is_empty() { None } else { Some(result) }
}

fn bytes_to_samples(bytes: &[u8]) -> Vec<f64> {
    let mut samples = Vec::with_capacity(bytes.len() / 2);
    for chunk in bytes.chunks_exact(2) {
        let sample = i16::from_le_bytes([chunk[0], chunk[1]]) as f64 / i16::MAX as f64;
        samples.push(sample);
    }
    samples
}
