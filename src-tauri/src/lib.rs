use lighty_launcher::prelude::*;
use lighty_event::{EventBus, Event, LaunchEvent, JavaEvent, LoaderEvent};

#[tauri::command]
async fn launch_game(
    version: String,
    loader: String,
    loader_version: String,
    username: String,
) -> Result<String, String> {
    AppState::init("MyLauncher").map_err(|e| e.to_string())?;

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
                Event::Loader(LoaderEvent::FetchingData { loader, minecraft_version, .. }) => {
                    println!("[Загрузка] Получение метаданных: {} {}", loader, minecraft_version);
                }
                Event::Loader(LoaderEvent::DataFetched { .. }) => {
                    println!("[Загрузка] Метаданные получены");
                }
                Event::Java(JavaEvent::JavaDownloadStarted { distribution, version, total_bytes }) => {
                    println!("[Java] Начало загрузки {} {} ({:.1} MB)", distribution, version, total_bytes as f64 / 1_000_000.0);
                }
                Event::Java(JavaEvent::JavaDownloadProgress { bytes }) => {
                    println!("[Java] Загружено {} bytes", bytes);
                }
                Event::Java(JavaEvent::JavaDownloadCompleted { .. }) => {
                    println!("[Java] Загрузка завершена");
                }
                Event::Launch(LaunchEvent::InstallStarted { version, total_bytes }) => {
                    println!("[Установка] Начало установки {} ({:.1} MB)", version, total_bytes as f64 / 1_000_000.0);
                }
                Event::Launch(LaunchEvent::InstallProgress { bytes }) => {
                    println!("[Установка] Загружено {} bytes", bytes);
                }
                Event::Launch(LaunchEvent::InstallCompleted { version, .. }) => {
                    println!("[Установка] {} установка завершена", version);
                }
                Event::Launch(LaunchEvent::Launched { version, pid }) => {
                    println!("[Запуск] Игра запущена! version={}, PID={}", version, pid);
                }
                Event::Launch(LaunchEvent::NotLaunched { error, .. }) => {
                    println!("[Запуск] Ошибка запуска: {}", error);
                }
                _ => {}
            }
        }
    });

    let mut instance = VersionBuilder::new(
        &format!("instance-{}-{}", loader, version),
        loader_enum,
        &loader_version,
        &version,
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

    Ok(format!("Игра {} {} запущена", loader, version))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![launch_game])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
