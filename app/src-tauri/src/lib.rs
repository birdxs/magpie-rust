//! Kestrel Desktop: a Tauri shell that starts and stops the bundled `kestrel`
//! gateway, writes its config, and shows `/kestrel/status`.

pub mod config;
pub mod gateway;

use std::{collections::BTreeMap, path::PathBuf};

use gateway::{Gateway, GatewayState};
use serde_json::{Value, json};

fn config_path() -> Result<PathBuf, String> {
    config::config_path()
        .ok_or_else(|| "cannot find a config directory: set HOME or KESTREL_CONFIG".into())
}

#[tauri::command]
fn load_setup() -> Result<config::Setup, String> {
    Ok(config::load(&config_path()?))
}

#[tauri::command]
fn save_setup(setup: config::SetupInput) -> Result<Value, String> {
    config::validate_listen(&setup.listen)?;
    let path = gateway::init(
        &gateway::kestrel_binary(),
        &config_path()?,
        &setup.upstream,
        &setup.listen,
        &setup.model,
    )?;
    Ok(json!({"path": path}))
}

#[tauri::command]
fn save_settings(settings: BTreeMap<String, u64>) -> Result<(), String> {
    config::save_settings(&config_path()?, &settings)
}

#[tauri::command]
fn gateway_state(gateway: tauri::State<Gateway>) -> GatewayState {
    gateway.state()
}

#[tauri::command]
async fn start_gateway(gateway: tauri::State<'_, Gateway>) -> Result<GatewayState, String> {
    Ok(gateway.start(&gateway::kestrel_binary(), &config_path()?))
}

#[tauri::command]
fn stop_gateway(gateway: tauri::State<Gateway>) -> GatewayState {
    gateway.stop()
}

#[tauri::command]
async fn gateway_status(gateway: tauri::State<'_, Gateway>) -> Result<Option<Value>, String> {
    gateway.status()
}

pub fn run() {
    tauri::Builder::default()
        .manage(Gateway::default())
        .invoke_handler(tauri::generate_handler![
            load_setup,
            save_setup,
            save_settings,
            gateway_state,
            start_gateway,
            stop_gateway,
            gateway_status
        ])
        .build(tauri::generate_context!())
        .expect("error while building Kestrel Desktop")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                use tauri::Manager;
                app.state::<Gateway>().stop();
            }
        });
}
