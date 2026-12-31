//! Downloads: the numbers come straight from the engine four times per second, and the speed is computed from the
//! bytes actually received, not estimated.
use super::ui::*;
use super::*;
use crate::orbs::Orb;
use std::sync::atomic::Ordering::Relaxed;
#[cfg(windows)]
use windows::Win32::Storage::FileSystem::{GetDriveTypeW, FILE_SHARE_READ, FILE_SHARE_WRITE};

#[derive(Clone, Copy, PartialEq)]
enum State { Run, Paused, Done, Stopped }

pub struct Dl {
    tab: u64,
    op: Option<engine::DlOp>,
    /// Set instead of `op` when Gennium downloads the file itself (media).
    job: Option<std::sync::Arc<crate::media::Job>>,
    /// Written to the download list on disk (not for private windows and Meteor tabs).
    keep: bool,
    path: PathBuf,
    host: String,
    got: i64,
    total: i64,
    state: State,
    why: &'static str,
    marks: VecDeque<(Instant, i64)>,
    speed: f64,
    /// Time spent downloading, without pauses.
    active: Duration,
    last: Instant,
    /// Finished, but the file has since been moved or deleted.
    gone: bool,
    /// Started since Gennium was opened, and not read from the list on disk.
    fresh: bool,
    /// Since when the toolbar says that it has ended.
    told: Option<Instant>,
    /// Earlier tries of the engine. It tells nothing more about the latest one when these are let go.
    older: Vec<engine::DlOp>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved { path: PathBuf, host: String, size: i64 }

/// Delay after the last byte before a complete file counts as finished.
const SETTLE: Duration = Duration::from_secs(2);
/// How long the toolbar says that downloads have ended.
const TOLD: Duration = Duration::from_secs(8);
/// Button number for clearing downloads whose file is gone.
const TIDY: u8 = 6;

/// The file at its final location has its full size. While downloading, the content is in a temporary file.
fn complete(path: &std::path::Path, total: i64) -> bool {
    std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() as i64 == total)
}

/// The file is no longer there. Files on a network are not checked: a server that does not answer would freeze the
/// window.
fn missing(path: &std::path::Path) -> bool {
    let root: std::path::PathBuf = path.components().take(2).collect();
    #[cfg(windows)]
    let far = unsafe { GetDriveTypeW(&HSTRING::from(root.as_path())) } == 4; // DRIVE_REMOTE
    #[cfg(not(windows))]
    // Other disks, among them those on a network.
    let far = ["/Volumes", "/media", "/mnt", "/run"].iter().any(|d| root == std::path::Path::new(d));
    !far && !path.as_os_str().to_string_lossy().starts_with("\\\\") && matches!(path.try_exists(), Ok(false))
}

/// Bytes per second from the trail (time, bytes). When data stops arriving, the number drops too.
fn rate(m: &VecDeque<(Instant, i64)>, now: Instant) -> f64 {
    let (Some(a), Some(b)) = (m.front(), m.back()) else { return 0.0 };
    let quiet = now.duration_since(b.0).as_secs_f64();
    if quiet > 5.0 {
        return 0.0;
    }
    let secs = b.0.duration_since(a.0).as_secs_f64() + (quiet - 1.0).max(0.0);
    if secs < 0.2 { 0.0 } else { (b.1 - a.1) as f64 / secs }
}

pub fn size(b: f64) -> String {
    let (v, u) = match b {
        b if b >= 1e9 => (b / 1073741824.0, "GB"),
        b if b >= 1e6 => (b / 1048576.0, "MB"),
        b => (b / 1024.0, "KB"),
    };
    if u == "KB" || v >= 100.0 { format!("{v:.0} {u}") } else { format!("{v:.1} {u}") }
}

fn left(secs: f64) -> String {
    let t = secs.ceil().max(1.0) as u64;
    match t {
        0..=59 => trf("{} dtk", &[&t]),
        60..=3599 => trf("{} mnt {} dtk", &[&(t / 60), &(t % 60)]),
        _ => trf("{} jam {} mnt", &[&(t / 3600), &(t % 3600 / 60)]),
    }
}

/// The state of a media download, in the same shape as one the engine handles.
fn job_read(job: &crate::media::Job) -> engine::DlRead {
    let end = match job.state.load(Relaxed) {
        crate::media::DONE => Some(engine::DlEnd::Done),
        crate::media::STOPPED => Some(engine::DlEnd::Stopped(job.why())),
        // The thread may still be waiting for the network; for the user it is over.
        _ if job.canceled.load(Relaxed) => Some(engine::DlEnd::Stopped("Dibatalkan")),
        _ if job.paused.load(Relaxed) => Some(engine::DlEnd::Paused),
        _ => None,
    };
    engine::DlRead { path: job.path(), got: job.got.load(Relaxed), total: job.total.load(Relaxed), end }
}

impl Dl {
    fn name(&self) -> String {
        self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }
    fn part(&self) -> f32 {
        if self.state == State::Done { 1.0 } else if self.total > 0 { (self.got as f32 / self.total as f32).clamp(0.0, 1.0) } else { 0.0 }
    }
    /// `true`: the engine is done with this download and does not need to be asked again.
    fn poll(&mut self) -> bool {
        let now = Instant::now();
        let r = match (&self.op, &self.job) {
            (Some(op), _) => engine::dl_read(op),
            (None, Some(job)) => job_read(job),
            _ => return true,
        };
        // The tab or its engine was closed while a complete file was still being checked: the file remains.
        if self.settled() && matches!(r.end, Some(engine::DlEnd::Stopped("Dibatalkan"))) && complete(&self.path, self.total) {
            return true;
        }
        if !r.path.as_os_str().is_empty() {
            self.path = r.path;
        }
        if r.got < self.got {
            self.marks.clear(); // from the start again
        }
        if r.got != self.got || self.marks.is_empty() {
            self.marks.push_back((now, r.got));
        }
        // On macOS the connections themselves are counted.
        #[cfg(windows)]
        engine::add_traffic((r.got - self.got).max(0) as u64);
        self.got = r.got;
        self.total = r.total;
        while self.marks.len() > 2 && now.duration_since(self.marks[0].0) > Duration::from_secs(3) {
            self.marks.pop_front();
        }
        // Time spent on the antivirus check after the last byte is not counted.
        if self.state == State::Run && !self.whole() {
            self.active += now.duration_since(self.last);
        }
        self.last = now;
        let ended = matches!(r.end, Some(engine::DlEnd::Done)) || self.job.is_some() && matches!(r.end, Some(engine::DlEnd::Stopped(_)));
        let state = match r.end {
            // Every byte has been received and the file has its real name, but the engine is still waiting for the
            // antivirus, sometimes for minutes. The file is complete, so the download counts as finished.
            None if self.whole() && (self.state == State::Done || self.marks.back().is_none_or(|m| now.duration_since(m.0) > SETTLE)) && complete(&self.path, self.total) => State::Done,
            None => State::Run,
            Some(engine::DlEnd::Done) => State::Done,
            Some(engine::DlEnd::Paused) => State::Paused,
            Some(engine::DlEnd::Stopped(why)) => {
                self.why = why;
                State::Stopped
            }
        };
        if state != self.state {
            self.marks.clear();
        }
        self.state = state;
        self.speed = if state == State::Run { rate(&self.marks, now) } else { 0.0 };
        ended
    }
    /// The file is complete, but the web engine has not declared it finished yet.
    fn settled(&self) -> bool {
        self.state == State::Done && self.op.is_some()
    }
    /// Every byte has been received.
    fn whole(&self) -> bool {
        self.total > 0 && self.got >= self.total
    }
    fn info(&self) -> String {
        let (got, total, speed) = (size(self.got as f64), size(self.total as f64), size(self.speed));
        match self.state {
            State::Done if self.gone => tr("Berkasnya sudah dipindah atau dihapus").into(),
            State::Run if self.whole() => trf("Memeriksa berkas…  ·  {}", &[&got]),
            State::Run if self.total > 0 && self.speed > 0.0 => {
                trf("{} dari {}  ·  {}/dtk  ·  sisa {}", &[&got, &total, &speed, &left((self.total - self.got) as f64 / self.speed)])
            }
            State::Run => trf("{}  ·  {}/dtk", &[&got, &speed]),
            State::Paused => trf("Dijeda  ·  {} dari {}", &[&got, &total]),
            State::Done if self.active.as_secs_f64() > 0.3 => {
                trf("Selesai  ·  {}  ·  rata-rata {}/dtk", &[&got, &size(self.got as f64 / self.active.as_secs_f64())])
            }
            State::Done => trf("Selesai  ·  {}", &[&got]),
            State::Stopped => tr(self.why).into(),
        }
    }
}

thread_local! {
    /// When the finished files were last looked up.
    static LOOKED: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
    /// Files being protected, the web engine's process id, and since when they are held.
    static HELD: std::cell::RefCell<Vec<(std::fs::File, u32, Instant)>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(not(windows))]
pub(crate) use crate::shell::mark_web;

/// Mark the file as coming from the internet if the engine had no time to, so that Windows still checks it when it
/// is opened.
#[cfg(windows)]
pub(crate) fn mark_web(path: &std::path::Path, host: &str) {
    let mut s = path.as_os_str().to_owned();
    s.push(":Zone.Identifier");
    let local = host.is_empty() || host.starts_with("localhost") || host.starts_with("127.");
    if !local && std::fs::metadata(path).is_ok() && std::fs::read(&s).is_err() {
        let _ = std::fs::write(&s, "[ZoneTransfer]\r\nZoneId=3\r\n");
    }
}

/// Release files that have been held long enough; the engine has finished canceling them.
pub fn release_old() {
    HELD.with(|h| h.borrow_mut().retain(|x| x.2.elapsed() < Duration::from_secs(30)));
}

/// When Gennium exits: hold the files until the web engine has really stopped, for at most 8 seconds.
pub fn release_after_engine() {
    let held = HELD.with(|h| std::mem::take(&mut *h.borrow_mut()));
    let Some(pid) = held.iter().map(|x| x.1).find(|p| *p != 0) else { return };
    engine::wait_exit(pid, 8000);
}

impl App {
    pub(super) fn load_dls(&mut self) {
        if self.private {
            return;
        }
        for d in load::<Vec<Saved>>(&self.dir, "unduhan.json").unwrap_or_default() {
            self.dls.push(Dl {
                tab: 0, op: None, job: None, keep: true, path: d.path, host: d.host, got: d.size, total: d.size, state: State::Done, why: "",
                marks: VecDeque::new(), speed: 0.0, active: Duration::ZERO, last: Instant::now(), gone: false, fresh: false, told: None, older: Vec::new(),
            });
        }
    }

    fn save_dls(&mut self) {
        let v: Vec<Saved> = self.dls.iter().filter(|d| d.keep && d.state == State::Done)
            .map(|d| Saved { path: d.path.clone(), host: d.host.clone(), size: d.got }).collect();
        let v = &v[v.len().saturating_sub(100)..];
        if !self.private {
            Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "unduhan.json", v);
        }
    }

    /// The download on the list that `op` is another try of. The engine tries again by itself when a connection breaks, and
    /// announces a new download every time; the one before is never heard of again. The name of the file may change.
    #[cfg(windows)]
    pub(super) fn dl_again(&self, op: &engine::DlOp) -> Option<usize> {
        let url = Some(engine::dl_url(op)).filter(|_| engine::dl_retry(op))?;
        let open = |d: &Dl| d.state != State::Done && d.why != "Dibatalkan";
        self.dls.iter().position(|d| open(d) && d.op.as_ref().is_some_and(|o| engine::dl_url(o) == url))
    }

    #[cfg(windows)]
    pub(super) fn dl_path(&self, n: usize) -> PathBuf {
        self.dls[n].path.clone()
    }

    pub(super) fn dl_new(&mut self, tab: u64, op: engine::DlOp) {
        #[cfg(windows)]
        if let Some(n) = self.dl_again(&op) {
            let d = &mut self.dls[n];
            let (ran, of) = (d.state == State::Run, d.tab);
            d.older.extend(d.op.replace(op));
            (d.tab, d.state, d.told) = (tab, State::Run, None);
            d.marks.clear();
            // The one before will not report its end to the tab.
            if let (true, Some(i)) = (ran, self.index(of)) {
                self.tabs[i].downloads = (self.tabs[i].downloads - 1).max(0);
            }
            return self.dl_poll();
        }
        let i = self.index(tab);
        let keep = !self.private && i.is_none_or(|i| self.tabs[i].burn.is_none());
        let d = Dl {
            tab,
            host: host_of(&engine::dl_url(&op)).into(), op: Some(op), job: None, keep, path: PathBuf::new(), got: 0, total: 0, state: State::Run,
            why: "", marks: VecDeque::new(), speed: 0.0, active: Duration::ZERO, last: Instant::now(), gone: false, fresh: true, told: None, older: Vec::new(),
        };
        self.dls.push(d);
        if self.set.open_new_downloads && self.set.dl_sidebar_default {
            self.downloads_sidebar = true;
            self.downloads_tab = 2;
            self.downloads_history = false;
        }
        // A small file may be complete by now. That is news as well.
        self.dl_poll();
    }

    /// Start downloading an item from the media menu. It no longer depends on the tab it came from.
    pub(super) fn dl_media(&mut self, item: crate::media::MediaItem, cookie: String, keep: bool, dir: Option<PathBuf>) {
        let dir = dir.map_or_else(|| self.set.downloads.clone(), |d| d.display().to_string());
        let job = crate::media::start_download(item, cookie, &dir);
        let mut d = Dl {
            tab: 0, host: job.host.clone(), op: None, job: Some(job), keep, path: PathBuf::new(), got: 0, total: 0, state: State::Run,
            why: "", marks: VecDeque::new(), speed: 0.0, active: Duration::ZERO, last: Instant::now(), gone: false, fresh: true, told: None, older: Vec::new(),
        };
        d.poll();
        self.dls.push(d);
        if self.set.open_new_downloads && self.set.dl_sidebar_default {
            self.downloads_sidebar = true;
            self.downloads_tab = 2;
            self.downloads_history = false;
        }
    }

    pub(super) fn dl_ytdlp(&mut self, item: crate::ytdlp::Format, url: String) {
        let dir = crate::media::target_dir(&self.set.downloads);
        let job = crate::ytdlp::start(item, url, dir);
        let path = job.path();
        let keep = !self.private && self.tabs[self.active].burn.is_none();
        let mut d = Dl {
            tab: 0, host: job.host.clone(), op: None, job: Some(job), keep, path, got: 0, total: 0, state: State::Run,
            why: "", marks: VecDeque::new(), speed: 0.0, active: Duration::ZERO, last: Instant::now(), gone: false, fresh: true, told: None, older: Vec::new(),
        };
        d.poll();
        self.dls.push(d);
        if self.set.open_new_downloads && self.set.dl_sidebar_default {
            self.downloads_sidebar = true;
            self.downloads_tab = 2;
            self.downloads_history = false;
        }
    }

    /// Whether downloads of `tab` (or of all tabs) are really still running. Files only waiting to be checked do
    /// not count, because `dl_guard` protects them.
    pub(super) fn dl_busy(&mut self, tab: Option<u64>) -> bool {
        self.dl_poll();
        let ours = |id: u64| tab.is_none_or(|t| t == id);
        let open: i32 = self.tabs.iter().filter(|t| ours(t.id)).map(|t| t.downloads).sum();
        let media = tab.is_none() && self.dls.iter().any(|d| d.job.is_some());
        media || open > self.dls.iter().filter(|d| ours(d.tab) && d.settled()).count() as i32
    }

    /// Called before a tab or the web engine is closed. The engine cancels downloads that are still being checked
    /// and deletes their files even though they are complete. While a file is held, it cannot be deleted.
    #[cfg(windows)]
    pub(super) fn dl_guard(&mut self, tab: Option<u64>) {
        use std::os::windows::fs::OpenOptionsExt;
        let engine = self.tabs.iter().find_map(|t| t.view.as_ref()).map_or(0, |v| v.process());
        for d in self.dls.iter().filter(|d| d.settled() && tab.is_none_or(|t| t == d.tab)) {
            let share = FILE_SHARE_READ.0 | FILE_SHARE_WRITE.0; // without permission to delete
            if let Ok(f) = std::fs::OpenOptions::new().read(true).share_mode(share).open(&d.path) {
                mark_web(&d.path, &d.host);
                HELD.with(|h| h.borrow_mut().push((f, engine, Instant::now())));
            }
        }
    }

    /// WebKit leaves finished files alone, so there is nothing to protect.
    #[cfg(not(windows))]
    pub(super) fn dl_guard(&mut self, _tab: Option<u64>) {}

    pub(super) fn dl_running(&self) -> bool {
        self.dls.iter().any(|d| d.state == State::Run) || self.torrents.is_running()
    }

    /// What the toolbar says about downloads is going to change.
    pub(super) fn dl_moving(&self) -> bool {
        self.dls.iter().any(|d| d.state == State::Run || d.told.is_some()) || self.torrents.is_moving()
    }

    /// Stop saying that downloads have ended: after a while, or when their own page is open. Not while others still run,
    /// so that all of them are counted, nor under the pointer, nor while nobody can see it.
    pub(super) fn dl_fade(&mut self) {
        let wait = self.dl_running() || self.minimized || self.bar_hidden() || self.hover == Some(Hit::Downloads);
        let Some(last) = self.dls.iter_mut().filter_map(|d| d.told.as_mut()).max() else { return };
        if wait {
            *last = Instant::now();
        }
        if last.elapsed() > TOLD || self.tabs[self.active].page == Page::Downloads {
            self.dls.iter_mut().for_each(|d| d.told = None);
        }
    }

    /// Refresh every download that has not finished.
    pub(super) fn dl_poll(&mut self) {
        let mut changed = false;
        let mut ended = Vec::new();
        for d in self.dls.iter_mut().filter(|d| d.op.is_some() || d.job.is_some()) {
            let before = d.state;
            let was = d.state == State::Done;
            if d.poll() {
                d.op = None;
                d.job = None;
                d.older.clear();
            }
            changed |= was != (d.state == State::Done);
            if before != d.state && (d.state == State::Done || d.state == State::Stopped && d.why != "Dibatalkan") {
                d.told = Some(Instant::now());
            }
            // Private windows and Meteor tabs leave no file names in the notification center.
            if d.keep && before != d.state {
                let name = d.path.file_name().unwrap_or_default().to_string_lossy().to_string();
                match d.state {
                    State::Done => ended.push(("Unduhan selesai", name, Some(d.path.clone()))),
                    State::Stopped if d.why != "Dibatalkan" => ended.push(("Unduhan gagal", format!("{name}\n{}", tr(d.why)), None)),
                    _ => {}
                }
            }
        }
        for (title, name, file) in ended {
            self.tell(tr(title).into(), name, file);
        }
        if changed {
            self.save_dls();
        }
    }

    /// Mark finished downloads whose file is gone, at most every two seconds.
    fn dl_look(&mut self) {
        if LOOKED.get().is_some_and(|t| t.elapsed() < Duration::from_secs(2)) {
            return;
        }
        for d in &mut self.dls {
            d.gone = d.state == State::Done && missing(&d.path);
        }
        LOOKED.set(Some(Instant::now()));
    }

    /// Take every download whose file is gone off the list. No file is touched.
    fn dl_tidy(&mut self) {
        LOOKED.set(None);
        self.dl_look();
        self.dls.retain(|d| !d.gone);
        self.save_dls();
    }

    pub(super) fn dl_act(&mut self, i: usize, what: u8) {
        if crate::torrent::is_id(i) {
            let id = crate::torrent::raw_id(i);
            match what {
                0 => if let Some(path) = self.torrents.open_path(id) {
                    unsafe { windows::Win32::UI::Shell::ShellExecuteW(Some(self.hwnd), w!("open"), &HSTRING::from(path.as_path()), None, None, SW_SHOWNORMAL); }
                },
                1 => self.torrents.toggle(id),
                2 | 4 => self.torrents.remove(id, false),
                _ => {}
            }
            return;
        }
        if what == 0 && self.set.torrent_links {
            if let Some(path) = self.dls.get(i).map(|download| download.path.clone()) {
                if path.extension().and_then(std::ffi::OsStr::to_str).is_some_and(|ext| ext.eq_ignore_ascii_case("torrent")) {
                    self.add_torrent(crate::torrent::Input::File(path));
                    return;
                }
            }
        }
        if what == TIDY {
            return self.dl_tidy();
        }
        let Some(d) = self.dls.get_mut(i) else { return };
        match (what, &d.op) {
            (0 | 3, _) if !d.path.exists() => {
                LOOKED.set(None);
                self.modals.push(Modal::Msg(tr("Berkasnya sudah tidak ada di folder unduhan.").into()));
            }
            (0, _) => unsafe {
                windows::Win32::UI::Shell::ShellExecuteW(Some(self.hwnd), w!("open"), &HSTRING::from(d.path.as_path()), None, None, SW_SHOWNORMAL);
            },
            (1, Some(op)) => {
                let _ = unsafe { if d.state == State::Run { op.Pause() } else { op.Resume() } };
                d.marks.clear();
            }
            (2, Some(op)) => {
                let _ = unsafe { op.Cancel() };
            }
            (1, None) => {
                if let Some(job) = &d.job {
                    job.paused.store(d.state == State::Run, Relaxed);
                    d.marks.clear();
                }
            }
            (2, None) => {
                if let Some(job) = &d.job {
                    job.cancel();
                }
            }
            (3, _) => {
                show_file(&d.path);
            }
            // Files held by the security check are decided in the engine's own panel.
            (5, _) => {
                if let Some(v) = self.tabs.iter().find_map(|t| t.view.as_ref()) {
                    v.downloads();
                }
            }
            (4, _) => {
                self.dls.remove(i);
                self.save_dls();
            }
            _ => {}
        }
        self.dl_poll();
    }

    /// Width of the download pill on the toolbar; 0 when this session has no downloads.
    pub(super) fn dl_pill_w(&self, w: i32) -> i32 {
        let news = self.dl_news();
        if w <= self.s(700) {
            return self.s(42); // the manager button stays available at every width
        }
        if !self.dls.iter().any(|d| d.fresh) && !self.torrents.is_running() {
            return self.s(42);
        }
        // Every digit counts as a zero, so that the bar does not move while the numbers change.
        let text = news.as_ref().map_or_else(|| self.dl_label().0.chars().map(|c| if c.is_ascii_digit() { '0' } else { c }).collect(), |n| n.1.clone());
        let dc = unsafe { GetDC(Some(self.hwnd)) };
        let wide = Canvas::measure(dc).text_width(&text, &self.fonts.small);
        unsafe { ReleaseDC(Some(self.hwnd), dc) };
        if news.is_some() { self.s(32 + 14 + 8) + wide.min(self.s(250)) } else { self.s(40 + 10 + 8) + wide }
    }

    /// What there is to say once the last download has ended: whether all went well, and the text. One line, however many
    /// there were.
    fn dl_news(&self) -> Option<(bool, String)> {
        let told: Vec<&Dl> = self.dls.iter().filter(|d| d.told.is_some()).collect();
        if told.is_empty() || self.dl_running() {
            return None;
        }
        let bad = told.iter().filter(|d| d.state == State::Stopped).count();
        let count = |t: &str, n: usize| if n > 1 { format!("{}  ·  {n}", tr(t)) } else { tr(t).to_string() };
        Some(match told[..] {
            _ if bad > 0 => (false, count("Unduhan gagal", bad)),
            [one] => (true, one.name()),
            _ => (true, count("Selesai", told.len())),
        })
    }

    /// The text of that pill, and how far the downloads are, from 0 to 1.
    pub(super) fn dl_label(&self) -> (String, f32) {
        let run: Vec<&Dl> = self.dls.iter().filter(|d| d.state == State::Run).collect();
        let torrent_run: Vec<_> = self.torrents.items().into_iter().filter(|item| item.state == 0).collect();
        if run.is_empty() && torrent_run.is_empty() {
            let d = self.dls.iter().rev().find(|d| d.fresh);
            return (tr(match d.map(|d| d.state) { Some(State::Paused) => "Dijeda", Some(State::Stopped) => "Unduhan", _ => "Selesai" }).to_string(), 1.0);
        }
        let got = run.iter().map(|d| d.got.max(0) as u64).sum::<u64>() + torrent_run.iter().map(|d| d.got).sum::<u64>();
        let total = run.iter().map(|d| d.total.max(d.got).max(0) as u64).sum::<u64>() + torrent_run.iter().map(|d| d.total).sum::<u64>();
        let speed = run.iter().map(|d| d.speed.max(0.0)).sum::<f64>() + torrent_run.iter().map(|d| d.speed).sum::<f64>();
        let part = got as f32 / total.max(1) as f32;
        (format!("{:.0}%  ·  {}/s", part * 100.0, size(speed)), part)
    }

    pub(super) fn paint_dl_pill(&mut self, c: &Canvas, r: RECT) {
        let k = self.col();
        let s = |v: i32| self.s(v);
        let g = self.glow(Hit::Downloads);
        if let Some((well, text)) = self.dl_news() {
            let (a, b) = self.grad();
            let (icon, ink) = if well { (self.on_grad(), self.on_grad()) } else { (0xe0263c, k.text) };
            if well { c.round2(&r, s(16), a, b) } else { c.round(&r, s(16), op(lerp(k.field, 0xe0263c, 0.18))) }
            c.text(if well { "\u{E73E}" } else { "\u{E7BA}" }, &rect(r.left + s(9), r.top, s(16), r.bottom - r.top), &self.fonts.icon, icon, CENTER);
            c.text(&text, &RECT { left: r.left + s(32), right: r.right - s(12), ..r }, &self.fonts.small, ink, LEFT);
            return self.hits.push((r, Hit::Downloads));
        }
        if !self.dls.iter().any(|d| d.fresh) {
            if g > 0.0 { c.round(&r, s(16), ((g * 255.0) as u32) << 24 | k.hover); }
            c.text("\u{E896}", &r, &self.fonts.icon, if self.downloads_sidebar { self.ac() } else { k.text }, CENTER);
            return self.hits.push((r, Hit::Downloads));
        }
        if g > 0.0 {
            c.round(&r, s(16), ((g * 255.0) as u32) << 24 | k.hover);
        }
        let (text, part) = self.dl_label();
        let bar = rect(r.left + s(9), (r.top + r.bottom) / 2 - s(2), s(24), s(5));
        c.round(&bar, s(2), op(lerp(k.hover, k.dim, 0.35)));
        c.round(&RECT { right: bar.left + ((s(24) as f32 * part) as i32).max(s(5)), ..bar }, s(2), op(self.ac()));
        c.text(&text, &RECT { left: r.left + s(40), right: r.right - s(2), ..r }, &self.fonts.small, k.text, LEFT);
        self.hits.push((r, Hit::Downloads));
    }

    pub(super) fn sidebar_downloads(&self) -> Vec<(usize, String, String, f32, u8)> {
        let mut items: Vec<_> = self.dls.iter().enumerate().rev().map(|(i, d)| {
            let status = match d.state { State::Run => 0, State::Paused => 1, State::Done => 2, State::Stopped => 3 };
            (i, d.name(), d.info(), d.part(), status)
        }).collect();
        items.extend(self.torrents.items().into_iter().rev().map(|item| (
            item.id | crate::torrent::ID_TAG,
            item.name,
            item.info,
            item.progress,
            item.state,
        )));
        items
    }

    pub(super) fn dl_clear_history(&mut self) {
        self.dls.retain(|item| matches!(item.state, State::Run | State::Paused));
        self.save_dls();
        self.torrents.clear_history(false);
    }

    pub(super) fn add_torrent(&mut self, input: crate::torrent::Input) {
        let output = crate::media::target_dir(&self.set.downloads);
        if let Err(error) = self.torrents.add(input, output) {
            self.modals.push(Modal::Msg(error));
            return;
        }
        if self.set.open_new_downloads {
            self.downloads_sidebar = true;
            self.downloads_tab = 2;
            self.downloads_history = false;
            self.downloads_scroll = 0;
        }
    }

    /// Delete one completed download's file, then remove its history record.
    pub(super) fn dl_delete_history_file(&mut self, i: usize) {
        if crate::torrent::is_id(i) {
            self.torrents.remove(crate::torrent::raw_id(i), true);
            return;
        }
        let Some(item) = self.dls.get(i) else { return };
        if matches!(item.state, State::Run | State::Paused) { return; }
        let path = item.path.clone();
        if path.as_os_str().is_empty() { return; }
        match std::fs::remove_file(&path) {
            Ok(()) => {
                self.dls.remove(i);
                self.save_dls();
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                self.dls.remove(i);
                self.save_dls();
            }
            Err(_) => self.modals.push(Modal::Msg(tr("Berkas tidak dapat dihapus dan tetap ada di Riwayat.").into())),
        }
    }

    /// Stop an active download before removing its record, optionally deleting its partial file too.
    pub(super) fn dl_remove_active(&mut self, i: usize, delete_file: bool) {
        if crate::torrent::is_id(i) {
            self.torrents.remove(crate::torrent::raw_id(i), delete_file);
            return;
        }
        let Some(item) = self.dls.get_mut(i) else { return };
        if !matches!(item.state, State::Run | State::Paused) { return; }
        if let Some(op) = &item.op { let _ = unsafe { op.Cancel() }; }
        if let Some(job) = &item.job { job.cancel(); }
        let path = item.path.clone();
        if delete_file && !path.as_os_str().is_empty() && path.exists() {
            if std::fs::remove_file(&path).is_err() {
                self.modals.push(Modal::Msg(tr("Berkas tidak dapat dihapus; unduhan dihentikan dan tetap ada di Aktif.").into()));
                return;
            }
        }
        self.dls.remove(i);
        self.save_dls();
    }

    /// Actions offered by the History clear menu: remove records, remove files and records, or open the folder.
    pub(super) fn dl_clear_action(&mut self, action: u8) {
        match action {
            0 => self.dl_clear_history(),
            1 => {
                let mut failed = 0usize;
                self.dls.retain(|item| {
                    if matches!(item.state, State::Run | State::Paused) { return true; }
                    if item.path.as_os_str().is_empty() || !item.path.exists() { return false; }
                    match std::fs::remove_file(&item.path) {
                        Ok(()) => false,
                        Err(_) => { failed += 1; true }
                    }
                });
                self.save_dls();
                self.torrents.clear_history(true);
                if failed > 0 {
                    self.modals.push(Modal::Msg(trf("{} berkas tidak dapat dihapus dan tetap ada di Riwayat.", &[&failed])));
                }
            }
            2 => {
                let dir = crate::media::target_dir(&self.set.downloads);
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    let _ = std::process::Command::new("explorer.exe").raw_arg(format!("\"{}\"", dir.display())).spawn();
                }
                #[cfg(not(windows))]
                {
                    let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
                }
            }
            _ => {}
        }
    }

    pub(super) fn paint_downloads(&mut self, buf: &Surface) {
        self.dl_look();
        let c = Canvas::new(buf);
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        let area = self.content;
        let (ga, gb) = self.grad();
        c.fill(&area, k.page);
        let w = s(860).min(area.right - s(40));
        let x = (area.right - w) / 2;
        let n = self.dls.len();
        // Running downloads have a progress line below their text.
        let going = |d: &Dl| matches!(d.state, State::Run | State::Paused);
        let tall = |d: &Dl| s(if going(d) { TWO_ROW + 12 } else { TWO_ROW });
        self.scroll_max = (s(14 + BELOW + 20) + self.dls.iter().map(tall).sum::<i32>() - (area.bottom - area.top)).max(0);
        self.last_row.set((i32::MIN, 0));
        let y0 = area.top + s(14) - self.scroll;
        let run = self.dls.iter().filter(|d| d.state == State::Run).count();
        let sub = if run > 0 {
            trf("{} berjalan  ·  {}/dtk", &[&run, &size(self.dls.iter().map(|d| d.speed).sum())])
        } else {
            trf("{} berkas", &[&n])
        };
        let gone = self.dls.iter().filter(|d| d.gone).count();
        let bw = if gone > 0 { c.text_width(tr("Bersihkan yang hilang"), &self.fonts.semi) + s(62) } else { 0 };
        let sub = if gone > 0 { format!("{sub}  ·  {}", trf("{} hilang", &[&gone])) } else { sub };
        self.hero(&c, buf, rect(x, y0, w, s(HERO)), tr("Unduhan"), &sub, bw, Orb::Comet, if n == 0 { tr("Belum ada unduhan") } else { "" });
        if gone > 0 {
            self.pill(&c, rect(x + w - s(16) - bw, y0 + s((HERO - KNOB) / 2), bw, s(KNOB)), "\u{E74D}", "Bersihkan yang hilang", Hit::Dl(0, TIDY), false);
        }
        let mut y = y0 + s(BELOW);
        for at in 0..n {
            let i = n - 1 - at; // newest first
            let r = rect(x, y, w, tall(&self.dls[i]));
            y = r.bottom;
            if r.top > area.bottom {
                break;
            }
            if r.bottom < area.top {
                continue;
            }
            self.flat_row(&c, &r, 0.0);
            let d = &self.dls[i];
            let (state, part, name, host, info, why) = (d.state, d.part(), d.name(), d.host.clone(), d.info(), d.why);
            let gone = d.gone;
            let resumable = d.op.as_ref().is_some_and(engine::dl_can_resume);
            // buttons, from right to left
            let mut acts: Vec<(&str, &str, u8, bool)> = match state {
                // WebKitGTK cannot go on with a download.
                State::Run if cfg!(target_os = "linux") => vec![("\u{E711}", "Batal", 2, false)],
                State::Run => vec![("\u{E711}", "Batal", 2, false), ("\u{E769}", "Jeda", 1, false)],
                State::Paused => vec![("\u{E711}", "Batal", 2, false), ("\u{E768}", "Lanjut", 1, true)],
                State::Done if gone => vec![("\u{E8BB}", "", 4, false)],
                State::Done => vec![("\u{E8BB}", "", 4, false), ("\u{E8B7}", "Folder", 3, false), ("\u{E8A7}", "Buka", 0, false)],
                State::Stopped => vec![("\u{E8BB}", "", 4, false)],
            };
            if state == State::Stopped && why == engine::DL_HELD {
                acts.push(("\u{EA18}", "Tinjau", 5, true));
            } else if state == State::Stopped && resumable {
                acts.push(("\u{E768}", "Lanjut", 1, true));
            }
            let going = going(d);
            let mid = s(TWO_ROW / 2);
            let mut end = r.right - s(18);
            for (g, label, what, main) in acts {
                let hit = Hit::Dl(i, what);
                if label.is_empty() {
                    self.button(&c, rect(end - s(30), r.top + mid - s(15), s(30), s(30)), g, hit, true, Some(k.dim));
                    end -= s(36);
                } else {
                    let bw = c.text_width(tr(label), &self.fonts.semi) + s(48);
                    self.pill(&c, rect(end - bw, r.top + mid - s(KNOB / 2), bw, s(KNOB)), g, label, hit, main);
                    end -= bw + s(8);
                }
            }
            if going {
                let pct = format!("{:.0}%", part * 100.0);
                let pw = c.text_width("100%", &self.fonts.head) + s(6);
                c.text(&pct, &rect(end - s(6) - pw, r.top + mid - s(20), pw, s(40)), &self.fonts.head, k.text, RIGHT);
                end -= pw + s(14);
            }
            let mut l = r.left + s(18);
            c.text(&name, &RECT { left: l, top: r.top + mid - s(20), right: end - s(8), bottom: r.top + mid + s(2) }, &self.fonts.bold, if gone { k.dim } else { k.text }, LEFT);
            let info = if host.is_empty() { info } else { format!("{info}  ·  {host}") };
            let line = RECT { left: l, top: r.top + mid - s(1), right: end - s(8), bottom: r.top + mid + s(19) };
            if state == State::Stopped || gone {
                c.text("\u{E7BA}", &RECT { right: l + s(16), ..line }, &self.fonts.icon, 0xe0263c, CENTER);
                l += s(22);
            }
            c.text(&info, &RECT { left: l, ..line }, &self.fonts.small, k.dim, LEFT);
            if going {
                let bar = rect(r.left + s(18), r.bottom - s(13), r.right - r.left - s(36), s(5));
                c.round(&bar, s(2), op(k.hover));
                let fill = ((bar.right - bar.left) as f32 * part) as i32;
                if fill > 0 {
                    c.round2(&RECT { right: bar.left + fill.max(s(5)), ..bar }, s(2), ga, gb);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn berkas_utuh() {
        let f = std::env::temp_dir().join(format!("gennium-uji-{}", std::process::id()));
        std::fs::write(&f, [0; 5]).unwrap();
        assert!(complete(&f, 5) && !complete(&f, 6));
        std::fs::remove_file(&f).unwrap();
        assert!(!complete(&f, 5));
    }

    #[test]
    fn berkas_hilang() {
        let f = std::env::temp_dir().join(format!("gennium-hilang-{}", std::process::id()));
        std::fs::write(&f, [0; 5]).unwrap();
        assert!(!missing(&f));
        std::fs::remove_file(&f).unwrap();
        assert!(missing(&f));
        // A network path is never looked up, so it never counts as gone.
        assert!(!missing(std::path::Path::new(r"\\gennium.invalid\x\y.zip")));
    }

    #[test]
    fn kecepatan_asli() {
        let t = Instant::now();
        let at = |ms: u64| t + Duration::from_millis(ms);
        // 2 MB per second, recorded every 500 ms
        let m: VecDeque<_> = (0..=6).map(|i| (at(i * 500), i as i64 * 1_000_000)).collect();
        assert_eq!(rate(&m, at(3000)).round(), 2_000_000.0);
        assert_eq!(rate(&m, at(3400)).round(), 2_000_000.0);
        assert!(rate(&m, at(6000)) < 1_300_000.0);
        assert_eq!(rate(&m, at(9000)), 0.0);
        assert_eq!(rate(&VecDeque::from([(t, 0)]), t), 0.0);
    }

    #[test]
    fn tulisan_ukuran() {
        assert_eq!(size(512.0 * 1024.0), "512 KB");
        assert_eq!(size(12.34 * 1048576.0), "12.3 MB");
        assert_eq!(size(2.5 * 1073741824.0), "2.5 GB");
        assert_eq!(left(75.0), "1 min 15 s");
        assert_eq!(left(3700.0), "1 h 1 min");
    }
}
