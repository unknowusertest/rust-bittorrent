use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::i18n::Language;
use crate::i18n::tr;
use anyhow::{Context, bail};
use bytes::Bytes;
use librqbit::api::TorrentIdOrHash;
use librqbit::dht::DhtPersistenceConfig;
use librqbit::spawn_utils::BlockingSpawner;
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, CreateTorrentOptions, DhtSessionConfig,
    ListenerMode, ListenerOptions, Magnet, ManagedTorrent, Session, SessionOptions,
    SessionPersistenceConfig, TorrentStatsState,
};
use reqwest::StatusCode;
use reqwest::header::{
    ACCEPT, ACCEPT_ENCODING, CONTENT_RANGE, ETAG, IF_RANGE, LAST_MODIFIED, RANGE,
};
use serde::{Deserialize, Serialize};
use tauri::async_runtime::{JoinHandle as AsyncJoinHandle, spawn};
use tokio::io::AsyncWriteExt;
use tokio::sync::watch;

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TorrentState {
    Metadata,
    Checking,
    Downloading,
    Seeding,
    Paused,
    Error,
    Completed,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DownloadSource {
    Torrent,
    External,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TorrentView {
    pub id: String,
    pub name: String,
    pub path: String,
    pub info_hash: String,
    pub category_id: String,
    pub state: TorrentState,
    pub progress: f64,
    pub downloaded: u64,
    pub uploaded: u64,
    pub total: u64,
    pub download_speed: u64,
    pub upload_speed: u64,
    pub peers: u32,
    pub seeds: u32,
    pub error: Option<String>,
    pub source: DownloadSource,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub version: String,
    pub download_dir: String,
    pub torrents: Vec<TorrentView>,
    pub categories: Vec<CategoryView>,
    pub total_download_speed: u64,
    pub total_upload_speed: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatedTorrent {
    pub name: String,
    pub info_hash: String,
    pub magnet: String,
    pub torrent_path: String,
    pub source_path: String,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CloseBehavior {
    #[default]
    Ask,
    Tray,
    Quit,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
struct Settings {
    download_dir: String,
    #[serde(default)]
    close_behavior: CloseBehavior,
    #[serde(default)]
    language: Language,
}

const DEFAULT_CATEGORIES: [(&str, &str); 6] = [
    ("movies", "Фильмы"),
    ("music", "Музыка"),
    ("games", "Игры"),
    ("software", "Программы"),
    ("documents", "Документы"),
    ("other", "Другое"),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Category {
    id: String,
    name: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryView {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
struct CategoriesFile {
    #[serde(default)]
    categories: Vec<Category>,
    #[serde(default)]
    assignments: HashMap<String, String>,
}

#[derive(Clone, Debug)]
struct CategoryStore {
    file: CategoriesFile,
    path: PathBuf,
}

fn default_categories() -> Vec<Category> {
    DEFAULT_CATEGORIES
        .iter()
        .map(|(id, name)| Category {
            id: (*id).to_owned(),
            name: (*name).to_owned(),
        })
        .collect()
}

impl CategoryStore {
    fn load_or_create(path: PathBuf) -> anyhow::Result<Self> {
        let file = if path.exists() {
            let bytes = std::fs::read(&path)
                .with_context(|| tr_path("не удалось прочитать", "failed to read", &path))?;
            match serde_json::from_slice::<CategoriesFile>(&bytes) {
                Ok(mut file) => {
                    if file.categories.is_empty() {
                        file.categories = default_categories();
                    }
                    if !file
                        .categories
                        .iter()
                        .any(|category| category.id == "other")
                    {
                        file.categories.push(Category {
                            id: "other".to_owned(),
                            name: "Другое".to_owned(),
                        });
                    }
                    let known: HashSet<String> = file
                        .categories
                        .iter()
                        .map(|category| category.id.clone())
                        .collect();
                    file.assignments
                        .retain(|_, category_id| known.contains(category_id));
                    file
                }
                Err(_) => {
                    let backup = path.with_extension("json.bak");
                    let _ = std::fs::copy(&path, &backup);
                    CategoriesFile {
                        categories: default_categories(),
                        assignments: HashMap::new(),
                    }
                }
            }
        } else {
            CategoriesFile {
                categories: default_categories(),
                assignments: HashMap::new(),
            }
        };

        let store = Self { file, path };
        store.save()?;
        Ok(store)
    }

    fn save(&self) -> anyhow::Result<()> {
        let bytes = serde_json::to_vec_pretty(&self.file)?;
        std::fs::write(&self.path, bytes)
            .with_context(|| tr_path("не удалось записать", "failed to write", &self.path))
    }

    fn views(&self) -> Vec<CategoryView> {
        self.file
            .categories
            .iter()
            .map(|category| CategoryView {
                id: category.id.clone(),
                name: category.name.clone(),
            })
            .collect()
    }

    fn set_assignment(&mut self, id: &str, category_id: &str) -> anyhow::Result<()> {
        if !self
            .file
            .categories
            .iter()
            .any(|category| category.id == category_id)
        {
            bail!("{}", tr("Категория не найдена.", "Category not found."));
        }
        self.file
            .assignments
            .insert(id.to_owned(), category_id.to_owned());
        self.save()
    }

    fn clear_assignment(&mut self, id: &str) -> anyhow::Result<()> {
        if self.file.assignments.remove(id).is_some() {
            self.save()?;
        }
        Ok(())
    }
}

struct PendingMagnet {
    id: String,
    name: String,
    output_folder: Option<String>,
    error: Option<String>,
    cancel: Arc<AtomicBool>,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum HttpTaskState {
    Downloading,
    #[default]
    Paused,
    Completed,
    Error,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HttpDownloadRecord {
    id: String,
    url: String,
    name: String,
    temp_path: String,
    final_path: String,
    #[serde(default)]
    downloaded: u64,
    #[serde(default)]
    total: u64,
    #[serde(default)]
    state: HttpTaskState,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    etag: Option<String>,
    #[serde(default)]
    last_modified: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HttpDownloadsFile {
    #[serde(default)]
    downloads: Vec<HttpDownloadRecord>,
}

struct HttpRun {
    cancel: watch::Sender<bool>,
    handle: AsyncJoinHandle<()>,
}

struct SpeedSample {
    at: Instant,
    bytes: u64,
    speed: u64,
}

struct HttpStore {
    file_path: PathBuf,
    tasks: HashMap<String, HttpDownloadRecord>,
    runs: HashMap<String, HttpRun>,
    speed_samples: HashMap<String, SpeedSample>,
}

static NEXT_HTTP_ID: AtomicU64 = AtomicU64::new(0);

impl HttpStore {
    fn load_or_create(file_path: PathBuf) -> anyhow::Result<Self> {
        let mut records = HashMap::new();
        if file_path.exists() {
            let bytes = std::fs::read(&file_path)
                .with_context(|| tr_path("не удалось прочитать", "failed to read", &file_path))?;
            match serde_json::from_slice::<HttpDownloadsFile>(&bytes) {
                Ok(file) => {
                    for mut record in file.downloads {
                        let final_len = file_len(&record.final_path);
                        let temp_len = file_len(&record.temp_path);
                        let final_exists = final_len > 0 || Path::new(&record.final_path).is_file();
                        if record.state == HttpTaskState::Completed {
                            if final_exists {
                                record.downloaded = final_len;
                                record.total = record.total.max(final_len);
                                record.error = None;
                            } else if temp_len > 0 {
                                record.state = HttpTaskState::Paused;
                                record.downloaded = temp_len;
                                record.error = None;
                            } else {
                                record.state = HttpTaskState::Paused;
                                record.downloaded = 0;
                                record.error = None;
                            }
                        } else if final_exists
                            && temp_len == 0
                            && record.total > 0
                            && final_len == record.total
                        {
                            record.state = HttpTaskState::Completed;
                            record.downloaded = final_len;
                            record.error = None;
                        } else {
                            record.downloaded = temp_len;
                            if record.state == HttpTaskState::Downloading {
                                record.state = HttpTaskState::Paused;
                            }
                        }
                        records.insert(record.id.clone(), record);
                    }
                }
                Err(_) => {
                    let backup = file_path.with_extension("json.bak");
                    let _ = std::fs::copy(&file_path, &backup);
                }
            }
        }

        let store = Self {
            file_path,
            tasks: records,
            runs: HashMap::new(),
            speed_samples: HashMap::new(),
        };
        store.save()?;
        Ok(store)
    }

    fn save(&self) -> anyhow::Result<()> {
        let mut downloads: Vec<HttpDownloadRecord> = self.tasks.values().cloned().collect();
        downloads.sort_by(|left, right| left.id.cmp(&right.id));
        let bytes = serde_json::to_vec_pretty(&HttpDownloadsFile { downloads })?;
        std::fs::write(&self.file_path, bytes)
            .with_context(|| tr_path("не удалось записать", "failed to write", &self.file_path))
    }

    fn views(&mut self, assignments: &HashMap<String, String>) -> Vec<TorrentView> {
        let now = Instant::now();
        self.speed_samples
            .retain(|id, _| self.tasks.contains_key(id));

        let ids: Vec<String> = self.tasks.keys().cloned().collect();
        let mut views = Vec::with_capacity(ids.len());
        for id in ids {
            let Some(record) = self.tasks.get(&id).cloned() else {
                continue;
            };
            let speed = if record.state == HttpTaskState::Downloading {
                let sample = self.speed_samples.entry(id.clone()).or_insert(SpeedSample {
                    at: now,
                    bytes: record.downloaded,
                    speed: 0,
                });
                let elapsed = now.duration_since(sample.at).as_secs_f64();
                if elapsed >= 0.25 {
                    sample.speed = (record.downloaded.saturating_sub(sample.bytes) as f64 / elapsed)
                        .round() as u64;
                    sample.at = now;
                    sample.bytes = record.downloaded;
                }
                sample.speed
            } else {
                self.speed_samples.remove(&id);
                0
            };

            let state = match record.state {
                HttpTaskState::Downloading => TorrentState::Downloading,
                HttpTaskState::Paused => TorrentState::Paused,
                HttpTaskState::Completed => TorrentState::Completed,
                HttpTaskState::Error => TorrentState::Error,
            };
            let progress = if record.total > 0 {
                (record.downloaded as f64 / record.total as f64).clamp(0.0, 1.0)
            } else if record.state == HttpTaskState::Completed {
                1.0
            } else {
                0.0
            };
            let category_id = assignments
                .get(&id)
                .cloned()
                .unwrap_or_else(|| "other".to_owned());

            views.push(TorrentView {
                id: record.id.clone(),
                name: record.name.clone(),
                path: Path::new(&record.final_path)
                    .parent()
                    .map(|parent| parent.to_string_lossy().into_owned())
                    .unwrap_or_else(|| record.final_path.clone()),
                info_hash: record.id.clone(),
                category_id,
                state,
                progress,
                downloaded: record.downloaded,
                uploaded: 0,
                total: record.total,
                download_speed: speed,
                upload_speed: 0,
                peers: 0,
                seeds: 0,
                error: record.error.clone(),
                source: DownloadSource::External,
            });
        }
        views
    }
}

#[derive(Clone)]
pub struct EngineState {
    session: Arc<Session>,
    settings: Arc<Mutex<Settings>>,
    settings_path: PathBuf,
    categories: Arc<Mutex<CategoryStore>>,
    pending: Arc<Mutex<HashMap<String, PendingMagnet>>>,
    relocating: Arc<Mutex<HashSet<String>>>,
    http: Arc<Mutex<HttpStore>>,
    http_client: reqwest::Client,
    closing: Arc<AtomicBool>,
    close_prompt_open: Arc<AtomicBool>,
}

impl EngineState {
    pub async fn initialize() -> anyhow::Result<Self> {
        let data_dir = portable_data_dir();
        std::fs::create_dir_all(&data_dir)
            .with_context(|| tr_path("не удалось создать", "failed to create", &data_dir))?;

        let session_dir = data_dir.join("session");
        std::fs::create_dir_all(&session_dir)
            .with_context(|| tr_path("не удалось создать", "failed to create", &session_dir))?;

        let settings_path = data_dir.join("settings.json");
        let mut settings = load_settings(&settings_path);
        crate::i18n::set_language(settings.language);

        let saved_dir_usable = !settings.download_dir.trim().is_empty()
            && std::fs::create_dir_all(&settings.download_dir).is_ok();
        if !saved_dir_usable {
            let mut download_dir = default_download_dir(&data_dir);
            if std::fs::create_dir_all(&download_dir).is_err() {
                download_dir = data_dir.join("downloads");
                std::fs::create_dir_all(&download_dir).with_context(|| {
                    tr_path("не удалось создать", "failed to create", &download_dir)
                })?;
            }
            settings.download_dir = download_dir.to_string_lossy().into_owned();
        }

        save_settings(&settings_path, &settings)?;

        let categories_path = data_dir.join("categories.json");
        let categories = CategoryStore::load_or_create(categories_path)?;
        let http_path = data_dir.join("http-downloads.json");
        let http = HttpStore::load_or_create(http_path)?;
        let http_client = http_client().context(tr(
            "не удалось создать HTTP-клиент",
            "failed to create the HTTP client",
        ))?;

        let options = session_options(&data_dir)?;
        let session = Session::new_with_opts(PathBuf::from(&settings.download_dir), options)
            .await
            .context(tr(
                "не удалось запустить сессию librqbit",
                "failed to start the librqbit session",
            ))?;

        Ok(Self {
            session,
            settings: Arc::new(Mutex::new(settings)),
            settings_path,
            categories: Arc::new(Mutex::new(categories)),
            pending: Arc::new(Mutex::new(HashMap::new())),
            relocating: Arc::new(Mutex::new(HashSet::new())),
            http: Arc::new(Mutex::new(http)),
            http_client,
            closing: Arc::new(AtomicBool::new(false)),
            close_prompt_open: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn snapshot(&self) -> Snapshot {
        let download_dir = lock(&self.settings).download_dir.clone();
        let (categories, assignments) = {
            let store = lock(&self.categories);
            (store.views(), store.file.assignments.clone())
        };

        let mut torrents: Vec<TorrentView> = self.session.with_torrents(|iter| {
            iter.map(|(_, handle)| view_from_handle(handle, &assignments))
                .collect()
        });
        let mut seen: HashSet<String> = torrents.iter().map(|torrent| torrent.id.clone()).collect();

        {
            let pending = lock(&self.pending);
            for entry in pending.values() {
                if seen.insert(entry.id.clone()) {
                    torrents.push(view_from_pending(entry));
                }
            }
        }
        {
            let mut http = lock(&self.http);
            for view in http.views(&assignments) {
                if seen.insert(view.id.clone()) {
                    torrents.push(view);
                }
            }
        }

        torrents.sort_by(|left, right| {
            left.name
                .to_lowercase()
                .cmp(&right.name.to_lowercase())
                .then_with(|| left.id.cmp(&right.id))
        });

        let total_download_speed = torrents.iter().map(|torrent| torrent.download_speed).sum();
        let total_upload_speed = torrents.iter().map(|torrent| torrent.upload_speed).sum();

        Snapshot {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            download_dir,
            torrents,
            categories,
            total_download_speed,
            total_upload_speed,
        }
    }

    pub fn close_behavior(&self) -> CloseBehavior {
        lock(&self.settings).close_behavior
    }

    pub fn set_close_behavior(&self, behavior: CloseBehavior) -> anyhow::Result<()> {
        let mut settings = lock(&self.settings);
        settings.close_behavior = behavior;
        save_settings(&self.settings_path, &settings)
    }

    pub fn set_language(&self, language: Language) -> anyhow::Result<()> {
        let mut settings = lock(&self.settings);
        settings.language = language;
        crate::i18n::set_language(language);
        save_settings(&self.settings_path, &settings)
    }

    pub fn begin_close_prompt(&self) -> bool {
        !self.close_prompt_open.swap(true, Ordering::SeqCst)
    }

    pub fn clear_close_prompt(&self) {
        self.close_prompt_open.store(false, Ordering::SeqCst);
    }

    pub fn is_shutting_down(&self) -> bool {
        self.closing.load(Ordering::SeqCst)
    }

    /// Returns `true` only for the first shutdown request.
    ///
    /// Callers use this to start shutdown once and to ignore repeated close
    /// clicks while the session is still being stopped.
    pub fn begin_shutdown(&self) -> bool {
        !self.closing.swap(true, Ordering::SeqCst)
    }

    /// Persist the paused state of active torrents, then stop the session.
    pub async fn shutdown(&self) -> anyhow::Result<()> {
        let handles = self.session.with_torrents(|iter| {
            iter.filter(|(_, handle)| !handle.is_paused())
                .map(|(_, handle)| handle.clone())
                .collect::<Vec<_>>()
        });

        let mut first_error: Option<anyhow::Error> = None;
        for handle in handles {
            if let Err(error) = self.session.pause(&handle).await
                && first_error.is_none()
            {
                first_error = Some(error);
            }
        }

        let external_ids: Vec<String> = {
            let http = lock(&self.http);
            http.tasks
                .values()
                .filter(|task| task.state == HttpTaskState::Downloading)
                .map(|task| task.id.clone())
                .collect()
        };
        for id in external_ids {
            if let Err(error) = self.pause_external(&id).await
                && first_error.is_none()
            {
                first_error = Some(error.context(tr(
                    "не удалось поставить внешнюю загрузку на паузу",
                    "failed to pause an external download",
                )));
            }
        }

        self.session.stop().await;

        if let Some(error) = first_error {
            return Err(error.context(tr(
                "не удалось сохранить паузу для части загрузок",
                "failed to save the paused state for some downloads",
            )));
        }
        Ok(())
    }

    pub async fn add_torrent_file(
        &self,
        path: &str,
        output_folder: Option<&str>,
    ) -> anyhow::Result<()> {
        let bytes = std::fs::read(path)
            .with_context(|| format!("{} {path}", tr("не удалось прочитать", "failed to read")))?;
        let parsed = librqbit::torrent_from_bytes(&bytes).context(tr(
            "не удалось разобрать .torrent",
            "failed to parse .torrent",
        ))?;
        if self
            .session
            .get(TorrentIdOrHash::Hash(parsed.info_hash))
            .is_some()
        {
            bail!(
                "{}",
                tr(
                    "Этот торрент уже добавлен в список.",
                    "This torrent is already in the list."
                )
            );
        }

        let fallback_name = Path::new(path)
            .file_stem()
            .and_then(|name| name.to_str())
            .filter(|name| !name.trim().is_empty())
            .unwrap_or("torrent")
            .to_owned();
        let name = parsed
            .info
            .data
            .name
            .as_ref()
            .map(|name| String::from_utf8_lossy(name.as_ref()).into_owned())
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(fallback_name);
        let custom_folder = prepare_custom_download_folder(output_folder)?;
        let auto_folder = custom_folder.is_none();
        let output_folder = match custom_folder {
            Some(folder) => folder,
            None => create_download_folder(Path::new(&self.download_dir()), &name)?,
        };

        let options = AddTorrentOptions {
            overwrite: true,
            output_folder: Some(output_folder.to_string_lossy().into_owned()),
            ..Default::default()
        };

        let response = match self
            .session
            .add_torrent(AddTorrent::from_bytes(bytes), Some(options))
            .await
        {
            Ok(response) => response,
            Err(error) => {
                if auto_folder {
                    let _ = std::fs::remove_dir(&output_folder);
                }
                return Err(error)
                    .context(tr("не удалось добавить торрент", "failed to add torrent"));
            }
        };

        match response {
            AddTorrentResponse::Added(_, _) => Ok(()),
            AddTorrentResponse::AlreadyManaged(_, _) => {
                if auto_folder {
                    let _ = std::fs::remove_dir(&output_folder);
                }
                bail!(
                    "{}",
                    tr(
                        "Этот торрент уже добавлен в список.",
                        "This torrent is already in the list."
                    )
                )
            }
            AddTorrentResponse::ListOnly(_) => {
                if auto_folder {
                    let _ = std::fs::remove_dir(&output_folder);
                }
                bail!(
                    "{}",
                    tr(
                        "Движок не смог добавить торрент.",
                        "The engine could not add the torrent."
                    )
                )
            }
        }
    }

    pub async fn create_torrent_from_path(
        &self,
        source: &str,
        output: &str,
        tracker_entries: Vec<String>,
    ) -> anyhow::Result<CreatedTorrent> {
        let source_path = PathBuf::from(source.trim());
        if source.trim().is_empty() || !source_path.exists() {
            bail!(
                "{}",
                tr(
                    "Источник для раздачи не найден.",
                    "The source for sharing was not found."
                )
            );
        }

        if source_path.is_dir() && !directory_contains_files(&source_path)? {
            bail!(
                "{}",
                tr(
                    "В выбранной папке нет файлов для раздачи.",
                    "The selected folder has no files to share."
                )
            );
        }

        let output_path = ensure_torrent_extension(PathBuf::from(output.trim()));
        if output.trim().is_empty() {
            bail!(
                "{}",
                tr(
                    "Не указан путь для сохранения .torrent.",
                    "No path specified for saving the .torrent file."
                )
            );
        }

        if output_path.exists() {
            let source_canonical = std::fs::canonicalize(&source_path).context(tr(
                "не удалось определить путь источника",
                "failed to resolve the source path",
            ))?;
            let output_canonical = std::fs::canonicalize(&output_path).context(tr(
                "не удалось определить путь .torrent",
                "failed to resolve the .torrent path",
            ))?;
            if source_canonical == output_canonical
                || (source_path.is_dir() && output_canonical.starts_with(&source_canonical))
            {
                bail!(
                    "{}",
                    tr(
                        "Нельзя перезаписать файл внутри источника раздачи.",
                        "Cannot overwrite a file inside the sharing source."
                    )
                );
            }
        }

        let trackers = normalize_trackers(tracker_entries)?;
        let options = CreateTorrentOptions {
            trackers,
            ..Default::default()
        };
        let torrent = librqbit::create_torrent(&source_path, options, &BlockingSpawner::new(1))
            .await
            .context(tr("не удалось создать торрент", "failed to create torrent"))?;
        let torrent_bytes = torrent.as_bytes().context(tr(
            "не удалось сериализовать .torrent",
            "failed to serialize .torrent",
        ))?;

        if let Some(parent) = output_path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).with_context(|| {
                tr_path(
                    "не удалось создать папку",
                    "failed to create folder",
                    parent,
                )
            })?;
        }
        std::fs::write(&output_path, torrent_bytes.as_ref())
            .with_context(|| tr_path("не удалось сохранить", "failed to save", &output_path))?;

        let add_options = AddTorrentOptions {
            overwrite: true,
            paused: false,
            output_folder: Some(torrent.output_folder.to_string_lossy().into_owned()),
            ..Default::default()
        };
        let response = self
            .session
            .add_torrent(
                AddTorrent::from_bytes(torrent_bytes.clone()),
                Some(add_options),
            )
            .await
            .context(tr(
                "торрент создан и сохранён, но не удалось добавить его в раздачу",
                "torrent was created and saved, but could not be added to sharing",
            ))?;
        match response {
            AddTorrentResponse::Added(_, _) => {}
            AddTorrentResponse::AlreadyManaged(_, handle) => {
                if handle.is_paused() {
                    self.session.unpause(&handle).await.context(tr(
                        "торрент уже был в списке, но не удалось возобновить раздачу",
                        "the torrent was already in the list, but could not be resumed",
                    ))?;
                }
            }
            AddTorrentResponse::ListOnly(_) => {
                bail!(
                    "{}",
                    tr(
                        "Движок не смог добавить созданный торрент в раздачу.",
                        "The engine could not add the created torrent to sharing."
                    )
                );
            }
        }

        let name = torrent
            .meta
            .info
            .data
            .name
            .as_ref()
            .map(|name| String::from_utf8_lossy(name.as_ref()).into_owned())
            .or_else(|| {
                source_path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| "torrent".to_owned());

        Ok(CreatedTorrent {
            name,
            info_hash: torrent.info_hash().as_string(),
            magnet: torrent.as_magnet().to_string(),
            torrent_path: output_path.to_string_lossy().into_owned(),
            source_path: source_path.to_string_lossy().into_owned(),
        })
    }

    pub fn add_magnet(&self, uri: &str, output_folder: Option<&str>) -> anyhow::Result<()> {
        let uri = uri.trim();
        if !uri.starts_with("magnet:") {
            bail!(
                "{}",
                tr(
                    "Вставьте magnet-ссылку, начинающуюся с magnet:?",
                    "Paste a magnet link starting with magnet:?"
                )
            );
        }

        let magnet =
            Magnet::parse(uri).context(tr("некорректная magnet-ссылка", "invalid magnet link"))?;
        let info_hash = magnet.as_id20().context(tr(
            "magnet-ссылка без BitTorrent v1 info-hash пока не поддерживается",
            "A magnet link without a BitTorrent v1 info-hash is not supported yet",
        ))?;
        let id = info_hash.as_string();

        if self.session.get(TorrentIdOrHash::Hash(info_hash)).is_some() {
            bail!(
                "{}",
                tr(
                    "Этот торрент уже добавлен в список.",
                    "This torrent is already in the list."
                )
            );
        }

        {
            let pending = lock(&self.pending);
            if let Some(existing) = pending.get(&id) {
                if existing.error.is_some() {
                    bail!(
                        "{}",
                        tr(
                            "Этот magnet уже добавить не удалось. Удалите его из списка и попробуйте снова.",
                            "This magnet could not be added. Remove it from the list and try again."
                        )
                    );
                }
                bail!(
                    "{}",
                    tr(
                        "Этот торрент уже добавляется.",
                        "This torrent is already being added."
                    )
                );
            }
        }

        let name = magnet
            .name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| id.clone());
        let cancel = Arc::new(AtomicBool::new(false));
        let download_dir = self.download_dir();
        let custom_folder = prepare_custom_download_folder(output_folder)?;
        let pending_output_folder = custom_folder
            .as_ref()
            .map(|folder| folder.to_string_lossy().into_owned());

        lock(&self.pending).insert(
            id.clone(),
            PendingMagnet {
                id: id.clone(),
                name,
                output_folder: pending_output_folder,
                error: None,
                cancel: cancel.clone(),
            },
        );

        let session = self.session.clone();
        let pending = self.pending.clone();
        let magnet_uri = uri.to_owned();

        spawn(async move {
            let list_options = AddTorrentOptions {
                list_only: true,
                ..Default::default()
            };

            let listed = session
                .add_torrent(AddTorrent::from_url(magnet_uri), Some(list_options))
                .await;

            if cancel.load(Ordering::SeqCst) {
                return;
            }

            let list_only = match listed {
                Ok(AddTorrentResponse::ListOnly(response)) => response,
                Ok(_) => {
                    let mut pending = lock(&pending);
                    if let Some(entry) = pending.get_mut(&id)
                        && !entry.cancel.load(Ordering::SeqCst)
                    {
                        entry.error = Some(tr(
                            "Не удалось получить метаданные торрента.",
                            "Failed to fetch the torrent metadata.",
                        ));
                    }
                    return;
                }
                Err(error) => {
                    let mut pending = lock(&pending);
                    if let Some(entry) = pending.get_mut(&id)
                        && !entry.cancel.load(Ordering::SeqCst)
                    {
                        entry.error = Some(format!(
                            "{}{error:#}",
                            tr(
                                "Не удалось получить метаданные: ",
                                "Failed to fetch metadata: "
                            )
                        ));
                    }
                    return;
                }
            };

            let name = list_only
                .info
                .name()
                .map(|name| name.into_owned())
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| id.clone());
            {
                let mut pending = lock(&pending);
                if let Some(entry) = pending.get_mut(&id) {
                    entry.name = name.clone();
                }
            }

            let (output_folder, auto_folder) = match custom_folder {
                Some(folder) => (folder, false),
                None => match create_download_folder(Path::new(&download_dir), &name) {
                    Ok(folder) => (folder, true),
                    Err(error) => {
                        let mut pending = lock(&pending);
                        if let Some(entry) = pending.get_mut(&id)
                            && !entry.cancel.load(Ordering::SeqCst)
                        {
                            entry.error = Some(format!(
                                "{}{error:#}",
                                tr(
                                    "Не удалось создать папку загрузки: ",
                                    "Failed to create the download folder: "
                                )
                            ));
                        }
                        return;
                    }
                },
            };
            {
                let mut pending = lock(&pending);
                if let Some(entry) = pending.get_mut(&id) {
                    entry.output_folder = Some(output_folder.to_string_lossy().into_owned());
                }
            }

            let options = AddTorrentOptions {
                overwrite: true,
                output_folder: Some(output_folder.to_string_lossy().into_owned()),
                ..Default::default()
            };

            let result = session
                .add_torrent(
                    AddTorrent::from_bytes(list_only.torrent_bytes),
                    Some(options),
                )
                .await;

            if cancel.load(Ordering::SeqCst) {
                if let Ok(response) = result
                    && let Some(handle) = response.into_handle()
                {
                    let _ = session
                        .delete(TorrentIdOrHash::from(handle.info_hash()), false)
                        .await;
                }
                if auto_folder {
                    let _ = std::fs::remove_dir(&output_folder);
                }
                return;
            }

            match result {
                Ok(_) => {
                    lock(&pending).remove(&id);
                }
                Err(error) => {
                    if auto_folder {
                        let _ = std::fs::remove_dir(&output_folder);
                    }
                    let mut pending = lock(&pending);
                    if let Some(entry) = pending.get_mut(&id)
                        && !entry.cancel.load(Ordering::SeqCst)
                    {
                        entry.error = Some(format!(
                            "{}{error:#}",
                            tr(
                                "Не удалось добавить торрент: ",
                                "Failed to add the torrent: "
                            )
                        ));
                    }
                }
            }
        });

        Ok(())
    }

    pub fn add_external_download(
        &self,
        raw_url: &str,
        output_folder: Option<&str>,
    ) -> anyhow::Result<()> {
        let url = raw_url.trim();
        if url.is_empty() {
            bail!(
                "{}",
                tr(
                    "Вставьте ссылку http(s):// на файл.",
                    "Paste a http(s):// file URL."
                )
            );
        }

        let parsed =
            reqwest::Url::parse(url).context(tr("Некорректная ссылка.", "Invalid URL."))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            bail!(
                "{}",
                tr(
                    "Поддерживаются только прямые ссылки http:// и https://.",
                    "Only direct http:// and https:// links are supported."
                )
            );
        }
        if parsed.host_str().is_none() {
            bail!(
                "{}",
                tr(
                    "В ссылке не указан сервер.",
                    "The URL does not specify a server."
                )
            );
        }

        let raw_name = raw_file_name_from_url(&parsed);
        let base_name = sanitize_file_name(&raw_name);
        let download_dir = self.download_dir();
        if lock(&self.http).tasks.values().any(|task| task.url == url) {
            bail!(
                "{}",
                tr(
                    "Эта ссылка уже добавлена в список.",
                    "This URL is already in the list."
                )
            );
        }

        let custom_folder = prepare_custom_download_folder(output_folder)?;
        let auto_folder = custom_folder.is_none();
        let output_folder = match custom_folder {
            Some(folder) => folder,
            None => create_download_folder(Path::new(&download_dir), &raw_name)?,
        };
        let (final_path, temp_path) = match unique_download_paths(&output_folder, &base_name) {
            Ok(paths) => paths,
            Err(error) => {
                if auto_folder {
                    let _ = std::fs::remove_dir(&output_folder);
                }
                return Err(error);
            }
        };
        let display_name = final_path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or(base_name);

        let id = {
            let mut http = lock(&self.http);
            if http.tasks.values().any(|task| task.url == url) {
                if auto_folder {
                    let _ = std::fs::remove_dir(&output_folder);
                }
                bail!(
                    "{}",
                    tr(
                        "Эта ссылка уже добавлена в список.",
                        "This URL is already in the list."
                    )
                );
            }

            let id = new_external_id(&http.tasks);
            http.tasks.insert(
                id.clone(),
                HttpDownloadRecord {
                    id: id.clone(),
                    url: url.to_owned(),
                    name: display_name,
                    temp_path: temp_path.to_string_lossy().into_owned(),
                    final_path: final_path.to_string_lossy().into_owned(),
                    downloaded: 0,
                    total: 0,
                    state: HttpTaskState::Downloading,
                    error: None,
                    etag: None,
                    last_modified: None,
                },
            );
            if let Err(error) = http.save() {
                http.tasks.remove(&id);
                if auto_folder {
                    let _ = std::fs::remove_dir(&output_folder);
                }
                return Err(error);
            }
            id
        };

        self.start_external_run(&id)
    }

    async fn pause_external(&self, id: &str) -> anyhow::Result<()> {
        let handle = {
            let mut http = lock(&self.http);
            let record = http
                .tasks
                .get(id)
                .context(tr("Загрузка не найдена.", "Download not found."))?;
            if record.state != HttpTaskState::Downloading {
                return Ok(());
            }
            if let Some(run) = http.runs.remove(id) {
                let _ = run.cancel.send(true);
                Some(run.handle)
            } else {
                None
            }
        };

        if let Some(handle) = handle {
            let _ = handle.await;
        }

        let mut http = lock(&self.http);
        if let Some(record) = http.tasks.get_mut(id)
            && record.state != HttpTaskState::Completed
        {
            record.state = HttpTaskState::Paused;
            record.error = None;
            record.downloaded = file_len(&record.temp_path);
        }
        http.speed_samples.remove(id);
        http.save()?;
        Ok(())
    }

    async fn resume_external(&self, id: &str) -> anyhow::Result<()> {
        let old_handle = {
            let mut http = lock(&self.http);
            let record = http
                .tasks
                .get(id)
                .context(tr("Загрузка не найдена.", "Download not found."))?;
            if record.state == HttpTaskState::Downloading
                || record.state == HttpTaskState::Completed
            {
                return Ok(());
            }
            if let Some(run) = http.runs.remove(id) {
                let _ = run.cancel.send(true);
                Some(run.handle)
            } else {
                None
            }
        };

        if let Some(handle) = old_handle {
            let _ = handle.await;
        }

        {
            let mut http = lock(&self.http);
            let record = http
                .tasks
                .get_mut(id)
                .context(tr("Загрузка не найдена.", "Download not found."))?;
            if record.state == HttpTaskState::Completed
                || record.state == HttpTaskState::Downloading
            {
                return Ok(());
            }
            record.state = HttpTaskState::Downloading;
            record.error = None;
            record.downloaded = file_len(&record.temp_path);
            http.save()?;
        }

        self.start_external_run(id)
    }

    async fn remove_external(&self, id: &str, delete_files: bool) -> anyhow::Result<()> {
        let (run, temp_path, final_path) = {
            let mut http = lock(&self.http);
            let record = http
                .tasks
                .remove(id)
                .context(tr("Загрузка не найдена.", "Download not found."))?;
            let run = http.runs.remove(id);
            if let Some(run) = &run {
                let _ = run.cancel.send(true);
            }
            http.save()?;
            (run, record.temp_path, record.final_path)
        };

        if let Some(run) = run {
            let _ = run.handle.await;
        }

        if delete_files {
            for path in [&temp_path, &final_path] {
                match std::fs::remove_file(path) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => {
                        return Err(error).with_context(|| {
                            tr_path("не удалось удалить", "failed to delete", Path::new(path))
                        });
                    }
                }
            }
        }

        if let Err(error) = lock(&self.categories).clear_assignment(id) {
            eprintln!("rusttorrentclient: не удалось удалить назначение категории: {error:#}");
        }
        Ok(())
    }

    fn start_external_run(&self, id: &str) -> anyhow::Result<()> {
        let (cancel, cancel_rx) = watch::channel(false);
        let store = self.http.clone();
        let client = self.http_client.clone();
        let task_id = id.to_owned();
        let handle = spawn(async move {
            run_http_download(client, store, task_id, cancel_rx).await;
        });
        let mut http = lock(&self.http);
        http.runs.insert(id.to_owned(), HttpRun { cancel, handle });
        Ok(())
    }

    fn http_contains(&self, id: &str) -> bool {
        lock(&self.http).tasks.contains_key(id)
    }

    pub async fn change_torrent_path(
        &self,
        id: &str,
        new_output_folder: &str,
    ) -> anyhow::Result<()> {
        let id = id.trim();
        if self.http_contains(id) {
            bail!(
                "{}",
                tr(
                    "Изменение пути поддерживается только для торрентов.",
                    "Changing the path is supported only for torrents."
                )
            );
        }
        if !lock(&self.relocating).insert(id.to_owned()) {
            bail!(
                "{}",
                tr(
                    "Перемещение этого торрента уже выполняется.",
                    "This torrent is already being moved."
                )
            );
        }
        let result = self.change_torrent_path_inner(id, new_output_folder).await;
        lock(&self.relocating).remove(id);
        result
    }

    async fn change_torrent_path_inner(
        &self,
        id: &str,
        new_output_folder: &str,
    ) -> anyhow::Result<()> {
        let handle = self.find_handle(id)?;
        handle.with_metadata(|_| ()).context(tr(
            "Дождитесь получения метаданных торрента.",
            "Wait until the torrent metadata is received.",
        ))?;

        let target_text = new_output_folder.trim();
        if target_text.is_empty() {
            bail!(
                "{}",
                tr(
                    "Выберите новую папку для загрузки.",
                    "Choose a new folder for the download."
                )
            );
        }
        let target = PathBuf::from(target_text);
        if !target.is_absolute() {
            bail!(
                "{}",
                tr(
                    "Выберите папку по абсолютному пути.",
                    "Choose a folder using an absolute path."
                )
            );
        }

        let source = handle.output_folder().to_path_buf();
        if source.parent().is_none() {
            bail!(
                "{}",
                tr(
                    "Нельзя переместить корневую папку диска.",
                    "Cannot move a drive root folder."
                )
            );
        }

        let source_key = comparable_path(&source);
        let source_prefix = format!("{source_key}\\");
        let target_key = comparable_path(&target);
        if source_key == target_key {
            return Ok(());
        }
        if target_key.starts_with(&source_prefix) {
            bail!(
                "{}",
                tr(
                    "Нельзя переместить загрузку внутрь её текущей папки.",
                    "Cannot move the download inside its current folder."
                )
            );
        }

        if source.exists() {
            let shared_message = tr(
                "Нельзя переместить общую директорию или папку, используемую другими загрузками.",
                "Cannot move the general directory or a folder used by other downloads.",
            );
            let general_key = comparable_path(Path::new(&self.download_dir()));
            if source_key == general_key || general_key.starts_with(&source_prefix) {
                bail!("{shared_message}");
            }

            let other_torrent_uses = std::cell::Cell::new(false);
            self.session.with_torrents(|iter| {
                for (_, other) in iter {
                    if other.info_hash().as_string() == id {
                        continue;
                    }
                    let key = comparable_path(other.output_folder());
                    if key == source_key
                        || key.starts_with(&source_prefix)
                        || source_key.starts_with(&format!("{key}\\"))
                    {
                        other_torrent_uses.set(true);
                        break;
                    }
                }
            });
            if other_torrent_uses.get() {
                bail!("{shared_message}");
            }

            let other_http_uses = {
                let http = lock(&self.http);
                http.tasks.values().any(|task| {
                    [&task.final_path, &task.temp_path].into_iter().any(|path| {
                        let key = comparable_path(Path::new(path));
                        key == source_key || key.starts_with(&source_prefix)
                    })
                })
            };
            if other_http_uses {
                bail!("{shared_message}");
            }
        }

        let target_existed = target.exists();
        if target_existed {
            if !target.is_dir() {
                bail!(
                    "{}",
                    tr(
                        "Новый путь не является папкой.",
                        "The new path is not a folder."
                    )
                );
            }
            if std::fs::read_dir(&target)
                .with_context(|| {
                    tr_path(
                        "не удалось прочитать папку",
                        "failed to read folder",
                        &target,
                    )
                })?
                .next()
                .is_some()
            {
                bail!(
                    "{}",
                    tr(
                        "Новая папка должна быть пустой.",
                        "The new folder must be empty."
                    )
                );
            }
        } else {
            std::fs::create_dir_all(&target)
                .with_context(|| tr_path("не удалось создать", "failed to create", &target))?;
        }

        let target_key = comparable_path(&target);
        if target_key == source_key {
            return Ok(());
        }
        if target_key.starts_with(&source_prefix) {
            bail!(
                "{}",
                tr(
                    "Нельзя переместить загрузку внутрь её текущей папки.",
                    "Cannot move the download inside its current folder."
                )
            );
        }

        let was_paused = handle.is_paused();
        let torrent_bytes = handle.with_metadata(|meta| meta.torrent_bytes.clone())?;
        let bitv_path = portable_data_dir()
            .join("session")
            .join(format!("{}.bitv", handle.info_hash().as_string()));
        if !was_paused {
            self.session.pause(&handle).await.context(tr(
                "не удалось поставить торрент на паузу",
                "failed to pause the torrent",
            ))?;
        }
        let fastresume = std::fs::read(&bitv_path).ok();

        let clone_source = source.clone();
        let clone_target = target.clone();
        let clone_result = tauri::async_runtime::spawn_blocking(move || {
            clone_directory_contents(&clone_source, &clone_target)
        })
        .await;
        if clone_result.is_err() || clone_result.as_ref().is_ok_and(Result::is_err) {
            let cleanup_source = source.clone();
            let cleanup_target = target.clone();
            let _ = tauri::async_runtime::spawn_blocking(move || {
                cleanup_cloned_directory(&cleanup_source, &cleanup_target, target_existed)
            })
            .await;
            if !was_paused {
                let _ = self.session.unpause(&handle).await;
            }
            match clone_result {
                Ok(Err(error)) => {
                    return Err(error).context(tr(
                        "не удалось переместить файлы загрузки",
                        "failed to move the download files",
                    ));
                }
                Err(error) => {
                    return Err(anyhow::anyhow!(error)).context(tr(
                        "не удалось переместить файлы загрузки",
                        "failed to move the download files",
                    ));
                }
                Ok(Ok(())) => unreachable!(),
            }
        }

        if let Err(error) = self
            .session
            .delete(TorrentIdOrHash::Hash(handle.info_hash()), false)
            .await
        {
            let cleanup_source = source.clone();
            let cleanup_target = target.clone();
            let _ = tauri::async_runtime::spawn_blocking(move || {
                cleanup_cloned_directory(&cleanup_source, &cleanup_target, target_existed)
            })
            .await;
            if !was_paused {
                let _ = self.session.unpause(&handle).await;
            }
            return Err(error).context(tr(
                "не удалось перечитать торрент после смены пути",
                "failed to re-add the torrent after changing its path",
            ));
        }

        if let Some(bytes) = &fastresume {
            let _ = std::fs::write(&bitv_path, bytes);
        }

        match self
            .add_torrent_at_path(torrent_bytes.clone(), &target, true)
            .await
        {
            Ok(new_handle) => {
                if source.exists() {
                    let remove_source = source.clone();
                    if let Ok(Err(error)) = tauri::async_runtime::spawn_blocking(move || {
                        std::fs::remove_dir_all(&remove_source)
                    })
                    .await
                    {
                        eprintln!(
                            "rusttorrentclient: {}: {error}",
                            tr(
                                "не удалось удалить старую папку загрузки",
                                "failed to remove the old download folder"
                            )
                        );
                    }
                }
                if !was_paused {
                    self.session.unpause(&new_handle).await.context(tr(
                        "не удалось продолжить торрент после смены пути",
                        "failed to resume the torrent after changing its path",
                    ))?;
                }
                Ok(())
            }
            Err(error) => {
                let cleanup_source = source.clone();
                let cleanup_target = target.clone();
                let _ = tauri::async_runtime::spawn_blocking(move || {
                    cleanup_cloned_directory(&cleanup_source, &cleanup_target, target_existed)
                })
                .await;
                if let Some(bytes) = &fastresume {
                    let _ = std::fs::write(&bitv_path, bytes);
                }
                match self.add_torrent_at_path(torrent_bytes, &source, true).await {
                    Ok(old_handle) => {
                        if !was_paused {
                            let _ = self.session.unpause(&old_handle).await;
                        }
                        Err(error).context(tr(
                            "не удалось изменить путь загрузки",
                            "failed to change the download path",
                        ))
                    }
                    Err(rollback_error) => Err(error).context(format!(
                        "{}: {rollback_error:#}",
                        tr(
                            "не удалось изменить путь загрузки и вернуть старый",
                            "failed to change the download path and restore the old one"
                        )
                    )),
                }
            }
        }
    }

    async fn add_torrent_at_path(
        &self,
        torrent_bytes: Bytes,
        output_folder: &Path,
        paused: bool,
    ) -> anyhow::Result<Arc<ManagedTorrent>> {
        let options = AddTorrentOptions {
            overwrite: true,
            paused,
            output_folder: Some(output_folder.to_string_lossy().into_owned()),
            ..Default::default()
        };
        let response = self
            .session
            .add_torrent(AddTorrent::from_bytes(torrent_bytes), Some(options))
            .await
            .context(tr(
                "не удалось добавить торрент по новому пути",
                "failed to add the torrent at the new path",
            ))?;
        match response {
            AddTorrentResponse::Added(_, handle)
            | AddTorrentResponse::AlreadyManaged(_, handle) => Ok(handle),
            AddTorrentResponse::ListOnly(_) => bail!(
                "{}",
                tr(
                    "Движок не смог добавить торрент по новому пути.",
                    "The engine could not add the torrent at the new path."
                )
            ),
        }
    }

    pub async fn pause_torrent(&self, id: &str) -> anyhow::Result<()> {
        if self.http_contains(id) {
            return self.pause_external(id).await;
        }
        self.ensure_not_pending(id)?;
        let handle = self.find_handle(id)?;

        if handle.is_paused() {
            return Ok(());
        }

        self.session.pause(&handle).await.context(tr(
            "не удалось поставить торрент на паузу",
            "failed to pause the torrent",
        ))
    }

    pub async fn resume_torrent(&self, id: &str) -> anyhow::Result<()> {
        if self.http_contains(id) {
            return self.resume_external(id).await;
        }
        self.ensure_not_pending(id)?;
        let handle = self.find_handle(id)?;

        if !handle.is_paused() {
            return Ok(());
        }

        self.session.unpause(&handle).await.context(tr(
            "не удалось продолжить торрент",
            "failed to resume the torrent",
        ))
    }

    pub async fn remove_torrent(&self, id: &str, delete_files: bool) -> anyhow::Result<()> {
        let pending_entry = lock(&self.pending).remove(id);
        if let Some(entry) = pending_entry {
            entry.cancel.store(true, Ordering::SeqCst);
            return Ok(());
        }

        if self.http_contains(id) {
            return self.remove_external(id, delete_files).await;
        }

        let key = TorrentIdOrHash::parse(id).context(tr(
            "некорректный идентификатор торрента",
            "invalid torrent identifier",
        ))?;
        self.find_handle(id)?;

        self.session.delete(key, delete_files).await.context(tr(
            "не удалось удалить торрент",
            "failed to delete the torrent",
        ))?;

        if let Err(error) = lock(&self.categories).clear_assignment(id) {
            eprintln!("rusttorrentclient: не удалось удалить назначение категории: {error:#}");
        }
        Ok(())
    }

    pub fn set_torrent_category(&self, id: &str, category_id: &str) -> anyhow::Result<()> {
        if self.http_contains(id) {
            return lock(&self.categories).set_assignment(id, category_id);
        }

        let key = TorrentIdOrHash::parse(id).context(tr(
            "некорректный идентификатор торрента",
            "invalid torrent identifier",
        ))?;
        if self.session.get(key).is_none() {
            bail!("{}", tr("Торрент не найден.", "Torrent not found."));
        }

        lock(&self.categories).set_assignment(id, category_id)
    }

    pub fn set_download_dir(&self, path: &str) -> anyhow::Result<()> {
        let path = path.trim();
        if path.is_empty() {
            bail!(
                "{}",
                tr(
                    "Путь к папке не может быть пустым.",
                    "The folder path cannot be empty."
                )
            );
        }

        let directory = PathBuf::from(path);
        if !directory.is_absolute() {
            bail!(
                "{}",
                tr(
                    "Выберите папку по абсолютному пути.",
                    "Choose a folder using an absolute path."
                )
            );
        }

        std::fs::create_dir_all(&directory)
            .with_context(|| tr_path("не удалось создать", "failed to create", &directory))?;

        let mut settings = lock(&self.settings);
        settings.download_dir = directory.to_string_lossy().into_owned();
        save_settings(&self.settings_path, &settings)
    }

    fn download_dir(&self) -> String {
        lock(&self.settings).download_dir.clone()
    }

    fn ensure_not_pending(&self, id: &str) -> anyhow::Result<()> {
        if lock(&self.pending).contains_key(id) {
            bail!(
                "{}",
                tr(
                    "Метаданные этого торрента ещё не получены.",
                    "This torrent's metadata has not been received yet."
                )
            );
        }
        Ok(())
    }

    fn find_handle(&self, id: &str) -> anyhow::Result<Arc<ManagedTorrent>> {
        let key = TorrentIdOrHash::parse(id).context(tr(
            "некорректный идентификатор торрента",
            "invalid torrent identifier",
        ))?;
        self.session
            .get(key)
            .context(tr("Торрент не найден.", "Torrent not found."))
    }
}

fn view_from_handle(
    handle: &Arc<ManagedTorrent>,
    assignments: &HashMap<String, String>,
) -> TorrentView {
    let stats = handle.stats();
    let id = handle.info_hash().as_string();
    let name = handle
        .name()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| id.clone());

    let (state, error) = match &stats.state {
        TorrentStatsState::Error => (TorrentState::Error, stats.error.clone()),
        TorrentStatsState::Paused => (TorrentState::Paused, None),
        TorrentStatsState::Initializing { paused } => {
            if *paused {
                (TorrentState::Paused, None)
            } else {
                (TorrentState::Checking, None)
            }
        }
        TorrentStatsState::Live => {
            if stats.finished {
                (TorrentState::Seeding, None)
            } else {
                (TorrentState::Downloading, None)
            }
        }
    };

    let progress = if stats.total_bytes == 0 {
        0.0
    } else {
        (stats.progress_bytes as f64 / stats.total_bytes as f64).clamp(0.0, 1.0)
    };

    let (download_speed, upload_speed, peers, seeds) = stats
        .live
        .as_ref()
        .map(|live| {
            (
                live.download_speed.as_bytes(),
                live.upload_speed.as_bytes(),
                live.snapshot.peer_stats.live,
                live.snapshot.peer_stats.live_seeders,
            )
        })
        .unwrap_or((0, 0, 0, 0));
    let category_id = assignments
        .get(&id)
        .cloned()
        .unwrap_or_else(|| "other".to_owned());

    TorrentView {
        info_hash: id.clone(),
        id,
        name,
        path: handle.output_folder().to_string_lossy().into_owned(),
        category_id,
        state,
        progress,
        downloaded: stats.progress_bytes,
        uploaded: stats.uploaded_bytes,
        total: stats.total_bytes,
        download_speed,
        upload_speed,
        peers,
        seeds,
        error,
        source: DownloadSource::Torrent,
    }
}

fn view_from_pending(entry: &PendingMagnet) -> TorrentView {
    TorrentView {
        id: entry.id.clone(),
        name: entry.name.clone(),
        path: entry.output_folder.clone().unwrap_or_default(),
        info_hash: entry.id.clone(),
        category_id: "other".to_owned(),
        state: if entry.error.is_some() {
            TorrentState::Error
        } else {
            TorrentState::Metadata
        },
        progress: 0.0,
        downloaded: 0,
        uploaded: 0,
        total: 0,
        download_speed: 0,
        upload_speed: 0,
        peers: 0,
        seeds: 0,
        error: entry.error.clone(),
        source: DownloadSource::Torrent,
    }
}

fn http_client() -> anyhow::Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(format!("rusttorrentclient/{}", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(30))
        .build()
        .context(tr(
            "не удалось создать HTTP-клиент",
            "failed to create the HTTP client",
        ))
}

fn file_len(path: impl AsRef<Path>) -> u64 {
    path.as_ref()
        .metadata()
        .map(|metadata| metadata.len())
        .unwrap_or(0)
}

fn new_external_id(tasks: &HashMap<String, HttpDownloadRecord>) -> String {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    loop {
        let sequence = NEXT_HTTP_ID.fetch_add(1, Ordering::Relaxed);
        let id = format!("external-{timestamp:x}-{sequence:x}");
        if !tasks.contains_key(&id) {
            return id;
        }
    }
}

fn raw_file_name_from_url(url: &reqwest::Url) -> String {
    let raw = url
        .path_segments()
        .and_then(|mut segments| segments.next_back())
        .unwrap_or("");
    percent_decode(raw)
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
        {
            decoded.push(high * 16 + low);
            index += 3;
            continue;
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn sanitize_file_name(value: &str) -> String {
    let mut sanitized = String::with_capacity(value.len());
    for character in value.chars() {
        if character.is_control()
            || matches!(
                character,
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
            )
        {
            sanitized.push('_');
        } else {
            sanitized.push(character);
        }
    }
    let trimmed = sanitized.trim().trim_end_matches(['.', ' ']);
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        "download".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn sanitize_folder_name(value: &str) -> String {
    let mut sanitized = String::with_capacity(value.len());
    for character in value.chars() {
        if character.is_control()
            || matches!(
                character,
                '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
            )
        {
            continue;
        }
        sanitized.push(character);
    }

    let trimmed = sanitized.trim().trim_end_matches(['.', ' ']);
    let mut name = if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        "download".to_owned()
    } else {
        trimmed.to_owned()
    };
    if is_reserved_windows_name(&name) {
        name.insert(0, '_');
    }
    name
}

fn is_reserved_windows_name(value: &str) -> bool {
    let stem = value
        .split('.')
        .next()
        .unwrap_or(value)
        .trim_end_matches([' ', '.'])
        .to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn create_download_folder(download_dir: &Path, name: &str) -> anyhow::Result<PathBuf> {
    std::fs::create_dir_all(download_dir)
        .with_context(|| tr_path("не удалось создать", "failed to create", download_dir))?;
    let base_name = sanitize_folder_name(name);
    for index in 0..10_000 {
        let candidate = if index == 0 {
            base_name.clone()
        } else {
            format!("{base_name} ({index})")
        };
        let path = download_dir.join(candidate);
        match std::fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(error).with_context(|| {
                    tr_path("не удалось создать папку", "failed to create folder", &path)
                });
            }
        }
    }
    bail!(
        "{}",
        tr(
            "не удалось подобрать свободное имя папки загрузки",
            "could not find an available download folder name"
        )
    );
}

fn tr_path(ru: &str, en: &str, path: &Path) -> String {
    format!("{} {}", tr(ru, en), path.display())
}

fn prepare_custom_download_folder(value: Option<&str>) -> anyhow::Result<Option<PathBuf>> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        bail!(
            "{}",
            tr(
                "Выберите папку по абсолютному пути.",
                "Choose a folder using an absolute path."
            )
        );
    }
    std::fs::create_dir_all(&path)
        .with_context(|| tr_path("не удалось создать", "failed to create", &path))?;
    Ok(Some(path))
}

fn comparable_path(path: &Path) -> String {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    #[cfg(windows)]
    {
        let mut text = resolved.to_string_lossy().replace('/', "\\");
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            text = format!(r"\\{rest}");
        } else if let Some(rest) = text.strip_prefix(r"\\?\") {
            text = rest.to_owned();
        }
        while text.ends_with('\\') && text.len() > 3 {
            text.pop();
        }
        text.to_lowercase()
    }
    #[cfg(not(windows))]
    {
        resolved.to_string_lossy().into_owned()
    }
}

fn clone_directory_contents(source: &Path, target: &Path) -> anyhow::Result<()> {
    if !source.exists() {
        return Ok(());
    }
    for entry in std::fs::read_dir(source)
        .with_context(|| tr_path("не удалось прочитать", "failed to read", source))?
    {
        let entry =
            entry.with_context(|| tr_path("не удалось прочитать", "failed to read", source))?;
        let from = entry.path();
        let to = target.join(entry.file_name());
        let metadata = std::fs::metadata(&from)
            .with_context(|| tr_path("не удалось прочитать", "failed to read", &from))?;
        if metadata.is_dir() {
            std::fs::create_dir_all(&to)
                .with_context(|| tr_path("не удалось создать", "failed to create", &to))?;
            clone_directory_contents(&from, &to)?;
        } else if std::fs::hard_link(&from, &to).is_err() {
            std::fs::copy(&from, &to).with_context(|| {
                format!(
                    "{} {} -> {}",
                    tr("не удалось скопировать", "failed to copy"),
                    from.display(),
                    to.display()
                )
            })?;
        }
    }
    Ok(())
}

fn cleanup_cloned_directory(source: &Path, target: &Path, target_existed: bool) {
    if target.exists() && source != target {
        let _ = std::fs::remove_dir_all(target);
    }
    if target_existed && source != target {
        let _ = std::fs::create_dir_all(target);
    }
}

fn part_path(final_path: &Path) -> PathBuf {
    let mut part = final_path.as_os_str().to_os_string();
    part.push(".part");
    PathBuf::from(part)
}

fn unique_download_paths(directory: &Path, base_name: &str) -> anyhow::Result<(PathBuf, PathBuf)> {
    std::fs::create_dir_all(directory)
        .with_context(|| tr_path("не удалось создать", "failed to create", directory))?;
    let base_path = Path::new(base_name);
    let stem = base_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("download");
    let extension = base_path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| format!(".{value}"))
        .unwrap_or_default();

    for index in 0..10_000 {
        let candidate_name = if index == 0 {
            base_name.to_owned()
        } else {
            format!("{stem} ({index}){extension}")
        };
        let final_path = directory.join(candidate_name);
        let temp_path = part_path(&final_path);
        if !final_path.exists() && !temp_path.exists() {
            return Ok((final_path, temp_path));
        }
    }
    bail!(
        "{}",
        tr(
            "не удалось подобрать свободное имя файла в папке загрузки",
            "could not find an available file name in the download folder"
        )
    );
}

/// Returns `(start offset, total size)` from a Content-Range header.
fn parse_content_range(value: &str) -> Option<(u64, Option<u64>)> {
    let rest = value.trim().strip_prefix("bytes ")?;
    let (range, total) = rest.split_once('/')?;
    let total = if total.trim() == "*" {
        None
    } else {
        Some(total.trim().parse().ok()?)
    };
    if range.trim() == "*" {
        return Some((0, total));
    }
    let start = range.split_once('-')?.0.trim().parse().ok()?;
    Some((start, total))
}

async fn finalize_http_download(
    store: &Arc<Mutex<HttpStore>>,
    id: &str,
    temp_path: &Path,
    final_path: &Path,
    total: u64,
) -> anyhow::Result<()> {
    tokio::fs::rename(temp_path, final_path)
        .await
        .with_context(|| tr_path("не удалось переименовать", "failed to rename", final_path))?;
    let final_len = tokio::fs::metadata(final_path)
        .await
        .map(|metadata| metadata.len())
        .unwrap_or(total);
    let mut http = lock(store);
    if let Some(record) = http.tasks.get_mut(id) {
        record.state = HttpTaskState::Completed;
        record.downloaded = final_len;
        record.total = final_len;
        record.error = None;
        http.speed_samples.remove(id);
        http.save()?;
    }
    Ok(())
}

async fn run_http_download(
    client: reqwest::Client,
    store: Arc<Mutex<HttpStore>>,
    id: String,
    mut cancel_rx: watch::Receiver<bool>,
) {
    let result = download_http(&client, &store, &id, &mut cancel_rx).await;
    if *cancel_rx.borrow() {
        return;
    }
    if let Err(error) = result {
        let mut http = lock(&store);
        if let Some(record) = http.tasks.get_mut(&id)
            && record.state == HttpTaskState::Downloading
        {
            record.state = HttpTaskState::Error;
            record.error = Some(format!("{error:#}"));
            record.downloaded = file_len(&record.temp_path);
            http.speed_samples.remove(&id);
            if let Err(save_error) = http.save() {
                eprintln!(
                    "rusttorrentclient: не удалось сохранить ошибку внешней загрузки: {save_error:#}"
                );
            }
        }
    }
}

async fn download_http(
    client: &reqwest::Client,
    store: &Arc<Mutex<HttpStore>>,
    id: &str,
    cancel_rx: &mut watch::Receiver<bool>,
) -> anyhow::Result<()> {
    let (url, temp_path, final_path, existing, etag, last_modified) = {
        let http = lock(store);
        let record = http
            .tasks
            .get(id)
            .context(tr("Загрузка не найдена.", "Download not found."))?;
        (
            record.url.clone(),
            PathBuf::from(&record.temp_path),
            PathBuf::from(&record.final_path),
            file_len(&record.temp_path),
            record.etag.clone(),
            record.last_modified.clone(),
        )
    };

    if *cancel_rx.borrow() {
        return Ok(());
    }

    let mut request = client
        .get(&url)
        .header(ACCEPT_ENCODING, "identity")
        .header(ACCEPT, "*/*");
    if existing > 0 {
        request = request.header(RANGE, format!("bytes={existing}-"));
        if let Some(etag) = &etag {
            request = request.header(IF_RANGE, etag);
        } else if let Some(last_modified) = &last_modified {
            request = request.header(IF_RANGE, last_modified);
        }
    }

    let mut response = tokio::select! {
        changed = cancel_rx.changed() => {
            let _ = changed;
            return Ok(());
        }
        response = request.send() => response.context(tr(
            "не удалось подключиться к серверу",
            "failed to connect to the server",
        ))?,
    };
    if *cancel_rx.borrow() {
        return Ok(());
    }

    let status = response.status();
    let start_offset: u64;
    let total: u64;

    if status == StatusCode::PARTIAL_CONTENT {
        start_offset = existing;
        let header = response
            .headers()
            .get(CONTENT_RANGE)
            .and_then(|value| value.to_str().ok());
        if let Some((start, parsed_total)) = header.and_then(parse_content_range) {
            if start != existing {
                let message = if crate::i18n::language() == Language::English {
                    format!(
                        "server returned a range at an unexpected position (expected {existing}, got {start})"
                    )
                } else {
                    format!(
                        "сервер вернул фрагмент с неожиданной позиции (ожидалось {existing}, получено {start})"
                    )
                };
                bail!("{message}");
            }
            total = parsed_total
                .unwrap_or_else(|| start_offset + response.content_length().unwrap_or(0));
        } else {
            total = start_offset + response.content_length().unwrap_or(0);
        }
    } else if status == StatusCode::OK {
        start_offset = 0;
        total = response.content_length().unwrap_or(0);
    } else if status == StatusCode::RANGE_NOT_SATISFIABLE {
        let header = response
            .headers()
            .get(CONTENT_RANGE)
            .and_then(|value| value.to_str().ok());
        if let Some((_, Some(server_total))) = header.and_then(parse_content_range)
            && existing == server_total
            && server_total > 0
        {
            return finalize_http_download(store, id, &temp_path, &final_path, server_total).await;
        }
        bail!(
            "{}",
            tr(
                "сервер отклонил запрос диапазона (HTTP 416)",
                "the server rejected the range request (HTTP 416)"
            )
        );
    } else {
        bail!(
            "{} HTTP {}",
            tr("сервер вернул", "the server returned"),
            status.as_u16()
        );
    }

    let response_etag = response
        .headers()
        .get(ETAG)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let response_last_modified = response
        .headers()
        .get(LAST_MODIFIED)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);

    {
        let mut http = lock(store);
        let record = http
            .tasks
            .get_mut(id)
            .context(tr("Загрузка была удалена.", "The download was removed."))?;
        record.state = HttpTaskState::Downloading;
        record.error = None;
        record.total = total;
        record.downloaded = start_offset;
        if response_etag.is_some() {
            record.etag = response_etag;
        }
        if response_last_modified.is_some() {
            record.last_modified = response_last_modified;
        }
        http.save()?;
    }

    let mut file = if start_offset == 0 {
        tokio::fs::File::create(&temp_path)
            .await
            .with_context(|| tr_path("не удалось создать", "failed to create", &temp_path))?
    } else {
        tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&temp_path)
            .await
            .with_context(|| tr_path("не удалось открыть", "failed to open", &temp_path))?
    };

    let mut downloaded = start_offset;
    let mut last_report = Instant::now();
    loop {
        if *cancel_rx.borrow() {
            return Ok(());
        }
        let chunk = tokio::select! {
            changed = cancel_rx.changed() => {
                let _ = changed;
                return Ok(());
            }
            chunk = response.chunk() => chunk.context(tr(
                "ошибка чтения файла с сервера",
                "failed to read the response from the server",
            ))?,
        };
        let Some(bytes) = chunk else {
            break;
        };
        if bytes.is_empty() {
            continue;
        }
        file.write_all(&bytes)
            .await
            .with_context(|| tr_path("не удалось записать", "failed to write", &temp_path))?;
        downloaded += bytes.len() as u64;

        let now = Instant::now();
        if now.duration_since(last_report) >= Duration::from_millis(200) {
            let mut http = lock(store);
            if let Some(record) = http.tasks.get_mut(id) {
                record.downloaded = downloaded;
            }
            last_report = now;
        }
    }

    file.flush()
        .await
        .with_context(|| tr_path("не удалось сохранить", "failed to save", &temp_path))?;
    drop(file);

    if total > 0 && downloaded != total {
        bail!(
            "{}: {} {downloaded} {} {total} {}",
            tr("соединение прервано", "connection interrupted"),
            tr("получено", "received"),
            tr("из", "of"),
            tr("байт", "bytes")
        );
    }
    let final_total = if total > 0 { total } else { downloaded };
    finalize_http_download(store, id, &temp_path, &final_path, final_total).await
}

fn ensure_torrent_extension(path: PathBuf) -> PathBuf {
    let has_torrent_extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("torrent"));
    if has_torrent_extension {
        return path;
    }

    let mut file_name = path.into_os_string();
    file_name.push(".torrent");
    PathBuf::from(file_name)
}

fn directory_contains_files(path: &Path) -> anyhow::Result<bool> {
    for entry in std::fs::read_dir(path)
        .with_context(|| tr_path("не удалось прочитать", "failed to read", path))?
    {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_file() {
            return Ok(true);
        }
        if file_type.is_dir() && directory_contains_files(&entry.path())? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn normalize_trackers(entries: Vec<String>) -> anyhow::Result<Vec<String>> {
    let mut trackers = Vec::new();
    for entry in entries {
        for part in entry.split(['\n', ',', ';']) {
            let tracker = part.trim();
            if tracker.is_empty() {
                continue;
            }
            let lower = tracker.to_ascii_lowercase();
            if !(lower.starts_with("http://")
                || lower.starts_with("https://")
                || lower.starts_with("udp://")
                || lower.starts_with("ws://")
                || lower.starts_with("wss://"))
            {
                bail!(
                    "{}: {tracker}",
                    tr("Некорректный адрес трекера", "Invalid tracker address")
                );
            }
            if !trackers.iter().any(|existing| existing == tracker) {
                trackers.push(tracker.to_owned());
            }
        }
    }
    Ok(trackers)
}

fn session_options(data_dir: &Path) -> anyhow::Result<SessionOptions> {
    let listen_addr = "0.0.0.0:0".parse()?;

    Ok(SessionOptions {
        dht: Some(DhtSessionConfig {
            persistence: Some(DhtPersistenceConfig {
                config_filename: Some(data_dir.join("dht.json")),
                dump_interval: Some(Duration::from_secs(60)),
            }),
            ..Default::default()
        }),
        persistence: Some(SessionPersistenceConfig::Json {
            folder: Some(data_dir.join("session")),
        }),
        fastresume: true,
        listen: Some(ListenerOptions {
            // Both transports are offered to peers. librqbit gives TCP priority
            // and tries uTP as a fallback for outgoing connections.
            mode: ListenerMode::TcpAndUtp,
            listen_addr,
            enable_upnp_port_forwarding: false,
            ipv4_only: true,
            ..Default::default()
        }),
        ipv4_only: true,
        client_name_and_version: Some(format!("rusttorrentclient/{}", env!("CARGO_PKG_VERSION"))),
        ..Default::default()
    })
}

pub(crate) fn portable_data_dir() -> PathBuf {
    // Keep the legacy data-folder name so the rename doesn't orphan existing profiles.
    if let Ok(executable) = std::env::current_exe()
        && let Some(executable_dir) = executable.parent()
    {
        let candidate = executable_dir.join("rust-torrent-data");
        if std::fs::create_dir_all(&candidate).is_ok() && is_writable(&candidate) {
            return candidate;
        }
    }
    fallback_data_dir()
}

fn is_writable(directory: &Path) -> bool {
    let probe = directory.join(format!(".write-test-{}", std::process::id()));
    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn fallback_data_dir() -> PathBuf {
    if let Some(local_data) = dirs::data_local_dir() {
        return local_data.join("rust-torrent");
    }
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        return PathBuf::from(local_app_data).join("rust-torrent");
    }
    if let Some(xdg_data_home) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(xdg_data_home).join("rust-torrent");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local/share/rust-torrent");
    }
    std::env::temp_dir().join("rust-torrent")
}

fn default_download_dir(data_dir: &Path) -> PathBuf {
    dirs::download_dir()
        .or_else(|| dirs::home_dir().map(|home| home.join("Downloads")))
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|profile| PathBuf::from(profile).join("Downloads"))
        })
        .unwrap_or_else(|| data_dir.join("downloads"))
        .join("rusttorrentclient")
}

fn load_settings(path: &Path) -> Settings {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
        .unwrap_or_default()
}

fn save_settings(path: &Path, settings: &Settings) -> anyhow::Result<()> {
    let bytes = serde_json::to_vec_pretty(settings)?;
    std::fs::write(path, bytes)
        .with_context(|| tr_path("не удалось записать", "failed to write", path))
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_content_range_headers() {
        assert_eq!(
            parse_content_range("bytes 100-199/1000"),
            Some((100, Some(1000)))
        );
        assert_eq!(parse_content_range("bytes 100-199/*"), Some((100, None)));
        assert_eq!(parse_content_range("bytes */1000"), Some((0, Some(1000))));
        assert_eq!(parse_content_range("items 0-1/2"), None);
        assert_eq!(parse_content_range("bytes 0-1/not-a-number"), None);
    }

    #[test]
    fn derives_and_sanitizes_http_file_names() {
        let url =
            reqwest::Url::parse("https://example.com/files/My%20File.bin?download=true").unwrap();
        assert_eq!(
            sanitize_file_name(&raw_file_name_from_url(&url)),
            "My File.bin"
        );
        let invalid_url = reqwest::Url::parse("https://example.com/files/bad:name%3F.bin").unwrap();
        assert_eq!(raw_file_name_from_url(&invalid_url), "bad:name?.bin");
        assert_eq!(
            sanitize_folder_name(&raw_file_name_from_url(&invalid_url)),
            "badname.bin"
        );
        assert_eq!(sanitize_file_name("bad:name?.bin"), "bad_name_.bin");
        assert_eq!(sanitize_file_name("  ...  "), "download");
        assert_eq!(percent_decode("a%20b%2Fc"), "a b/c");
    }

    #[test]
    fn sanitizes_download_folder_names_by_skipping_invalid_characters() {
        assert_eq!(sanitize_folder_name("bad:name?.bin"), "badname.bin");
        assert_eq!(sanitize_folder_name("a<b>c|d*e\"f/g\\h"), "abcdefgh");
        assert_eq!(sanitize_folder_name("  ...  "), "download");
        assert_eq!(sanitize_folder_name("CON"), "_CON");
        assert_eq!(sanitize_folder_name("nul.txt"), "_nul.txt");
        assert_eq!(sanitize_folder_name(".."), "download");
    }

    #[test]
    fn prepares_custom_download_folder_and_rejects_relative_paths() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "rusttorrentclient-custom-folder-test-{}-{unique}",
            std::process::id()
        ));
        let custom_folder = root.join("custom");
        let custom_text = custom_folder.to_string_lossy().into_owned();
        assert!(
            prepare_custom_download_folder(Some(&custom_text))
                .unwrap()
                .is_some()
        );
        assert!(custom_folder.is_dir());
        assert!(
            prepare_custom_download_folder(Some("  "))
                .unwrap()
                .is_none()
        );
        assert!(prepare_custom_download_folder(Some("relative\\folder")).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn clones_download_folder_contents_for_path_change() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "rusttorrentclient-relocation-test-{}-{unique}",
            std::process::id()
        ));
        let source = root.join("source");
        let target = root.join("target");
        std::fs::create_dir_all(source.join("nested")).unwrap();
        std::fs::create_dir_all(source.join("empty")).unwrap();
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(source.join("one.bin"), b"one").unwrap();
        std::fs::write(source.join("nested").join("two.bin"), b"two").unwrap();

        clone_directory_contents(&source, &target).unwrap();

        assert_eq!(std::fs::read(target.join("one.bin")).unwrap(), b"one");
        assert_eq!(
            std::fs::read(target.join("nested").join("two.bin")).unwrap(),
            b"two"
        );
        assert!(target.join("empty").is_dir());
        assert!(source.join("one.bin").is_file());

        cleanup_cloned_directory(&source, &target, true);
        assert!(source.join("one.bin").is_file());
        assert!(target.is_dir());
        assert_eq!(std::fs::read_dir(&target).unwrap().count(), 0);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn session_options_enable_tcp_and_utp() {
        let options = session_options(Path::new("test-data")).unwrap();
        let listener = options.listen.expect("listener options");
        assert!(matches!(listener.mode, ListenerMode::TcpAndUtp));
        assert!(listener.mode.tcp_enabled());
        assert!(listener.mode.utp_enabled());
        assert_eq!(listener.listen_addr.port(), 0);
        assert!(options.fastresume);
    }
}
