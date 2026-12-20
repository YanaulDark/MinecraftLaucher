use lighty_launcher::prelude::*;
use lighty_event::{EventBus, Event, LaunchEvent, JavaEvent, LoaderEvent};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
struct InstanceInfo {
    name: String,
    loader: String,
    mc_version: String,
    loader_version: String,
}

#[derive(Serialize, Deserialize, Default)]
struct LauncherConfig {
    username: String,
}

fn config_path() -> PathBuf {
    AppState::config_dir().join("launcher_config.json")
}

fn load_config() -> LauncherConfig {
    fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_config(cfg: &LauncherConfig) -> Result<(), String> {
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(config_path(), json).map_err(|e| e.to_string())
}

/// Получить список уже установленных экземпляров
#[tauri::command]
fn list_instances() -> Result<Vec<InstanceInfo>, String> {
    let data_dir = AppState::data_dir();
    let mut instances = Vec::new();

    if let Ok(entries) = fs::read_dir(data_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            // Пропускаем служебные каталоги
            if name == "libraries" || name == "assets" || name == "versions" {
                continue;
            }
            // Пытаемся прочитать метаданные экземпляра (если есть)
            // Здесь упрощённо: имя экземпляра = instance-{loader}-{mc_version}
            if let Some((loader, mc_version)) = parse_instance_name(&name) {
                instances.push(InstanceInfo {
                    name,
                    loader,
                    mc_version,
                    loader_version: String::new(), // можно уточнить из конфига
                });
            }
        }
    }
    Ok(instances)
}

fn parse_instance_name(name: &str) -> Option<(String, String)> {
    // Ожидаем формат: instance-{loader}-{mc_version}
    let rest = name.strip_prefix("instance-")?;
    let parts: Vec<&str> = rest.splitn(2, '-').collect();
    if parts.len() == 2 {
        Some((parts[0].to_string(), parts[1].to_string()))
    } else {
        None
    }
}

/// Сохранить имя пользователя
#[tauri::command]
fn save_username(username: String) -> Result<(), String> {
    let mut cfg = load_config();
    cfg.username = username;
    save_config(&cfg)
}

/// Загрузить имя пользователя
#[tauri::command]
fn load_username() -> Result<String, String> {
    Ok(load_config().username)
}

/// Запустить существующий экземпляр (если не установлен — установит при первом запуске)
#[tauri::command]
async fn launch_instance(
    instance_name: String,
    loader: String,
    loader_version: String,
    mc_version: String,
    username: String,
) -> Result<String, String> {
    let loader_enum = match loader.as_str() {
        "vanilla" => Loader::Vanilla,
        "fabric" => Loader::Fabric,
        "forge" => Loader::Forge,
        "quilt" => Loader::Quilt,
        "neoforge" => Loader::NeoForge,
        _ => return Err(format!("Неизвестный загрузчик: {}", loader)),
    };

    let event_bus = EventBus::new(1000);
    let mut receiver = event_bus.subscribe();

    tokio::spawn(async move {
        while let Ok(event) = receiver.next().await {
            match event {
                Event::Launch(LaunchEvent::Launched { version, pid }) => {
                    println!("[Запуск] {} PID={}", version, pid);
                }
                Event::Launch(LaunchEvent::NotLaunched { error, .. }) => {
                    println!("[Ошибка] {}", error);
                }
                _ => {}
            }
        }
    });

    let mut instance = VersionBuilder::new(
        &instance_name,
        loader_enum,
        &loader_version,
        &mc_version,
    );

    let mut auth = OfflineAuth::new(&username);
    let profile = auth.authenticate(None).await.map_err(|e| e.to_string())?;

    instance
        .launch(&profile, JavaDistribution::Temurin)
        .with_event_bus(&event_bus)
        .with_jvm_options()
        .set("Xmx", "4G")
        .set("Xms", "2G")
        .done()
        .run()
        .await
        .map_err(|e| e.to_string())?;

    Ok(format!("Экземпляр {} запущен", instance_name))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    AppState::init("MyLauncher").expect("AppState init failed");

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_instances,
            save_username,
            load_username,
            fetch_minecraft_versions,
            fetch_loader_versions,
            launch_instance,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
async fn fetch_minecraft_versions() -> Result<Vec<String>, String> {
    let url = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
    let resp: serde_json::Value = reqwest::get(url).await
        .map_err(|e| e.to_string())?
        .json().await.map_err(|e| e.to_string())?;

    let versions = resp["versions"]
        .as_array()
        .ok_or("no versions")?
        .iter()
        .filter_map(|v| v["id"].as_str().map(String::from))
        .collect();
    Ok(versions)
}

#[tauri::command]
async fn fetch_loader_versions(loader: String) -> Result<Vec<String>, String> {
    match loader.as_str() {
        "fabric" => {
            let url = "https://meta.fabricmc.net/v2/versions/loader";
            let resp: Vec<serde_json::Value> = reqwest::get(url).await
                .map_err(|e| e.to_string())?
                .json().await.map_err(|e| e.to_string())?;
            Ok(resp.iter().filter_map(|v| v["version"].as_str().map(String::from)).collect())
        }
        "quilt" => {
            let url = "https://meta.quiltmc.org/v3/versions/loader";
            let resp: Vec<serde_json::Value> = reqwest::get(url).await
                .map_err(|e| e.to_string())?
                .json().await.map_err(|e| e.to_string())?;
            Ok(resp.iter().filter_map(|v| v["version"].as_str().map(String::from)).collect())
        }
        "forge" => {
            let url = "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";
            let resp: serde_json::Value = reqwest::get(url).await
                .map_err(|e| e.to_string())?
                .json().await.map_err(|e| e.to_string())?;
            let promos = resp["promos"].as_object().ok_or("no promos")?;
            let mut versions: Vec<String> = promos.values()
                .filter_map(|v| v.as_str().map(String::from))
                .collect();
            versions.sort();
            versions.dedup();
            Ok(versions)
        }
        "neoforge" => {
            // NeoForge: парсим maven-metadata.xml
            let url = "https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml";
            let xml = reqwest::get(url).await.map_err(|e| e.to_string())?.text().await.map_err(|e| e.to_string())?;
            // Простой парсинг <version>...</version>
            let versions: Vec<String> = xml.split("<version>")
                .skip(1)
                .filter_map(|s| s.split("</version>").next().map(String::from))
                .collect();
            Ok(versions)
        }
        _ => Ok(vec![]),
    }
}
