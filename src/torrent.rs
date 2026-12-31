//! BitTorrent downloads, kept separate from WebView2 and media downloads.
use librqbit::{AddTorrent, AddTorrentOptions, DhtSessionConfig, ManagedTorrent, Session, SessionOptions, SessionPersistenceConfig, TorrentStatsState};
use librqbit::api::TorrentIdOrHash;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

pub const ID_TAG: usize = 1usize << (usize::BITS - 1);
static NEXT_ID: AtomicUsize = AtomicUsize::new(1usize << (usize::BITS - 2));

pub fn is_id(id: usize) -> bool { id & ID_TAG != 0 }
pub fn raw_id(id: usize) -> usize { id & !ID_TAG }

#[derive(Clone)]
pub enum Input {
    Magnet(String),
    Url(String),
    File(PathBuf),
}

pub fn is_link(value: &str) -> bool {
    let value = value.trim();
    value.get(..7).is_some_and(|s| s.eq_ignore_ascii_case("magnet:"))
        || value.split(['?', '#']).next().is_some_and(|path| path.to_ascii_lowercase().ends_with(".torrent"))
}

#[derive(Clone, PartialEq)]
pub struct Item {
    pub id: usize,
    pub name: String,
    pub info: String,
    pub progress: f32,
    pub state: u8,
    pub speed: f64,
    pub total: u64,
    pub got: u64,
    pub folder: PathBuf,
}

enum Command {
    Add { id: usize, input: Input, output: PathBuf },
    Toggle(usize),
    Remove { id: usize, delete_files: bool },
    Shutdown,
}

type Items = Arc<Mutex<BTreeMap<usize, Item>>>;
type Handles = Arc<Mutex<HashMap<usize, Arc<ManagedTorrent>>>>;

fn dht_config(profile: &std::path::Path, private: bool) -> DhtSessionConfig {
    DhtSessionConfig {
        persistence: (!private).then(|| librqbit::dht::DhtPersistenceConfig {
            config_filename: Some(profile.join("torrent-session").join("dht.json")),
            ..Default::default()
        }),
        ..DhtSessionConfig::default()
    }
}

pub struct Client {
    tx: std::sync::mpsc::Sender<Command>,
    items: Items,
    notices: Arc<Mutex<Vec<String>>>,
}

impl Client {
    pub fn new(hwnd: HWND, profile: PathBuf, private: bool) -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        let items = Arc::new(Mutex::new(BTreeMap::new()));
        let notices = Arc::new(Mutex::new(Vec::new()));
        let thread_items = items.clone();
        let thread_notices = notices.clone();
        let notify_hwnd = hwnd.0 as isize;
        let _ = std::thread::Builder::new().name("gennium-torrent-client".into()).spawn(move || {
            let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().worker_threads(2).build() {
                Ok(runtime) => runtime,
                Err(error) => {
                    thread_notices.lock().unwrap().push(format!("BitTorrent could not start: {error}"));
                    notify(notify_hwnd);
                    return;
                }
            };
            let options = SessionOptions {
                dht: Some(dht_config(&profile, private)),
                fastresume: true,
                persistence: (!private).then(|| SessionPersistenceConfig::Json { folder: Some(profile.join("torrent-session")) }),
                ..SessionOptions::default()
            };
            let session = match runtime.block_on(Session::new_with_opts(profile.join("torrents"), options)) {
                Ok(session) => session,
                Err(error) => {
                    thread_notices.lock().unwrap().push(format!("BitTorrent could not start: {error}"));
                    notify(notify_hwnd);
                    return;
                }
            };
            let handles: Handles = Arc::new(Mutex::new(HashMap::new()));
            session.with_torrents(|torrents| {
                let mut handles = handles.lock().unwrap();
                let mut items = thread_items.lock().unwrap();
                for (id, handle) in torrents {
                    let handle = handle.clone();
                    handles.insert(id, handle.clone());
                    items.insert(id, snapshot(id, &handle));
                }
            });

            let update_handles = handles.clone();
            let update_items = thread_items.clone();
            let update_hwnd = notify_hwnd;
            let updater = runtime.spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_millis(400));
                let mut prior: BTreeMap<usize, Item> = BTreeMap::new();
                loop {
                    tick.tick().await;
                    let mut current: BTreeMap<usize, Item> = update_handles.lock().unwrap().iter()
                        .map(|(id, handle)| (*id, snapshot(*id, handle))).collect();
                    let previous_items = update_items.lock().unwrap().clone();
                    let handle_ids = update_handles.lock().unwrap().keys().copied().collect::<std::collections::HashSet<_>>();
                    for (id, item) in previous_items {
                        if !handle_ids.contains(&id) && (item.state == 3 || item.info == "Connecting to trackers and peers…") {
                            current.entry(id).or_insert(item);
                        }
                    }
                    if current != prior {
                        *update_items.lock().unwrap() = current.clone();
                        prior = current;
                        notify(update_hwnd);
                    }
                }
            });

            while let Ok(command) = rx.recv() {
                match command {
                    Command::Add { id, input, output } => {
                        let session = session.clone();
                        let handles = handles.clone();
                        let items = thread_items.clone();
                        let notices = thread_notices.clone();
                        let notify_hwnd = notify_hwnd;
                        runtime.spawn(async move {
                            let name_hint = match &input {
                                Input::Magnet(_) => "Magnet torrent".to_string(),
                                Input::Url(url) => url.split(['?', '#']).next().unwrap_or(url).rsplit('/').next().unwrap_or("Torrent file").to_string(),
                                Input::File(path) => path.file_stem().unwrap_or_default().to_string_lossy().to_string(),
                            };
                            let source = match input {
                                Input::Magnet(uri) | Input::Url(uri) => AddTorrent::from_url(uri),
                                Input::File(path) => match std::fs::read(&path) {
                                    Ok(bytes) => AddTorrent::from_bytes(bytes),
                                    Err(error) => {
                                        add_error(&items, &notices, notify_hwnd, id, name_hint, error.to_string());
                                        return;
                                    }
                                },
                            };
                            let options = AddTorrentOptions {
                                output_folder: Some(output.to_string_lossy().into_owned()),
                                overwrite: true,
                                ..AddTorrentOptions::default()
                            };
                            match session.add_torrent(source, Some(options)).await {
                                Ok(response) => match response.into_handle() {
                                    Some(handle) => {
                                        let key = handle.id();
                                        let mut all_handles = handles.lock().unwrap();
                                        let mut all_items = items.lock().unwrap();
                                        if all_handles.contains_key(&key) {
                                            all_items.remove(&id);
                                        } else {
                                            all_handles.insert(id, handle.clone());
                                            all_items.insert(id, snapshot(id, &handle));
                                        }
                                    }
                                    None => add_error(&items, &notices, notify_hwnd, id, name_hint, "The torrent did not start.".into()),
                                },
                                Err(error) => add_error(&items, &notices, notify_hwnd, id, name_hint, error.to_string()),
                            }
                        });
                    }
                    Command::Toggle(id) => {
                        let session = session.clone();
                        let handle = handles.lock().unwrap().get(&id).cloned();
                        if let Some(handle) = handle {
                            runtime.spawn(async move {
                                let result = if handle.is_paused() { session.unpause(&handle).await } else { session.pause(&handle).await };
                                if let Err(error) = result { eprintln!("BitTorrent pause/resume failed: {error}"); }
                            });
                        }
                    }
                    Command::Remove { id, delete_files } => {
                        let session = session.clone();
                        let handles = handles.clone();
                        let items = thread_items.clone();
                        let notices = thread_notices.clone();
                        let handle = handles.lock().unwrap().get(&id).cloned();
                        if let Some(handle) = handle {
                            runtime.spawn(async move {
                                match session.delete(TorrentIdOrHash::from(handle.id()), delete_files).await {
                                    Ok(()) => {
                                        handles.lock().unwrap().remove(&id);
                                        items.lock().unwrap().remove(&id);
                                    }
                                    Err(error) => notices.lock().unwrap().push(format!("Torrent could not be removed: {error}")),
                                }
                            });
                        } else {
                            thread_items.lock().unwrap().remove(&id);
                        }
                    }
                    Command::Shutdown => break,
                }
            }
            updater.abort();
            runtime.block_on(session.stop());
        }).expect("could not create the BitTorrent service thread");
        Self { tx, items, notices }
    }

    pub fn add(&self, input: Input, output: PathBuf) -> Result<usize, String> {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let name = match &input {
            Input::Magnet(_) => "Magnet torrent".to_string(),
            Input::Url(url) => url.split(['?', '#']).next().unwrap_or(url).rsplit('/').next().unwrap_or("Torrent file").to_string(),
            Input::File(path) => path.file_stem().unwrap_or_default().to_string_lossy().to_string(),
        };
        self.items.lock().unwrap().insert(id, Item {
            id, name, info: "Connecting to trackers and peers…".into(), progress: 0.0,
            state: 0, speed: 0.0, total: 0, got: 0, folder: output.clone(),
        });
        if self.tx.send(Command::Add { id, input, output }).is_err() {
            self.items.lock().unwrap().remove(&id);
            return Err("BitTorrent service is unavailable.".into());
        }
        Ok(id)
    }

    pub fn toggle(&self, id: usize) { let _ = self.tx.send(Command::Toggle(id)); }
    pub fn remove(&self, id: usize, delete_files: bool) { let _ = self.tx.send(Command::Remove { id, delete_files }); }
    pub fn clear_history(&self, delete_files: bool) {
        for item in self.items().into_iter().filter(|item| item.state >= 2) { self.remove(item.id, delete_files); }
    }
    pub fn items(&self) -> Vec<Item> { self.items.lock().unwrap().values().cloned().collect() }
    pub fn is_running(&self) -> bool { self.items.lock().unwrap().values().any(|item| item.state == 0) }
    pub fn is_moving(&self) -> bool { self.is_running() }
    pub fn take_notices(&self) -> Vec<String> { std::mem::take(&mut *self.notices.lock().unwrap()) }

    pub fn open_path(&self, id: usize) -> Option<PathBuf> {
        self.items.lock().unwrap().get(&id).map(|item| item.folder.clone())
    }
}

impl Drop for Client {
    fn drop(&mut self) { let _ = self.tx.send(Command::Shutdown); }
}

fn add_error(items: &Items, notices: &Arc<Mutex<Vec<String>>>, hwnd: isize, id: usize, name: String, error: String) {
    if let Some(item) = items.lock().unwrap().get_mut(&id) {
        item.name = name;
        item.info = format!("Torrent failed: {error}");
        item.state = 3;
    }
    notices.lock().unwrap().push(format!("BitTorrent download failed.\n\n{error}"));
    notify(hwnd);
}

fn snapshot(id: usize, handle: &ManagedTorrent) -> Item {
    let stats = handle.stats();
    let total = stats.total_bytes;
    let got = stats.progress_bytes;
    let speed = stats.live.as_ref().map_or(0.0, |live| live.download_speed.as_bytes() as f64);
    let peers = stats.live.as_ref().map_or(0, |live| live.snapshot.peer_stats.live);
    let piece_ms = stats.live.as_ref().and_then(|live| live.average_piece_download_time).map(|duration| duration.as_millis());
    let progress = if total == 0 { 0.0 } else { (got as f64 / total as f64).clamp(0.0, 1.0) as f32 };
    let state = match stats.state {
        TorrentStatsState::Error => 3,
        TorrentStatsState::Paused => 1,
        _ if stats.finished => 2,
        _ => 0,
    };
    let info = if state == 3 {
        stats.error.unwrap_or_else(|| "Torrent error".into())
    } else if state == 1 {
        format!("Paused · {} of {}", human(got), human(total))
    } else if state == 2 {
        format!("Done · {}", human(total))
    } else if total > 0 {
        let mut details = format!("{} peers", peers);
        if let Some(ms) = piece_ms {
            details.push_str(&format!(" · piece avg {ms} ms"));
        }
        if peers == 0 {
            format!("{} of {} · Connecting to peers", human(got), human(total))
        } else {
            format!("{} of {} · {}/s · {}", human(got), human(total), human(speed.max(0.0) as u64), details)
        }
    } else { "Connecting to trackers and peers…".into() };
    Item {
        id, name: handle.name().unwrap_or_else(|| "BitTorrent download".into()), info, progress, state,
        speed, total, got, folder: handle.output_folder().to_path_buf(),
    }
}

fn notify(hwnd: isize) {
    unsafe { let _ = PostMessageW(Some(HWND(hwnd as _)), crate::app::WM_TORRENT, WPARAM(0), LPARAM(0)); }
}

fn human(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut amount = bytes as f64;
    let mut unit = 0;
    while amount >= 1024.0 && unit + 1 < UNITS.len() { amount /= 1024.0; unit += 1; }
    if unit == 0 { format!("{bytes} B") } else { format!("{amount:.1} {}", UNITS[unit]) }
}

#[cfg(test)]
mod tests {
    use super::dht_config;
    use std::path::Path;

    #[test]
    fn persistent_dht_state_is_scoped_to_each_profile() {
        let first = dht_config(Path::new("data/profiles/first"), false);
        let second = dht_config(Path::new("data/profiles/second"), false);
        let first_path = first.persistence.unwrap().config_filename.unwrap();
        let second_path = second.persistence.unwrap().config_filename.unwrap();
        assert_ne!(first_path, second_path);
        assert_eq!(first_path, Path::new("data/profiles/first/torrent-session/dht.json"));
        assert_eq!(second_path, Path::new("data/profiles/second/torrent-session/dht.json"));
    }

    #[test]
    fn private_dht_state_is_not_persisted() {
        assert!(dht_config(Path::new("data/profiles/private"), true).persistence.is_none());
    }
}
