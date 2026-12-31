//! Application state, event handling, and interface painting.
//!
//! The important rule: every event enters a queue and is handled one at a time in `drain`. Menus and dialogs (which
//! run their own message loop) run as a `Modal` after the borrow of `APP` is released, so it is never borrowed
//! twice.
use crate::carbon;
use crate::engine::{self, Env, View};
use crate::gfx::*;
use crate::icon;
use crate::keys;
use crate::lang::{self, tr, trf};
use crate::look::{self, own};
use crate::update;
use crate::scene;
use crate::store::{self, *};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
use windows::Win32::UI::Controls::SetWindowTheme;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[path = "dl.rs"]
pub(crate) mod dl;
#[path = "ext.rs"]
mod ext;
#[path = "intro.rs"]
mod intro;
#[path = "shop_page.rs"]
#[cfg_attr(target_os = "linux", allow(dead_code))] // its web engine cannot run extensions yet
mod shop_page;
#[path = "ui.rs"]
mod ui;
#[path = "moving.rs"]
mod moving;

thread_local! {
    pub static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static QUEUE: RefCell<VecDeque<Ev>> = const { RefCell::new(VecDeque::new()) };
    pub static MAIN: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    /// True while the address box text is changed by the program instead of the user.
    pub static SETTING_TEXT: Cell<bool> = const { Cell::new(false) };
    /// A menu or dialog is open.
    pub static POP_OPEN: Cell<bool> = const { Cell::new(false) };
    /// The dialog that waits for a new shortcut is open, so Alt with a key belongs to it.
    pub static KEYS_WAIT: Cell<bool> = const { Cell::new(false) };
    /// Full screen is active, so Esc means leaving it.
    static FULL: Cell<bool> = const { Cell::new(false) };
    /// Interface size in percent, for the smallest window size: Windows asks for it before `APP` exists.
    static PERCENT: Cell<i32> = const { Cell::new(100) };
    /// Text color, background, and brush of the address box. Kept apart from `APP` because Windows also asks for
    /// them while `APP` is borrowed (the box would turn white if that failed).
    pub static EDIT_COLORS: Cell<(COLORREF, COLORREF, HBRUSH)> =
        const { Cell::new((COLORREF(0), COLORREF(0), HBRUSH(std::ptr::null_mut()))) };
    /// Row-matched background for the inline Arc folder rename control.
    pub static ARC_INLINE_EDIT_COLORS: Cell<(COLORREF, HBRUSH)> =
        const { Cell::new((COLORREF(0), HBRUSH(std::ptr::null_mut()))) };
}

pub const WM_DRAIN: u32 = WM_APP + 1;
/// Sent by the painting thread when the wallpaper is finished.
pub const WM_SCENE: u32 = WM_APP + 2;
/// Title and explanation when a site has no encryption.
const PLAIN: (&str, &str) = ("Situs ini tidak mendukung koneksi aman", "Orang di jaringan yang sama bisa membaca dan mengubah isinya");
/// How long a site gets to answer with encryption before the user is asked.
const CLIMB_MS: u32 = 5000;
/// By how many MB the memory use has to change before the meter is drawn again, and by how many it is drawn at once.
const METER_STEP: (u64, u64) = (5, 100);
/// Sent by the update thread when it has news.
pub const WM_UPDATE: u32 = WM_APP + 4;
/// Sent by the extension thread when its download is finished.
pub const WM_EXT: u32 = WM_APP + 5;

/// Sent by the translation thread when its answer is ready.
pub const WM_TRANSLATE: u32 = WM_APP + 7;
/// Sent by a media probe when its answer is ready.
pub const WM_MEDIA: u32 = WM_APP + 8;
pub const WM_LB: u32 = WM_APP + 12;
pub const WM_SUGGEST: u32 = WM_APP + 13;
pub const WM_TORRENT: u32 = WM_APP + 14;

enum LbMsg {
    Resolved(u64, String, Result<Vec<crate::ytdlp::Format>, String>),
    InstallProgress(f32, String),
    Installed(Result<String, String>),
    Updated(String),
    Thumb(String, Option<Vec<u8>>),
}
/// The user clicked or closed a website's notification.
pub const WM_NOTE: u32 = WM_APP + 9;
/// Tab, the playlist that was read, and what it holds.
type MediaReply = (u64, String, Vec<crate::media::MediaItem>);
type Painted = (String, i32, i32, Vec<u32>);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cmd {
    NewTab, CloseTab, Reopen, NextTab, PrevTab, TabN(usize), FocusUrl, Reload, Back, Forward, Home,
    Star, History, Bookmarks, Downloads, Settings, Memory, Private, ToggleBar, Fullscreen, Print, SavePage,
    ZoomIn, ZoomOut, ZoomReset, Quit, Burn, Unfull,
    Pip, SideTabs, Extensions, Reader, Translate, Media,
    #[cfg(target_os = "linux")]
    Find,
}

pub enum ExtEv {
    /// The user agreed to install the extension that was prepared.
    Install(String),
    /// The user agreed to what its new version asks for in addition.
    Accept(String),
    /// The engine finished loading it, or refused it.
    Added(String, windows::core::Result<bool>),
    /// An extension from a developer folder finished reloading.
    Reloaded(String, windows::core::Result<()>),
    Remove(String),
    Gone(String),
    Open(String),
    /// Pin an extension icon to the toolbar, or unpin it.
    Pin(String),
    /// Turn an extension on or off.
    Switch(String),
    /// Restart the web engine so that the tab audio permission takes effect.
    Restart,
    /// Ask for confirmation before removing an extension.
    Confirm(String),
    /// Its small window lost focus.
    Blur(isize),
    Size(i32, i32),
}

pub enum Ev {
    Arc(ui::arc::Action),
    UseArcStyle,
    TabLayout(bool),
    EnvReady(windows::core::Result<Env>),
    ViewReady(u64, windows::core::Result<engine::Ctl>),
    EngineDied,
    Title(u64, String),
    Source(u64, String, bool),
    Loading(u64),
    /// Finished loading: whether it worked, and the engine's error code.
    Loaded(u64, bool, i32),
    Nav(u64, bool, bool),
    /// Open this address with encryption instead of the one the page was about to open.
    Climb(u64, String),
    /// Time to look at the tabs that try it.
    Climbing,
    /// This address has no encryption: ask the user.
    Plain(u64, String),
    /// Open this address in the tab without encryption, as the user wants.
    Bare(u64, String),
    Favicon(u64, Option<Image>, Vec<u8>),
    Audio(u64, bool),
    Download(u64, i32),
    PageFullscreen(u64, bool),
    OpenTab(u64, String),
    /// Open a link in a new tab without switching to it.
    OpenBack(u64, String),
    /// Search for the text selected on the page.
    Search(u64, String),
    /// Translate the text selected on the page; the answer shows at this point of the page.
    TrText(u64, String, POINT),
    /// An input method is about to take back typed letters.
    UrlRetype,
    SearchEdit(usize),
    Readable(u64, bool),
    /// This tab's startup scripts are registered, so its first page may open.
    First(u64),
    /// Ctrl+Enter in the address box.
    UrlCom,
    MarkRename(usize),
    CloseTab(u64),
    /// Bring this tab to the front.
    Front(u64),
    ForceClose(u64),
    CloseOthers(u64),
    /// Right-click on a page, the choice of an entry, and an entry that opens more of them.
    PageMenu(u64, engine::PageMenu),
    PagePick(Rc<engine::PageAsk>, i32),
    PageMore(engine::PageMenu),
    /// A website asks to show notifications, the user allows it (or takes that back), one arrives, and the user
    /// clicks or closes it.
    NoteAsk(u64, engine::NoteAsk, String, bool),
    NoteAllow(engine::NoteAsk, String),
    NoteForget(String),
    /// What the site in this tab may use: camera, microphone, and location. And: take one of them back.
    Site(u64, Vec<May>),
    Revoke(u64, usize),
    /// Which process shows which page is known now.
    Traced,
    /// Open the notification settings of Windows.
    WinNotes,
    Note(crate::note::Message),
    NoteAnswer(usize, bool),
    /// A DevTools window appeared, or the colors changed.
    Inspector,
    /// Close the tabs before (`false`) or after (`true`) this one.
    CloseSide(u64, bool),
    Duplicate(u64),
    Mute(u64),
    Pin(u64),
    Group(u64, u8),
    GroupMenu(u64),
    NewGroup(u64),
    Recolor(u8, u8),
    RenameGroup(u8),
    Collapse(u8),
    /// Open the user profile submenu.
    ProfileMenu,
    /// Move (relaunch) to a named profile; "default" is the main one.
    SwitchProfile(String),
    /// Dialog for creating a new profile.
    NewProfile,
    DelBookmark(usize),
    OpenMark(String),
    OpenNew(String),
    /// Open the Bookmarks page at this folder.
    MarkDir(String),
    MoveMenu(usize),
    MoveMark(usize, String),
    FolderNew(usize),
    FolderRename(usize),
    FolderOpen(String),
    /// Move everything out of a folder.
    FolderFree(String),
    FolderAsk(String),
    FolderDel(String),
    DelHistory(usize),
    Wallpaper(String),
    PickedImage(PathBuf),
    ClearHistory,
    ClearData,
    Cmd(Cmd),
    Go(String),
    Size(bool),
    Moved,
    Dpi(u32),
    Focus,
    Save,
    Tick,
    SceneReady,
    MouseDown(i32, i32, u8),
    MouseUp(i32, i32),
    MouseMove(i32, i32, bool),
    MouseLeave,
    WheelAt(i32, i32, i32),
    ArcRenameCommit,
    ArcRenameCancel,
    ArcRenameTyping,
    UrlTyped,
    UrlEnter,
    UrlEsc,
    UrlArrow(i32),
    UrlFocus,
    UrlBlur,
    SuggestMsg,
    /// The bookmark search box changed, or gained or lost the focus.
    Seek,
    SeekFocus,
    SeekOpen,
    SeekClear,
    /// Scroll one of Gennium's own pages with this key.
    Scroll(u16),
    SuggestClick(i32),
    Anim,
    Theme,
    /// Put every other tab to sleep now.
    Douse,
    /// Open settings at a given section.
    Section(usize),
    /// Refill the time of a Meteor tab.
    Refuel(u64),
    PickImage,
    ForceQuit,
    PopMove(i32, i32),
    PopClick(i32, i32),
    DialogClick(i32, i32),
    EnginePickerClick(usize),
    EnginePickerWheel(i32),
    EnginePickerHover(Option<usize>),
    DialogClose,
    PopKey(u16),
    PopBlur,
    DlNew(u64, engine::DlOp),
    /// A download that waits for the user to choose where to save it.
    DlAsk(engine::DlAsk),
    /// The zoom of a page changed without Gennium's buttons.
    Zoomed(u64),
    DlTick,
    TorrentPick,
    TorrentClipboard,
    TorrentAddPath(PathBuf),
    TorrentAddMagnet(String),
    TorrentLink(String),
    /// The side tab bar should widen or shrink.
    SideTick,
    /// The mouse's "back" side button was pressed over a web page, at this point.
    WebBack(i32, i32),
    Update,
    /// The first page has content: the background returns to the web's default white.
    Dom(u64),
    /// Check whether the cursor touches the top edge in full screen.
    Peek,
    Key(u16),
    /// Picture-in-picture result: turned on, or turned off. Both false means it failed.
    Pip(u64, bool, bool),
    /// Import bookmarks from another browser's file.
    Import(PathBuf),
    /// Read passwords from an exported file, then add them once the user agrees.
    PassFile(PathBuf),
    PassGo(Vec<crate::passwords::Login>),
    /// Choose a bookmark file to import, and save the bookmarks to a file.
    ImportFile,
    ExportMarks(PathBuf),
    /// Everything for another computer: save it, read it, and take it over once the user agrees.
    DataOut(PathBuf),
    DataIn(PathBuf),
    DataGo(Box<moving::Moved>),
    Ext(ExtEv),
    ExtMsg,
    /// A `.crx` package was caught among the downloads: install it as an extension.
    InstallCrx(String),
    /// Open the dialog for choosing a `.crx` file on the computer.
    LoadCrx,
    /// Choose the folder of an extension under development.
    LoadFolder,
    FolderPicked(PathBuf),
    DownloadDir(PathBuf),
    /// Action chosen from the downloads history clear menu: list, files, or folder.
    DlClear(u8),
    /// Right-click in the address box, and the choices there.
    EditMenu,
    EditDo(u32),
    /// Show or hide one toolbar button.
    Tool(u8),
    /// Show or hide one part of the start page.
    HomePart(u8),
    /// This site may or may not be put to sleep.
    Awake(String),
    PasteGo,
    /// A request or message from the translation script on a page, and the answer to it.
    TrReq(u64, String),
    TrMsg,
    TrPage,
    TrRestore,
    TrQuick,
    TrLang(String),
    /// A `.crx` file was chosen: read and install it.
    CrxPicked(PathBuf),
    /// The network delivered a video, a sound, or a playlist to this tab.
    MediaFound(u64, crate::media::MediaItem),
    /// The page's answer to `ask_media`.
    MediaPage(u64, serde_json::Value),
    /// Read this playlist, with the cookies for its address.
    MediaProbe(u64, crate::media::MediaItem, String),
    MediaMsg,
    MediaDl(crate::media::MediaItem),
    /// Start the download: cookies, and whether it may be listed on disk.
    MediaGo(crate::media::MediaItem, String, bool),
    /// The same, into a folder the user just chose.
    MediaTo(crate::media::MediaItem, String, bool, PathBuf),
    YtResolve(String),
    LbMsg,
    ToolsInstall,
}

/// Memory of one process: Gennium itself, or one of the web engine. `pages`: what it shows, as `View::place` numbers it.
pub struct Share {
    pub bytes: u64,
    pub pages: Vec<u64>,
}

/// Whether a site may use something: it has to ask, it may, it may not, or it is using it now.
#[derive(Clone, Copy, PartialEq)]
pub enum May {
    Ask,
    #[cfg_attr(not(windows), allow(dead_code))]
    Yes,
    #[cfg_attr(not(windows), allow(dead_code))]
    No,
    #[cfg_attr(windows, allow(dead_code))]
    Live,
}

/// The tabs of one site on the memory page. An empty address: what all tabs share.
struct Site {
    url: String,
    tabs: usize,
    asleep: usize,
    /// The first of its tabs, and whether one of them has to stay awake.
    id: u64,
    always: bool,
    bytes: u64,
}

/// A file the user is asked to place.
pub enum Save {
    File(engine::DlAsk),
    /// From the media menu, with its cookies and whether it may be listed on disk.
    Media(crate::media::MediaItem, String, bool),
}

/// What the running engine was started with: the extension that may capture audio, no disk cache, no graphics card.
#[derive(Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct EngineSet(String, bool, #[serde(default)] bool);

pub enum Modal {
    MainMenu,
    TabMenu(u64, bool),
    /// The page's right-click menu, for this tab. 0: the contents of one of its entries.
    PageMenu(u64, engine::PageMenu),
    GroupMenu(u64),
    ProfileMenu,
    MarkMenu(usize),
    /// Folder contents, folder options, and the choice of a destination folder.
    FolderList(usize),
    FolderMenu(usize),
    MoveMenu(usize),
    /// Bookmarks that do not fit on the bar, starting at this index.
    MoreMarks(usize),
    AskFolder(String),
    AskNotes(engine::NoteAsk, String),
    NotesOff,
    WallMenu,
    ImportMenu,
    ImportFile,
    ImportPass,
    AskPass(Vec<crate::passwords::Login>, usize),
    ExportMarks,
    ExportData,
    ImportData,
    AskData(Box<moving::Moved>),
    AskEngineRestart,
    RowMenu(usize),
    ExtMenu,
    TranslateMenu,
    MediaMenu,
    /// Right-click menu of one extension icon on the toolbar.
    ExtOne(usize),
    AskExt(String, crate::crx::Info),
    /// The details of an extension in the store.
    Shop(String),
    /// The new version of an extension wants more: its id, name, version, and what it wants.
    AskExtMore(String, String, String, Vec<String>),
    /// The new version of an extension still waits: its id, name, version, and until when.
    AskExtNow(String, String, String, String),
    AskExtRestart(String),
    AskExtGone(String),
    Meter,
    Carbon,
    /// The panel behind the lock: how safe this tab's site is, and what it may use.
    Site(u64, Vec<May>),
    PickImage,
    LoadCrx,
    LoadFolder,
    DownloadDir,
    AskYtTools(String),
    SaveAs(Save),
    LoadMenu,
    ToolMenu,
    HomeMenu,
    EditMenu,
    Msg(String),
    ConfirmClose(u64),
    ConfirmQuit,
    ConfirmClearHistory,
    ConfirmClearData,
    DownloadsClearMenu,
    TorrentAddMenu,
    TorrentFile,
    TabLayoutMenu,
    Private,
    Destroy,
}

/// Control number of the bookmark search box.
pub const SEEK_ID: i32 = 2;
pub const ARC_NAME_ID: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Hit {
    Arc(ui::arc::Action),
    Tab(u64), TabClose(u64), TabAudio(u64), NewTab, Side, Back, Forward, Reload, Home, Star, Reader, Translate, Media, Menu, Omni, Lock, Tool(u8),
    Mark(usize), Folder(usize), MoreMarks(usize), Wall, Row(usize), RowDel(usize), ClearHistory, AddMark, Seek, SeekClear, Bar,
    Close, Max, Min, Meter, Carbon, Burn, Shield, Nav(usize), Set(u8, u8), Group(u8),
    Downloads, PickDns, Bare, Upgrade, NoNews, Dl(usize, u8), DlHistoryDelete(usize), DlHistoryRemove(usize), DlHistoryDeleteFile(usize), TorrentAdd, Ext(usize, u8), Shop(usize), Intro(u8),
    DownloadsTab(u8), DownloadsCategory(u8), DownloadsView(bool), DownloadsClearSelect,
    DownloadsCaptureToggle, DownloadsScan, DownloadsBulk, DownloadsClear,
    DownloadsChoosePath, DownloadsHistory(bool), DownloadsResize, CaptureSelect(usize), CaptureDownload(usize),
    YtSelect(usize), YtFetch, YtDownload(usize),
}

#[derive(Clone, Copy, PartialEq)]
enum Page { Web, Home, History, Bookmarks, Settings, Memory, Downloads, Extensions, Store }

impl Page {
    const INTERNAL: [(Page, &'static str, &'static str); 8] = [
        (Page::Home, own!("home"), "Tab baru"),
        (Page::History, own!("history"), "Riwayat"),
        (Page::Bookmarks, own!("bookmarks"), "Bookmark"),
        (Page::Settings, own!("settings"), "Pengaturan"),
        (Page::Memory, own!("memory"), "Pemakaian memori"),
        (Page::Downloads, own!("downloads"), "Unduhan"),
        (Page::Extensions, own!("extensions"), "Ekstensi"),
        (Page::Store, own!("store"), "Toko"),
    ];
    fn from_url(u: &str) -> Page {
        let u = u.trim_end_matches('/').to_ascii_lowercase();
        // Old names from pre-release versions, so that saved tabs still open.
        let u = match u.strip_prefix(look::SCHEME) {
            Some("riwayat") => own!("history"),
            Some("bookmark") => own!("bookmarks"),
            Some("pengaturan") => own!("settings"),
            Some("memori") => own!("memory"),
            Some("unduhan") => own!("downloads"),
            _ => u.as_str(),
        };
        match Self::INTERNAL.iter().find(|p| p.1 == u).map_or(Page::Home, |p| p.0) {
            // WebKitGTK cannot run extensions yet; that page says so.
            Page::Store if cfg!(target_os = "linux") => Page::Extensions,
            p => p,
        }
    }
    fn info(self) -> Option<&'static (Page, &'static str, &'static str)> {
        Self::INTERNAL.iter().find(|p| p.0 == self)
    }
}

fn suggest_template(base: &str) -> Option<&'static str> {
    let host = store::host_of(base).to_ascii_lowercase();
    if host.contains("search.brave.com") { Some("https://search.brave.com/api/suggest?q=%s") }
    else if host.contains("duckduckgo.com") { Some("https://ac.duckduckgo.com/ac/?q=%s&type=list") }
    else if host.contains("google.") { Some("https://suggestqueries.google.com/complete/search?client=firefox&q=%s") }
    else if host.contains("bing.com") { Some("https://www.bing.com/osjson.aspx?query=%s") }
    else if host.contains("ecosia.org") { Some("https://ac.ecosia.org/autocomplete?q=%s&type=list") }
    else if host.contains("kagi.com") { Some("https://kagi.com/api/autosuggest?q=%s") }
    else if host.contains("startpage.com") { Some("https://www.startpage.com/osuggestions?q=%s") }
    else if host.contains("qwant.com") { Some("https://api.qwant.com/api/suggest/?q=%s&client=opensearch") }
    else { None }
}

fn parse_search_suggestions(raw: &[u8]) -> Vec<String> {
    fn collect(v: &serde_json::Value, out: &mut Vec<String>, depth: u8) {
        if depth > 5 || out.len() >= 12 { return; }
        match v {
            serde_json::Value::String(s) if !s.trim().is_empty() => out.push(s.trim().to_string()),
            serde_json::Value::Array(a) => {
                // OpenSearch, Google, Bing, Brave, and Ecosia put suggestion strings in element two.
                if a.len() > 1 && a[1].is_array() { collect(&a[1], out, depth + 1); }
                else { for item in a { collect(item, out, depth + 1); if out.len() >= 12 { break; } } }
            }
            serde_json::Value::Object(o) => {
                for key in ["phrase", "text", "query", "value", "name"] {
                    if let Some(s) = o.get(key).and_then(serde_json::Value::as_str).filter(|s| !s.trim().is_empty()) {
                        out.push(s.trim().to_string());
                        return;
                    }
                }
                for key in ["suggestions", "results", "items", "data"] {
                    if let Some(items) = o.get(key) { collect(items, out, depth + 1); }
                    if out.len() >= 12 { break; }
                }
            }
            _ => {}
        }
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(raw) else { return Vec::new() };
    let mut out = Vec::new();
    collect(&value, &mut out, 0);
    let mut unique = Vec::new();
    for text in out {
        if !unique.iter().any(|old: &String| old.eq_ignore_ascii_case(&text)) {
            unique.push(text);
            if unique.len() == 7 { break; }
        }
    }
    unique
}

struct Tab {
    id: u64,
    /// Address of an extension's new tab page. Not shown in the address box.
    blank: String,
    /// The tab that opened this one in the background.
    opener: u64,
    /// The page is suitable for Reader Mode.
    readable: bool,
    media: Vec<crate::media::MediaItem>,
    /// Answers still expected before the media menu opens.
    media_wait: u32,
    page: Page,
    url: String,
    title: String,
    icon: Option<Rc<Image>>,
    view: Option<View>,
    creating: bool,
    shown: bool,
    /// The page could not be opened: title and explanation.
    err: Option<(&'static str, &'static str)>,
    loading: bool,
    back: bool,
    fwd: bool,
    audio: bool,
    muted: bool,
    downloads: i32,
    seen: Instant,
    /// Its video is showing in a small window, so this tab is not put to sleep.
    pip: bool,
    /// Meteor tab: when this tab burns out.
    burn: Option<Instant>,
    /// Pinned tab: shown compactly on the left and never put to sleep.
    pinned: bool,
    /// Color group, 0 = no group, 1..=6 = color.
    group: u8,
    /// The page is showing a translation, or is still being translated.
    translated: bool,
    translating: bool,
    /// The address with encryption is being tried since then; see `climb.rs`.
    climbing: Option<Instant>,
    /// The site has no encryption, and the user has not agreed to go without.
    plain: bool,
    /// The user asked for a translation on this page. On Windows any page can send what the translator sends.
    tr_asked: bool,
    /// Ticks left until the memory left over from loading the page is cleaned up; 0 = none.
    tidy: u8,
    /// A new page has just appeared, so a zoom change comes from the engine and not from the user.
    zoom_due: bool,
    tidied: Option<Instant>,
    /// The page was dropped from memory: its address, and what brings it back as it was.
    #[cfg(not(windows))]
    kept: Option<(String, engine::Kept)>,
    /// Drop it as soon as it sleeps, because the user asked for memory.
    #[cfg(not(windows))]
    going: bool,
}

impl Tab {
    fn forget_media(&mut self) {
        self.media = Vec::new();
        self.media_wait = 0;
    }
    /// Drop the page from memory; it is loaded again when the tab is opened. False: it stays.
    #[cfg(windows)]
    fn let_go(&mut self) -> bool {
        self.view = None;
        self.back = false;
        self.fwd = false;
        true
    }
    #[cfg(not(windows))]
    fn let_go(&mut self) -> bool {
        let Some(v) = self.view.take_if(|v| v.suspended && !v.typed()) else { return false };
        self.kept = v.keep().map(|k| (self.url.clone(), k));
        self.going = false;
        if self.kept.is_none() {
            self.back = false;
            self.fwd = false;
        }
        true
    }
    /// Asleep, or not loaded yet.
    fn sleeps(&self) -> bool {
        self.page == Page::Web && self.view.as_ref().is_none_or(|v| v.suspended) && !self.creating
    }
    /// `awake`: sites that must not be put to sleep.
    fn can_sleep(&self, awake: &[String]) -> bool {
        !store::on_site(awake, &self.url) && !self.shown && !self.pinned && !self.audio && !self.pip && !self.loading && self.downloads == 0 && self.view.as_ref().is_some_and(|v| !v.suspended)
    }
    fn address(&self) -> &str {
        match self.page.info() {
            Some((Page::Home, ..)) => "",
            Some(p) => p.1,
            None if self.url == "about:blank" => "",
            None if !self.blank.is_empty() && self.url.starts_with(&self.blank) => "",
            None => &self.url,
        }
    }
    fn label(&self) -> &str {
        match self.page.info() {
            Some(p) => tr(p.2),
            None if self.title.is_empty() => &self.url,
            None => &self.title,
        }
    }
}

#[derive(Clone, Copy)]
struct Colors { bar: u32, field: u32, text: u32, dim: u32, hover: u32, page: u32 }

/// Colors of the bar, cards, and background for one theme: a neutral base mixed with the theme's own color. Light
/// mode is deliberately soft gray instead of white, so that it does not glare.
fn colors(theme: usize, dark: bool, black: bool) -> Colors {
    if let Some([bar, field, text, dim, hover, page]) = look::base(theme, dark, black) {
        return Colors { bar, field, text, dim, hover, page };
    }
    let tint = ui::THEMES[theme.min(ui::THEMES.len() - 1)].3;
    let m = |base: u32, t: f32| ui::lerp(base, tint, t);
    if black {
        // Pure black: OLED pixels are really off.
        Colors { bar: 0, field: m(0x121115, 0.10), text: 0xebe8f0, dim: m(0xb4b1ba, 0.12), hover: m(0x2a292f, 0.22), page: 0 }
    } else if dark {
        Colors { bar: m(0x141318, 0.08), field: m(0x232228, 0.13), text: 0xebe8f0, dim: m(0xb4b1ba, 0.12), hover: m(0x323138, 0.22), page: m(0x0f0e12, 0.045) }
    } else {
        Colors { bar: m(0xd3d1d7, 0.10), field: m(0xecebee, 0.05), text: 0x2f2b36, dim: m(0x48444f, 0.12), hover: m(0xc3c1c9, 0.18), page: m(0xdddbe0, 0.07) }
    }
}
/// Height of the notification card below the toolbar.
const NOTICE: i32 = 66;
/// Shared corner radius for the new-tab popup window and its painted outline.
pub(super) const NEWTAB_RADIUS: i32 = 32;
pub(super) const NEWTAB_INPUT_TOP: i32 = 12;
pub(super) const NEWTAB_INPUT_HEIGHT: i32 = 52;
pub(super) const NEWTAB_SIDE_INSET: i32 = 20;
pub(super) const NEWTAB_LIST_TOP: i32 = 67;
pub(super) const NEWTAB_ROW_HEIGHT: i32 = 48;
pub(super) const NEWTAB_FOOTER_HEIGHT: i32 = 54;
pub(super) const NEWTAB_ENGINE_ROW_HEIGHT: i32 = 32;
const NEWTAB_ENGINE_VISIBLE: usize = 8;
const NEWTAB_ENGINE_POPUP_WIDTH: i32 = 260;
const NEWTAB_ENGINE_POPUP_PAD: i32 = 6;

struct Fonts { ui: Font, semi: Font, title: Font, hello: Font, big: Font, bold: Font, small: Font, icon: Font, clock: Font, head: Font, tiny: Font }

impl Fonts {
    fn new(d: i32) -> Self {
        let s = |v: i32| v * d / 96;
        Self {
            ui: Font::new(s(13), 400, false),
            semi: Font::new(s(13), 400, false),
            title: Font::new(s(18), 400, false),
            hello: Font::new(s(42), 300, false),
            big: Font::new(s(30), 400, true),
            bold: Font::new(s(14), 400, false),
            small: Font::new(s(12), 400, false),
            icon: Font::new(s(14), 400, true),
            clock: Font::new(s(88), 300, false),
            tiny: Font::new(s(10), 400, true),
            head: Font::new(s(26), 350, false),
        }
    }
}

/// What GetWindowLongPtrW gives, which has 32 bits on a 32-bit Windows.
#[cfg(target_pointer_width = "32")]
pub type Long = i32;
#[cfg(not(target_pointer_width = "32"))]
pub type Long = isize;

pub struct App {
    arc: ui::arc::State,
    hwnd: HWND,
    pub edit: HWND,
    dialog_edit: HWND,
    popup: HWND,
    dir: PathBuf,
    private: bool,
    set: Settings,
    marks: Vec<Bookmark>,
    /// The folder open on the Bookmarks page; empty at the top level.
    mark_dir: String,
    /// Search box of the bookmark page, and the text in it.
    seek_box: HWND,
    arc_name_edit: HWND,
    seek: String,
    /// The page the search words belong to.
    seek_page: Page,
    /// Where the scroll bar was picked up: the cursor and the scroll position at that moment.
    bar_from: (i32, i32),
    /// The bookmark being moved, or whose folder is being renamed, through a dialog.
    mark_for: usize,
    /// The settings row drawn last: its bottom edge and its color. A row that starts right there joins its card.
    last_row: std::cell::Cell<(i32, u32)>,
    /// Settings rows are drawn on the page itself, without cards.
    flat: std::cell::Cell<bool>,
    /// Settings show every wallpaper instead of three.
    walls_all: bool,
    history: Vec<Visit>,
    history_dirty: bool,
    saved_session: String,
    save_warned: bool,
    env: Option<Env>,
    env_creating: bool,
    last_death: Option<Instant>,
    tabs: Vec<Tab>,
    active: usize,
    next_id: u64,
    closed: Vec<(String, String)>,
    /// Site logos by host, read from disk when first drawn; see `logo`. `None`: this site has no saved logo.
    icons: std::cell::RefCell<HashMap<String, Option<Rc<Image>>>>,
    /// Hosts whose logo has been requested since Gennium was opened.
    icons_asked: std::collections::HashSet<String>,
    /// Latest favicon PNG bytes per host, saved when the site is bookmarked.
    fav_bytes: HashMap<String, Vec<u8>>,
    /// List of tab groups (index = group id - 1).
    groups: Vec<store::Group>,
    modals: Vec<Modal>,
    /// The screen's DPI with the chosen interface size applied; everything Gennium draws uses this one.
    dpi: i32,
    screen_dpi: i32,
    fonts: Fonts,
    pub dark: bool,
    edit_brush: HBRUSH,
    hits: Vec<(RECT, Hit)>,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    /// What is being pressed, and whether it has been dragged: releasing it is then no longer a click.
    held: RECT,
    dragged: bool,
    /// The address was just copied; the check mark goes away on the next click.
    pub(super) copied: bool,
    tab_w: i32,
    scroll: i32,
    typed: bool,
    shown_url: (u64, String),
    sugg: Vec<Bookmark>,
    /// The centered address dialog opened by Ctrl+T, with an optional copied link.
    newtab_dialog: bool,
    newtab_clip: Option<String>,
    newtab_visits: Vec<Bookmark>,
    engine_popup: HWND,
    engine_picker_open: bool,
    engine_picker_scroll: usize,
    engine_picker_sel: Option<usize>,
    engine_picker_hover: Option<usize>,
    suggest_request: u64,
    suggest_generation: std::sync::Arc<std::sync::atomic::AtomicU64>,
    /// The last text typed in the address box, without the part Gennium added.
    last_typed: String,
    /// The completed text in the address box, and the address it opens.
    fill: Option<(String, String)>,
    /// Which of the user's own search engines the dialog is about; none for a new one.
    search_for: Option<usize>,
    sugg_sel: i32,
    minimized: bool,
    page_full: bool,
    user_full: bool,
    windowed: Option<(Long, WINDOWPLACEMENT)>,
    wall: Option<(String, Surface)>,
    /// The sky on top of the page that is open.
    sky: std::cell::RefCell<Option<(crate::orbs::Sky, Surface)>>,
    painting: Option<std::sync::mpsc::Receiver<Painted>>,
    mem: Vec<Share>,
    minute: u16,
    content: RECT,
    menu: HWND,
    menu_sub: HWND,
    pop: Option<ui::Pop>,
    pop_closed: Option<(u8, Instant)>,
    /// Where on the screen the next menu opens, when that is not at the mouse.
    menu_at: Option<POINT>,
    /// Sites that asked to show notifications since Gennium was opened.
    note_asked: Vec<String>,
    anim: HashMap<Hit, f32>,
    /// Switch positions 0..1: ad blocking, bookmarks bar, tab restore, Living Sky.
    tog: [f32; ui::TOGGLES],
    /// The cursor is over the compact side tabs, and whether that bar is currently widened.
    side_hot: bool,
    side_open: bool,
    side_scroll: i32,
    /// Width of the "Install in Gennium" button in the address box.
    offer_w: i32,
    /// The tab last made sure to be visible in the side bar.
    side_seen: u64,
    place: Option<Place>,
    is_default: bool,
    spin: f32,
    /// Interval of the running animation timer; 0 = off.
    anim_ms: u32,
    section: usize,
    scroll_max: i32,
    thumbs: Vec<Surface>,
    own_thumb: Option<(String, Surface)>,
    /// Memory before dousing, MB saved (once measured), and start time.
    doused: Option<(u64, Option<u64>, Instant)>,
    /// What was loaded per day, for the carbon footprint.
    carbon: carbon::Log,
    carbon_saved: Instant,
    /// What the two meters in the toolbar say, the size of the interface, and how wide that makes them.
    meters: ((String, String, i32, u32), (i32, i32)),
    /// How strongly the planet of the first wallpaper glows, 0 to 4.
    glow_at: i32,
    /// Memory use in MB when the meter was last drawn because of it, and at the last look.
    meter_at: (u64, u64),
    /// The bar is shown temporarily in full screen because the cursor touched the top edge.
    peek: bool,
    timers: (bool, bool),
    dls: Vec<dl::Dl>,
    torrents: crate::torrent::Client,
    downloads_sidebar: bool,
    downloads_tab: u8,
    yt_request: u64,
    yt_url: String,
    yt_status: String,
    yt_notice: Option<String>,
    yt_installing: bool,
    yt_install_progress: Option<(f32, String)>,
    yt_formats: Vec<crate::ytdlp::Format>,
    downloads_category: [u8; 2],
    downloads_grid: [bool; 2],
    downloads_history: bool,
    downloads_scroll: usize,
    capture_enabled: [bool; 4],
    capture_selected: HashSet<String>,
    yt_selected: HashSet<String>,
    media_silent: HashSet<u64>,
    capture_status: String,
    intro: Option<intro::Intro>,
    /// The new version on offer, and whether its installer is being downloaded.
    news: Option<update::News>,
    fetching: bool,
    /// Gennium can install it by itself. If not, the button leads to the page of the release.
    renews: bool,
    upd: Option<std::sync::mpsc::Receiver<update::Msg>>,
    asked: Option<Instant>,
    /// Passwords waiting for the engine to be off.
    pass_in: Option<Vec<crate::passwords::Login>>,
    /// Zoom chosen for each site; sites at 100% are not listed.
    zooms: std::collections::BTreeMap<String, f64>,
    exts: Vec<ext::Ext>,
    ext_pop: Option<ext::ExtPop>,
    /// The extension allowed to capture tab audio in the running engine.
    pub(super) grab: String,
    /// The running engine does not store its web cache on disk.
    pub(super) lean: bool,
    /// The running engine does not use the graphics card.
    pub(super) soft: bool,
    /// Extensions being downloaded.
    ext_busy: Option<String>,
    /// The extension list has been matched with the running engine.
    ext_synced: bool,
    /// The ad blocker package is being unpacked; the answer tells whether its content is new.
    blocker: Option<std::thread::JoinHandle<Option<bool>>>,
    /// When extensions were last looked after, and whether the network was asked as well.
    ext_asked: Option<(Instant, bool)>,
    /// See `App::shop`.
    shop: std::cell::OnceCell<Rc<crate::shop::Catalog>>,
    ext_tx: std::sync::mpsc::Sender<crate::crx::Msg>,
    ext_rx: std::sync::mpsc::Receiver<crate::crx::Msg>,
    tr_tx: std::sync::mpsc::Sender<(u64, String)>,
    tr_rx: std::sync::mpsc::Receiver<(u64, String)>,
    media_tx: std::sync::mpsc::Sender<MediaReply>,
    media_rx: std::sync::mpsc::Receiver<MediaReply>,
    lb_tx: std::sync::mpsc::Sender<LbMsg>,
    lb_rx: std::sync::mpsc::Receiver<LbMsg>,
    media_thumbs: HashMap<String, Option<Image>>,
    suggest_tx: std::sync::mpsc::Sender<(u64, Vec<String>)>,
    suggest_rx: std::sync::mpsc::Receiver<(u64, Vec<String>)>,
}

pub fn post(ev: Ev) {
    QUEUE.with_borrow_mut(|q| q.push_back(ev));
    let _ = unsafe { PostMessageW(Some(MAIN.get()), WM_DRAIN, WPARAM(0), LPARAM(0)) };
}

pub fn post_mouse_move(x: i32, y: i32, left: bool) {
    let inserted = QUEUE.with_borrow_mut(|q| {
        if let Some(Ev::MouseMove(px, py, pleft)) = q.back_mut() {
            *px = x;
            *py = y;
            *pleft = left;
            false
        } else {
            q.push_back(Ev::MouseMove(x, y, left));
            true
        }
    });
    if inserted {
        let _ = unsafe { PostMessageW(Some(MAIN.get()), WM_DRAIN, WPARAM(0), LPARAM(0)) };
    }
}

pub fn dispatch_if_idle(ev: Ev) {
    let idle = APP.with(|slot| match slot.try_borrow_mut() {
        Ok(app) => {
            drop(app);
            true
        }
        Err(_) => false,
    });
    if idle {
        dispatch(ev);
    } else {
        match ev {
            Ev::MouseMove(x, y, left) => post_mouse_move(x, y, left),
            ev => post(ev),
        }
    }
}

/// DPI for the interface. The size is kept for `min_dpi`.
fn scaled(dpi: i32, percent: u32) -> i32 {
    let p = percent.clamp(90, 150) as i32;
    PERCENT.set(p);
    dpi * p / 100
}

/// DPI for the smallest window: a larger interface needs more room.
pub fn min_dpi(dpi: i32) -> i32 {
    dpi * PERCENT.get().max(100) / 100
}

pub fn dispatch(ev: Ev) {
    QUEUE.with_borrow_mut(|q| q.push_back(ev));
    drain();
}

pub fn drain() {
    loop {
        let modals = APP.with(|a| {
            let Ok(mut a) = a.try_borrow_mut() else { return None };
            let app = a.as_mut()?;
            let ev = QUEUE.with_borrow_mut(|q| q.pop_front())?;
            app.handle(ev);
            // While quitting, messages appear as Windows dialogs because the window is about to close.
            if !app.modals.iter().any(|m| matches!(m, Modal::Destroy)) {
                app.flush_modals();
            }
            Some(std::mem::take(&mut app.modals))
        });
        let Some(modals) = modals else { return };
        for m in modals {
            run_modal(m);
        }
    }
}

pub fn key_to_cmd(vk: u16) -> Option<Cmd> {
    if VIRTUAL_KEY(vk) == VK_ESCAPE && FULL.get() {
        return Some(Cmd::Unfull);
    }
    keys::find(keys::held(vk))
}

impl App {
    pub fn new(hwnd: HWND, edit: HWND, dialog_edit: HWND, popup: HWND, engine_popup: HWND, menu: HWND, menu_sub: HWND, dir: PathBuf, private: bool, dpi: u32) -> Self {
        let mut set = ui::arc::profile_settings(&dir);
        set.sleep_secs = set.sleep_secs.clamp(5, 3600);
        set.burn_min = set.burn_min.clamp(1, 240);
        set.engine = set.engine.min(ENGINES.len() - 1);
        set.downloads_w = set.downloads_w.clamp(280, 640);
        engine::ADBLOCK.set(set.adblock);
        let home = dir.clone();
        let blocker = Some(std::thread::spawn(move || crate::blocker::prepare(&home)));
        engine::STILL.set(set.no_autoplay);
        crate::climb::ON.set(set.https_first);
        engine::WARN.set(set.warn_sites);
        engine::ASK.set(set.ask_dl);
        engine::TORRENT_LINKS.set(set.torrent_links);
        let marks = load(&dir, "bookmark.json").unwrap_or_else(|| {
            [("Wikipedia", "https://www.wikipedia.org/"), ("OpenStreetMap", "https://www.openstreetmap.org/"), ("Internet Archive", "https://archive.org/")]
                .map(|(t, u)| Bookmark { url: u.into(), title: t.into(), ..Default::default() })
                .to_vec()
        });
        let days = if private { vec![] } else { load(&dir, "karbon.json").unwrap_or_default() };
        let tog = ui::toggles(&set).map(|b| b as u8 as f32);
        let size = scaled(dpi as i32, set.scale);
        let (ext_tx, ext_rx) = std::sync::mpsc::channel();
        let (tr_tx, tr_rx) = std::sync::mpsc::channel();
        let (media_tx, media_rx) = std::sync::mpsc::channel();
        let (lb_tx, lb_rx) = std::sync::mpsc::channel();
        let (suggest_tx, suggest_rx) = std::sync::mpsc::channel();
        let torrents = crate::torrent::Client::new(hwnd, dir.clone(), private);
        let mut app = Self {
            hwnd, edit, dialog_edit, popup, private, set, marks,
            mark_dir: String::new(),
            seek_box: unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0), w!("EDIT"), None, WS_CHILD | WINDOW_STYLE(ES_AUTOHSCROLL as u32), 0, 0, 10, 10,
                    Some(hwnd), Some(HMENU(SEEK_ID as _)), Some(HINSTANCE(GetWindowLongPtrW(hwnd, GWLP_HINSTANCE) as _)), None,
                )
                .unwrap_or_default()
            },
            arc_name_edit: unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("EDIT"),
                    None,
                    WS_CHILD | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                    0,
                    0,
                    10,
                    10,
                    Some(hwnd),
                    Some(HMENU(ARC_NAME_ID as _)),
                    Some(HINSTANCE(GetWindowLongPtrW(hwnd, GWLP_HINSTANCE) as _)),
                    None,
                )
                .unwrap_or_default()
            },
            seek: String::new(),
            seek_page: Page::Bookmarks,
            bar_from: (0, 0),
            mark_for: 0,
            last_row: std::cell::Cell::new((i32::MIN, 0)),
            flat: std::cell::Cell::new(false),
            walls_all: false,
            history: if private { vec![] } else { load(&dir, "riwayat.json").unwrap_or_default() },
            pass_in: None,
            zooms: load(&dir, "zoom.json").unwrap_or_default(),
            dir,
            history_dirty: false,
            saved_session: String::new(),
            arc: Default::default(),
            save_warned: false,
            env: None,
            env_creating: false,
            last_death: None,
            tabs: vec![],
            active: 0,
            next_id: 1,
            closed: vec![],
            icons: Default::default(),
            icons_asked: Default::default(),
            fav_bytes: HashMap::new(),
            groups: Vec::new(),
            modals: vec![],
            dpi: size,
            screen_dpi: dpi as i32,
            fonts: Fonts::new(size),
            dark: true,
            edit_brush: HBRUSH::default(),
            hits: vec![],
            hover: None,
            pressed: None,
            held: RECT::default(),
            dragged: false,
            copied: false,
            tab_w: 1,
            scroll: 0,
            typed: false,
            shown_url: (0, "\0".into()),
            sugg: vec![],
            newtab_dialog: false,
            newtab_clip: None,
            newtab_visits: Vec::new(),
            engine_popup,
            engine_picker_open: false,
            engine_picker_scroll: 0,
            engine_picker_sel: None,
            engine_picker_hover: None,
            suggest_request: 0,
            suggest_generation: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
            last_typed: String::new(),
            fill: None,
            search_for: None,
            sugg_sel: -1,
            minimized: false,
            page_full: false,
            user_full: false,
            windowed: None,
            wall: None,
            sky: Default::default(),
            painting: None,
            mem: vec![],
            minute: 99,
            content: RECT::default(),
            menu,
            menu_sub,
            pop: None,
            pop_closed: None, menu_at: None, note_asked: Vec::new(),
            anim: HashMap::new(),
            tog,
            side_hot: false,
            side_open: false,
            side_scroll: 0,
            offer_w: 0,
            side_seen: 0,
            place: None,
            is_default: false,
            spin: 0.0,
            anim_ms: 0,
            section: ui::LOOK,
            scroll_max: 0,
            thumbs: vec![],
            own_thumb: None,
            doused: None,
            carbon: carbon::Log::new(days),
            carbon_saved: Instant::now(),
            meters: Default::default(),
            glow_at: 0,
            meter_at: (0, 0),
            peek: false,
            timers: (false, false),
            dls: vec![],
            torrents,
            downloads_sidebar: false,
            downloads_tab: 0,
            yt_request: 0,
            yt_url: String::new(),
            yt_status: String::new(),
            yt_notice: None,
            yt_installing: false,
            yt_install_progress: None,
            yt_formats: Vec::new(),
            downloads_category: [1, 1],
            downloads_grid: [false, false],
            downloads_history: false,
            downloads_scroll: 0,
            capture_enabled: [true; 4],
            capture_selected: HashSet::new(),
            yt_selected: HashSet::new(),
            media_silent: HashSet::new(),
            capture_status: String::new(),
            intro: None,
            news: None,
            fetching: false,
            renews: false,
            upd: None,
            asked: None,
            exts: vec![],
            ext_pop: None, grab: String::new(), lean: false, soft: false,
            ext_busy: None,
            ext_synced: false,
            blocker,
            ext_asked: None,
            shop: Default::default(),
            ext_tx,
            ext_rx,
            tr_tx,
            tr_rx,
            media_tx,
            media_rx,
            lb_tx,
            lb_rx,
            media_thumbs: HashMap::new(),
            suggest_tx,
            suggest_rx,
        };
        lang::set(app.set.lang);
        keys::set(&app.set.keys);
        engine::set_translate_cfg(&app.set.tr_lang, app.set.tr_quick);
        app.load_dls();
        app.load_exts();
        app.load_icons();
        let (tx, hwnd_raw) = (app.lb_tx.clone(), app.hwnd.0 as isize);
        std::thread::spawn(move || {
            if let Some(msg) = crate::ytdlp::check_and_auto_update() {
                let _ = tx.send(LbMsg::Updated(msg));
                let _ = unsafe { PostMessageW(Some(HWND(hwnd_raw as _)), WM_LB, WPARAM(0), LPARAM(0)) };
            }
        });
        app.mem = engine::memory_report(None);
        app.set_edit_font();
        app.apply_mode();
        app
    }

    pub fn start(&mut self, url: Option<String>) {
        let sess = if self.private || !(self.set.restore || self.set.arc.enabled) { None } else { load::<Session>(&self.dir, "sesi.json") };
        if let Some(s) = sess {
            let mut slots = HashMap::new();
            for (slot, t) in s.tabs.iter().enumerate() {
                if !self.set.restore && !t.pinned { continue; }
                let i = self.add_tab(&t.url, &t.title);
                slots.insert(slot as u64, self.tabs[i].id);
                self.tabs[i].pinned = t.pinned;
                self.tabs[i].group = t.group;
            }
            self.arc.restore(s.arc_nodes, &slots);
            self.groups = s.groups;
            if self.set.restore {
                self.active = s.active.min(self.tabs.len().saturating_sub(1));
            } else if url.is_none() && !self.tabs.is_empty() {
                // Keep Arc pins dormant when startup restoration is disabled.
                self.active = self.add_tab(own!("home"), "");
            }
        }
        if let Some(u) = url {
            self.add_tab(&store::resolve(&u, self.set.search_base()), "");
            self.active = self.tabs.len() - 1;
        }
        if self.tabs.is_empty() {
            let own = self.ext_newtab().filter(|_| self.set.welcomed);
            self.add_tab(own.as_deref().unwrap_or(own!("home")), "");
        }
        self.activate(self.active);
        if !self.private && !self.set.welcomed {
            self.intro_start();
        }
        self.sync();
        self.drive();
    }

    #[cfg(not(windows))]
    pub fn seek_box(&self) -> HWND {
        self.seek_box
    }
    #[cfg(windows)]
    pub fn arc_name_edit(&self) -> HWND {
        self.arc_name_edit
    }
    /// The web page in front, when there is one.
    #[cfg(not(windows))]
    pub fn open_web(&self) -> Option<engine::Shown> {
        let t = &self.tabs[self.active];
        t.view.as_ref().filter(|_| t.page == Page::Web).map(|v| v.web())
    }

    fn s(&self, v: i32) -> i32 {
        v * self.dpi / 96
    }
    fn col(&self) -> Colors {
        colors(self.set.accent, self.dark, self.black())
    }
    fn black(&self) -> bool {
        self.set.mode == 3
    }
    /// Apply the dark or light theme according to the settings or Windows.
    fn apply_mode(&mut self) {
        self.dark = match self.set.mode {
            1 | 3 => true,
            2 => false,
            _ => crate::system_dark(),
        };
        unsafe {
            let brush = CreateSolidBrush(cr(self.col().field));
            let old = std::mem::replace(&mut self.edit_brush, brush);
            EDIT_COLORS.set((cr(self.col().text), cr(self.col().field), self.edit_brush));
            let _ = DeleteObject(old.into());
            engine::LOOK.set((self.dark, self.col().page));
            let c = self.col();
            crate::inspeksi::colors(self.dark, c.bar, c.text);
            crate::inspeksi::panels(self.dark, [if self.dark { c.page } else { c.field }, c.bar, c.field, c.hover, c.text, c.dim, self.ac(), self.deep()]);
            post(Ev::Inspector);
            let night = self.dark && self.set.web_dark;
            let turned = engine::NIGHT.replace(night) != night;
            for v in self.tabs.iter().filter_map(|t| t.view.as_ref()) {
                v.scheme();
                if turned {
                    v.night();
                }
            }
            self.sync_translate_cfg();
            crate::frame_mode(self.hwnd, self.dark, self.col().bar);
            crate::menu_mode(self.dark);
            for e in [self.edit, self.dialog_edit, self.seek_box, self.arc_name_edit] {
                let _ = SetWindowTheme(e, if self.dark { w!("DarkMode_Explorer") } else { w!("Explorer") }, None);
                let _ = InvalidateRect(Some(e), None, true);
            }
            if self.newtab_dialog {
                let _ = InvalidateRect(Some(self.popup), None, false);
                if self.engine_picker_open { let _ = InvalidateRect(Some(self.engine_popup), None, false); }
            }
        }
    }
    /// Memory of all processes, in MB.
    fn mem_total(&self) -> u64 {
        self.mem.iter().map(|m| m.bytes).sum::<u64>() / 1_048_576
    }
    /// Memory use relative to the limit, 0 to 1.
    fn heat(&self) -> f32 {
        let limit = if self.set.mem_limit == 0 { 800 } else { self.set.mem_limit };
        (self.mem_total() as f32 / limit as f32).clamp(0.0, 1.0)
    }
    /// Add a site to the list that is never put to sleep.
    fn keep_awake(&mut self, text: &str) {
        if let Some(d) = store::site_of(text) {
            if !self.set.awake.contains(&d) && self.set.awake.len() < ui::AWAKE_MAX {
                self.set.awake.push(d);
            }
        }
    }
    fn sleepable(&self) -> usize {
        self.tabs.iter().filter(|t| t.can_sleep(&self.set.awake)).count()
    }
    /// What is on the tab bar at a point: 0 = not the tab bar, 1 = empty (for moving the window), 2 = the maximize
    /// button, 3 = another button.
    pub fn strip_at(&self, x: i32, y: i32) -> u8 {
        // In full screen the window is not moved or resized; every click belongs to the application.
        if self.full() || y >= self.s(if self.set.side_tabs { 48 } else { 40 }) - self.trim() {
            return 0;
        }
        if self.set.arc.enabled && self.intro.is_none() {
            return match self.find(x,y) {
                Some(Hit::Arc(ui::arc::Action::Background)) => 1,
                Some(_) => 3,
                None => 0,
            };
        }
        match self.find(x, y) {
            None => 1,
            Some(Hit::Max) => 2,
            Some(_) => 3,
        }
    }
    fn set_edit_font(&self) {
        unsafe {
            SendMessageW(self.edit, WM_SETFONT, Some(WPARAM(self.fonts.bold.0 .0 as usize)), Some(LPARAM(1)));
            SendMessageW(self.dialog_edit, WM_SETFONT, Some(WPARAM(self.fonts.bold.0 .0 as usize)), Some(LPARAM(1)));
            SendMessageW(self.seek_box, WM_SETFONT, Some(WPARAM(self.fonts.bold.0 .0 as usize)), Some(LPARAM(1)));
            SendMessageW(self.arc_name_edit, WM_SETFONT, Some(WPARAM(self.fonts.semi.0 .0 as usize)), Some(LPARAM(1)));
        }
    }
    fn index(&self, id: u64) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }
    fn cur(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }
    fn full(&self) -> bool {
        self.page_full || self.user_full
    }
    /// The toolbar is hidden: full screen without peeking, or during the welcome screens.
    fn bar_hidden(&self) -> bool {
        self.intro.is_some() || self.full() && !self.peek
    }
    fn chrome_h(&self) -> i32 {
        if self.bar_hidden() {
            0
        } else {
            self.base_h() + if self.bar_on() { self.s(if self.set.compact { 29 } else { 32 }) } else { 0 } + if self.news.is_some() { self.s(NOTICE) } else { 0 }
        }
    }

    /// Apply the autoplay choice to every tab, starting with the next page.
    fn sync_still(&self) {
        engine::STILL.set(self.set.no_autoplay);
        self.tabs.iter().filter_map(|t| t.view.as_ref()).for_each(|v| v.still_script());
    }

    fn sync_warn(&self) {
        engine::WARN.set(self.set.warn_sites);
        self.tabs.iter().filter_map(|t| t.view.as_ref()).for_each(|v| v.warn());
    }

    fn sync_translate_cfg(&self) {
        engine::set_translate_cfg(&self.set.tr_lang, self.set.tr_quick);
        for v in self.tabs.iter().filter_map(|t| t.view.as_ref()) {
            v.translate_cfg();
        }
    }

    fn bar_on(&self) -> bool {
        self.set.bookmark_bar && !self.marks.is_empty() && (!self.set.bar_home || self.tabs[self.active].page == Page::Home)
    }

    /// With vertical tabs, the toolbar moves up into the place of the tab bar.
    fn lift(&self) -> i32 {
        if self.set.side_tabs { self.s(40) } else { 0 }
    }
    /// How much is trimmed above the toolbar in compact mode.
    fn trim(&self) -> i32 {
        match (self.set.compact, self.set.side_tabs) {
            (false, _) => 0,
            (true, false) => self.s(9),
            (true, true) => self.s(2),
        }
    }
    /// Top edge of the toolbar buttons.
    fn tool_y(&self) -> i32 {
        self.s(47) - self.lift() - self.trim()
    }
    /// Height of the tab bar and toolbar, without the bookmarks bar.
    fn base_h(&self) -> i32 {
        if self.set.arc.enabled { return 0; }
        self.tool_y() + self.s(if self.set.compact { 38 } else { 41 })
    }
    /// Width of the side tab bar. In narrow windows only its icons.
    fn side_w(&self, w: i32) -> i32 {
        if self.set.arc.enabled {
            return if self.set.arc.hidden { 0 } else { self.arc_width(w) };
        }
        match self.set.side_tabs && !self.bar_hidden() {
            false => 0,
            true if self.set.side_shut => self.s(8),
            true if self.set.side_slim || w < self.s(760) => self.s(60),
            true => self.s(224),
        }
    }

    /// The side tabs widen under the cursor: from a strip, or from their icons.
    fn side_grows(&self) -> bool {
        !self.set.arc.enabled && self.set.side_tabs && (self.set.side_shut || self.set.side_slim)
    }

    /// Open or close the widened side tabs at once.
    pub(super) fn side_show(&mut self, on: bool) {
        let _ = unsafe { KillTimer(Some(self.hwnd), 5) };
        (self.side_open, self.side_hot) = (on, on);
    }

    /// Switch between tabs on top and vertical tabs. The panel shows itself first and closes once the cursor moves
    /// elsewhere, so that it is clear where the tabs went.
    pub(super) fn side_turn(&mut self) {
        self.set.arc.enabled = false;
        self.set.side_tabs = !self.set.side_tabs;
        self.set.side_shut = self.set.side_tabs && !self.set.side_slim;
        self.side_show(self.set.side_shut);
    }

    /// The cursor entered or left the side tabs. Delayed briefly to avoid flicker.
    fn side_hover(&mut self, on: bool) {
        let on = on && self.side_grows();
        if on != self.side_hot {
            self.side_hot = on;
            unsafe { SetTimer(Some(self.hwnd), 5, if on { 140 } else { 260 }, None) };
        }
    }

    /// Apply the screen's DPI and the chosen interface size.
    fn rescale(&mut self) {
        let old = std::mem::replace(&mut self.dpi, scaled(self.screen_dpi, self.set.scale));
        self.scroll = self.scroll * self.dpi / old.max(1); // the same rows stay in view
        self.fonts = Fonts::new(self.dpi);
        self.set_edit_font();
        if self.newtab_dialog && !self.minimized { self.resize_newtab_dialog(); }
    }

    /// Give the page in tab `i` the zoom chosen earlier for its site.
    fn fit_zoom(&self, i: usize) {
        let t = &self.tabs[i];
        if let Some(v) = &t.view {
            v.zoom_to(self.zooms.get(host_of(&t.url)).copied().unwrap_or(1.0));
        }
    }

    /// Remember the zoom of tab `i` for its site, and give it to other tabs of the same site.
    fn keep_zoom(&mut self, i: usize) {
        let t = &self.tabs[i];
        let Some(z) = t.view.as_ref().map(|v| v.zoom_now()).filter(|_| t.page == Page::Web && t.burn.is_none() && t.url.starts_with("http")) else { return };
        let host = host_of(&t.url).to_string();
        let old = if (z - 1.0).abs() < 0.004 { self.zooms.remove(&host) } else { self.zooms.insert(host.clone(), z) };
        if (old.unwrap_or(1.0) - z).abs() < 0.004 {
            return;
        }
        self.save_zooms();
        for j in (0..self.tabs.len()).filter(|j| *j != i && self.tabs[*j].burn.is_none() && host_of(&self.tabs[*j].url) == host) {
            self.fit_zoom(j);
        }
    }

    fn save_zooms(&mut self) {
        if !self.private {
            Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "zoom.json", &self.zooms);
        }
    }

    /// Window position from the last session.
    pub fn saved_place(&mut self) -> Option<Place> {
        self.place = load(&self.dir, "jendela.json");
        self.place
    }
    fn save_place(&mut self) {
        let mut wp = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        // In full screen, the position from before it is the one remembered.
        match &self.windowed {
            Some((_, w)) => wp = *w,
            None if unsafe { GetWindowPlacement(self.hwnd, &mut wp) }.is_err() => return,
            None => {}
        }
        let show = SHOW_WINDOW_CMD(wp.showCmd as i32);
        let big = show == SW_SHOWMAXIMIZED || show == SW_SHOWMINIMIZED && wp.flags.contains(WPF_RESTORETOMAXIMIZED);
        let r = wp.rcNormalPosition;
        let p = Some(Place(r.left, r.top, r.right, r.bottom, big));
        if p != self.place && Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "jendela.json", &p) {
            self.place = p;
        }
    }

    // ---- tabs ----

    fn add_tab(&mut self, url: &str, title: &str) -> usize {
        let internal = url.starts_with(look::SCHEME);
        let id = self.next_id;
        self.next_id += 1;
        let blank = self.ext_newtab().filter(|u| u == url).unwrap_or_default();
        let title = if blank.is_empty() { title } else { tr("Tab baru") };
        self.tabs.push(Tab {
            id, blank, opener: 0, readable: false, media: Vec::new(), media_wait: 0,
            page: if internal { Page::from_url(url) } else { Page::Web },
            url: if internal { String::new() } else { url.into() },
            title: if internal { String::new() } else if title.is_empty() { host_of(url).into() } else { title.into() },
            icon: self.logo(host_of(url)),
            view: None, creating: false, shown: false, err: None, loading: false, back: false, fwd: false,
            audio: false, muted: false, downloads: 0, seen: Instant::now(), pip: false, burn: None, pinned: false, group: 0,
            translated: false, translating: false, tr_asked: false, climbing: None, plain: false, tidy: 0, zoom_due: false, tidied: None,
            #[cfg(not(windows))]
            kept: None,
            #[cfg(not(windows))]
            going: false,
        });
        self.tabs.len() - 1
    }

    fn activate(&mut self, i: usize) {
        let i = i.min(self.tabs.len() - 1);
        self.cur().seen = Instant::now();
        self.active = i;
        if self.tabs[i].group != 0 {
            if let Some(g) = self.groups.get_mut(self.tabs[i].group as usize - 1) {
                g.collapsed = false;
            }
        }
        self.scroll = 0;
        self.typed = false;
        self.page_full = false;
        self.hide_suggest();
        self.cur().seen = Instant::now();
        self.entered_page();
        self.focus_content();
    }

    fn entered_page(&mut self) {
        match self.cur().page {
            Page::Web => self.ensure_view(self.active),
            Page::Memory => {
                engine::trace(self.env.as_ref());
                self.mem = engine::memory_report(self.env.as_ref());
            }
            _ => {}
        }
    }

    fn focus_content(&mut self) {
        self.sync();
        match (self.cur().page, &self.tabs[self.active].view) {
            (Page::Web, Some(v)) => v.focus(),
            (Page::Home, _) => self.focus_url(),
            _ => unsafe {
                let _ = SetFocus(Some(self.hwnd));
            },
        }
    }

    fn focus_url(&mut self) {
        let edit = self.input_edit();
        unsafe {
            let _ = SetFocus(Some(edit));
            SendMessageW(edit, 0x00B1 /* EM_SETSEL */, Some(WPARAM(0)), Some(LPARAM(-1)));
        }
    }

    pub fn newtab_dialog_open(&self) -> bool { self.newtab_dialog }
    pub fn newtab_dialog_edit(&self) -> HWND { self.dialog_edit }
    pub fn engine_picker_window(&self) -> HWND { self.engine_popup }
    pub fn engine_picker_is_open(&self) -> bool { self.engine_picker_open }
    pub fn should_keep_newtab_on_deactivate(&self) -> bool {
        self.newtab_dialog && (self.minimized || unsafe { IsIconic(self.hwnd).as_bool() })
    }

    pub fn engine_picker_row_at(&self, y: i32) -> Option<usize> {
        let row_h = self.s(NEWTAB_ENGINE_ROW_HEIGHT).max(1);
        let row = y.checked_sub(self.s(NEWTAB_ENGINE_POPUP_PAD))? / row_h;
        if row < 0 || row as usize >= NEWTAB_ENGINE_VISIBLE { return None; }
        let index = self.engine_picker_scroll + row as usize;
        (index < self.newtab_engine_count()).then_some(index)
    }

    pub(super) fn newtab_visible_rows(&self, height: i32) -> usize {
        let total = 1 + usize::from(self.newtab_clip.is_some()) + self.newtab_visits.len().min(3) + self.sugg.len().min(5);
        let row_h = self.s(NEWTAB_ROW_HEIGHT).max(1);
        let slots = ((height - self.s(NEWTAB_LIST_TOP + NEWTAB_FOOTER_HEIGHT + 14)) / row_h).max(1) as usize;
        total.min(slots)
    }

    fn input_edit(&self) -> HWND {
        if self.newtab_dialog { self.dialog_edit } else { self.edit }
    }

    pub(super) fn newtab_provider(&self) -> String {
        self.set.own_search().and_then(|i| self.set.searches.get(i))
            .map(|url| host_of(url).trim_start_matches("www.").to_string())
            .unwrap_or_else(|| store::ENGINES.get(self.set.engine).map_or("Search", |e| e.0).to_string())
    }

    fn newtab_provider_width(&self) -> i32 {
        self.s((self.newtab_provider().chars().count() as i32 * 7 + 58).clamp(100, 210))
    }

    fn start_search_suggest(&mut self, query: String) {
        let id = self.suggest_generation.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        self.suggest_request = id;
        let Some(template) = suggest_template(self.set.search_base()).map(str::to_string) else { return };
        if query.trim().is_empty() { return; }
        let (tx, generation, hwnd) = (self.suggest_tx.clone(), self.suggest_generation.clone(), self.hwnd.0 as isize);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(180));
            if generation.load(std::sync::atomic::Ordering::Relaxed) != id { return; }
            let url = store::search(&query, &template);
            let suggestions = crate::web::http_max("GET", &url, "Accept: application/json\r\n", &[], 100_000)
                .map(|bytes| parse_search_suggestions(&bytes)).unwrap_or_default();
            if generation.load(std::sync::atomic::Ordering::Relaxed) == id {
                let _ = tx.send((id, suggestions));
                let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_SUGGEST, WPARAM(0), LPARAM(0)) };
            }
        });
    }

    fn open_newtab_dialog(&mut self) {
        self.hide_suggest();
        let clip = store::one_line(&crate::clip_text(self.hwnd));
        self.newtab_clip = (clip.len() < 4096 && (clip.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://")) || clip.get(..7).is_some_and(|s| s.eq_ignore_ascii_case("http://"))))
            .then_some(clip);
        self.newtab_dialog = true;
        self.sugg.clear();
        self.newtab_visits.clear();
        self.engine_picker_open = false;
        self.engine_picker_scroll = 0;
        self.engine_picker_sel = None;
        self.engine_picker_hover = None;
        self.suggest_request = self.suggest_generation.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        self.sugg_sel = -1;
        self.typed = true;
        self.last_typed.clear();
        self.fill = None;
        self.set_edit("");

        unsafe {
            let _ = ShowWindow(self.engine_popup, SW_HIDE);
            let _ = ShowWindow(self.edit, SW_HIDE);
            let _ = SetWindowLongPtrW(self.popup, GWL_EXSTYLE, WS_EX_TOOLWINDOW.0 as _);
            self.resize_newtab_dialog();
            let cue = w!("Type Something...");
            let _ = SendMessageW(self.dialog_edit, 0x1501, Some(WPARAM(1)), Some(LPARAM(cue.0 as isize)));
            let _ = ShowWindow(self.popup, SW_SHOW);
            let _ = SetForegroundWindow(self.popup);
            let _ = ShowWindow(self.dialog_edit, SW_SHOW);
            let _ = SetFocus(Some(self.dialog_edit));
            let _ = SendMessageW(self.dialog_edit, 0x00B1, Some(WPARAM(0)), Some(LPARAM(0)));
            let _ = InvalidateRect(Some(self.popup), None, false);
        }
    }

    fn resize_newtab_dialog(&self) {
        let mut client = RECT::default();
        let mut origin = POINT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut client);
            let _ = ClientToScreen(self.hwnd, &mut origin);
            let width = self.s(860).min((client.right - self.s(24)).max(self.s(220)));
            let min_height = self.s(NEWTAB_LIST_TOP + NEWTAB_ROW_HEIGHT + NEWTAB_FOOTER_HEIGHT + 14).max(self.s(180));
            let top = ((client.bottom - min_height) / 2).max(self.s(12));
            let available_h = (client.bottom - self.s(12) - top).max(min_height);
            let rows = self.newtab_visible_rows(available_h) as i32;
            let wanted_h = self.s(NEWTAB_LIST_TOP + rows * NEWTAB_ROW_HEIGHT + NEWTAB_FOOTER_HEIGHT + 14).max(min_height);
            let height = wanted_h.min(available_h);
            let x = origin.x + (client.right - width) / 2;
            let y = origin.y + top;
            let _ = SetWindowPos(self.popup, Some(HWND_TOP), x, y, width, height, SWP_SHOWWINDOW | SWP_FRAMECHANGED | SWP_NOACTIVATE);
            let input_x = self.s(NEWTAB_SIDE_INSET + 48);
            let badge_left = width - self.s(NEWTAB_SIDE_INSET + 8) - self.newtab_provider_width();
            let input_right = badge_left - self.s(12);
            let input_w = (input_right - input_x).max(self.s(48));
            let input_y = NEWTAB_INPUT_TOP + (NEWTAB_INPUT_HEIGHT - 24) / 2;
            let _ = SetWindowPos(self.dialog_edit, None, input_x, self.s(input_y), input_w, self.s(24), SWP_NOZORDER | SWP_SHOWWINDOW | SWP_FRAMECHANGED);
            let region = CreateRoundRectRgn(0, 0, width, height, self.s(NEWTAB_RADIUS * 2), self.s(NEWTAB_RADIUS * 2));
            if SetWindowRgn(self.popup, Some(region), true) == 0 {
                let _ = DeleteObject(region.into());
            }
        }
        if self.engine_picker_open { self.place_engine_picker(); }
    }

    fn place_engine_picker(&self) {
        if !self.newtab_dialog || !self.engine_picker_open { return; }
        let mut width = self.s(NEWTAB_ENGINE_POPUP_WIDTH);
        let row_h = self.s(NEWTAB_ENGINE_ROW_HEIGHT);
        let height = self.s(NEWTAB_ENGINE_POPUP_PAD * 2) + row_h * NEWTAB_ENGINE_VISIBLE as i32;
        let mut client = RECT::default();
        let mut origin = POINT::default();
        let mut parent = RECT::default();
        unsafe {
            let _ = GetClientRect(self.popup, &mut client);
            let _ = ClientToScreen(self.popup, &mut origin);
            let _ = GetWindowRect(self.popup, &mut parent);
            let mut monitor = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            let work = if GetMonitorInfoW(MonitorFromWindow(self.popup, MONITOR_DEFAULTTONEAREST), &mut monitor).as_bool() {
                monitor.rcWork
            } else {
                RECT { left: 0, top: 0, right: GetSystemMetrics(SM_CXSCREEN), bottom: GetSystemMetrics(SM_CYSCREEN) }
            };

            let gap = self.s(4);
            let side_right = work.right - parent.right - gap;
            let side_left = parent.left - work.left - gap;
            let side_space = side_right.max(side_left);
            if side_space >= self.s(170) { width = width.min(side_space); }
            let right_x = parent.right + gap;
            let left_x = parent.left - width - gap;
            let above_y = parent.top - height - gap;
            let below_y = parent.bottom + gap;
            let (mut x, mut y) = if right_x + width <= work.right {
                (right_x, origin.y + self.s(NEWTAB_INPUT_TOP + 8))
            } else if left_x >= work.left {
                (left_x, origin.y + self.s(NEWTAB_INPUT_TOP + 8))
            } else if below_y + height <= work.bottom {
                (origin.x + client.right - width, below_y)
            } else if above_y >= work.top {
                (origin.x + client.right - width, above_y)
            } else {
                let right_space = work.right - parent.right;
                let left_space = parent.left - work.left;
                let side_x = if right_space >= left_space { right_x } else { left_x };
                (side_x, origin.y + self.s(NEWTAB_INPUT_TOP + 8))
            };
            x = x.clamp(work.left, (work.right - width).max(work.left));
            y = y.clamp(work.top, (work.bottom - height).max(work.top));

            let _ = SetWindowPos(self.engine_popup, Some(HWND_TOP), x, y, width, height, SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED);
            let region = CreateRoundRectRgn(0, 0, width, height, self.s(16), self.s(16));
            if SetWindowRgn(self.engine_popup, Some(region), true) == 0 {
                let _ = DeleteObject(region.into());
            }
            let _ = InvalidateRect(Some(self.engine_popup), None, false);
        }
    }

    fn close_newtab_dialog(&mut self, restore_focus: bool) {
        if !self.newtab_dialog { return; }
        self.newtab_dialog = false;
        self.newtab_clip = None;
        self.newtab_visits.clear();
        self.engine_picker_open = false;
        self.engine_picker_scroll = 0;
        self.engine_picker_sel = None;
        self.engine_picker_hover = None;
        self.sugg.clear();
        self.suggest_request = self.suggest_generation.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        self.sugg_sel = -1;
        self.fill = None;
        self.typed = false;
        unsafe {
            let _ = ShowWindow(self.engine_popup, SW_HIDE);
            let cue = w!("");
            let _ = SendMessageW(self.dialog_edit, 0x1501, Some(WPARAM(1)), Some(LPARAM(cue.0 as isize)));
            let _ = ShowWindow(self.dialog_edit, SW_HIDE);
            let _ = SetWindowLongPtrW(self.popup, GWL_EXSTYLE, (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW).0 as _);
            let _ = SetWindowPos(self.popup, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
            let _ = ShowWindow(self.popup, SW_HIDE);
        }
        let address = self.current_address();
        let display = self.address_display(&address);
        self.set_edit(&display);
        self.sync();
        if restore_focus { self.focus_content(); }
    }

    fn ensure_view(&mut self, i: usize) {
        if self.tabs[i].view.is_some() || self.tabs[i].creating {
            return;
        }
        self.tabs[i].creating = true;
        self.tabs[i].loading = true;
        if let Some(env) = &self.env {
            if let Err(e) = engine::create_view(env, self.hwnd, self.tabs[i].id, self.private || self.tabs[i].burn.is_some()) {
                self.view_failed(i, &e);
            }
        } else if !self.env_creating {
            self.env_creating = true;
            if let Err(e) = self.start_env() {
                self.env_failed(&e);
            }
        }
    }

    /// Stop the web engine and start it again so that the DNS choice is used. Other tabs load when opened.
    fn restart_engine(&mut self) {
        if self.dl_running() {
            self.modals.push(Modal::Msg(tr("Tunggu unduhan selesai dulu, lalu coba lagi.").into()));
            return;
        }
        self.dl_guard(None);
        let pid = self.tabs.iter().find_map(|t| t.view.as_ref()).map_or(0, |v| v.process());
        for t in &mut self.tabs {
            t.view = None;
            t.downloads = 0;
            t.creating = false;
            t.shown = false;
            t.loading = false;
            t.audio = false;
        }
        self.ext_pop = None;
        self.ext_synced = false;
        self.page_full = false;
        self.env = None;
        self.env_creating = true;
        // New settings are refused while the old engine process is still alive.
        self.ext_job(move || {
            engine::wait_exit(pid, 5000);
            Some(crate::crx::Msg::EngineOff)
        });
    }

    /// Write the passwords the user chose to import, now that the engine is off.
    fn add_passwords(&mut self, list: Vec<crate::passwords::Login>) {
        // A private window shares the engine, so it may still be running.
        let msg = if engine::running(&self.dir) {
            tr("Kata sandi belum diimpor karena mesin web masih dipakai. Tutup jendela privat, lalu coba lagi.").into()
        } else if let Some(n) = crate::passwords::add(&self.dir.join("mesin").join("EBWebView"), &list) {
            format!(
                "{}\n\n{}",
                trf("{} kata sandi ditambahkan. Yang sudah ada tidak diubah.", &[&n]),
                tr("Hapus berkas CSV itu sekarang, karena siapa pun yang membukanya bisa membaca semua kata sandimu.")
            )
        } else {
            tr("Kata sandi gagal disimpan. Buka satu situs dulu, lalu coba lagi.").into()
        };
        self.modals.push(Modal::Msg(msg));
    }

    pub(super) fn engine_off(&mut self) {
        if let Some(list) = self.pass_in.take() {
            self.add_passwords(list);
        }
        if let Err(e) = self.start_env() {
            self.env_failed(&e);
        } else if !self.private && (self.grab != self.want_grab() || self.engine_differs()) {
            self.modals.push(Modal::Msg(tr("Setelan mesin web belum berlaku karena jendela privat masih terbuka. Tutup jendela privat, lalu buka ulang Gennium.").into()));
        }
    }

    /// Start the web engine. Private and normal windows share one engine, and WebView2 hangs without an error when
    /// their settings differ. So the old permissions stay in use for as long as that engine is alive.
    fn start_env(&mut self) -> windows::core::Result<()> {
        let used: EngineSet = load(&self.dir, "setelan-mesin.json").unwrap_or_default();
        let want = if self.private || engine::running(&self.dir) { used.clone() } else { EngineSet(self.want_grab(), self.set.ram_cache, self.set.no_gpu) };
        EngineSet(self.grab, self.lean, self.soft) = want.clone();
        if want != used {
            Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "setelan-mesin.json", &want);
        }
        engine::create_env(&self.dir, &self.dns_url(), &self.grab, self.lean, self.soft)
    }

    /// A setting that needs a new engine was changed while the old one still runs.
    pub(super) fn engine_differs(&self) -> bool {
        self.lean != self.set.ram_cache || self.soft != self.set.no_gpu
    }

    // ---- updates ----

    /// Run update work on another thread; the result arrives through WM_UPDATE.
    fn update_job(&mut self, f: impl FnOnce() -> Option<update::Msg> + Send + 'static) {
        let (tx, rx) = std::sync::mpsc::channel();
        self.upd = Some(rx);
        let hwnd = self.hwnd.0 as isize;
        std::thread::spawn(move || {
            if let Some(m) = f() {
                let _ = tx.send(m);
                let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_UPDATE, WPARAM(0), LPARAM(0)) };
            }
        });
    }

    /// Ask for a new version shortly after opening, then every six hours.
    fn ask_update(&mut self) {
        let due = self.asked.is_none_or(|t| t.elapsed() > Duration::from_secs(6 * 3600));
        // The Store version is updated by the Microsoft Store.
        if self.private || !self.set.updates || !due || self.fetching || crate::store::package().is_some() {
            return;
        }
        self.asked = Some(Instant::now());
        if let Some((api, trusted)) = update::source() {
            self.update_job(move || update::check(&api, &trusted).map(update::Msg::News));
        }
    }

    fn upgrade(&mut self) {
        let (Some(n), false) = (self.news.clone(), self.fetching) else { return };
        if let (false, Some(page)) = (self.renews, update::page()) {
            self.news = None;
            return self.open_new(&page);
        }
        if self.dl_running() {
            self.modals.push(Modal::Msg(tr("Tunggu unduhan selesai dulu, lalu coba lagi.").into()));
            return;
        }
        if self.others_first() {
            return;
        }
        self.fetching = true;
        let dir = std::env::temp_dir().join("Gennium-Update");
        self.update_job(move || {
            Some(match update::fetch(&n, &dir).and_then(|f| update::prepare(f, &n.version)) {
                Ok(f) => update::Msg::Ready(f),
                Err(e) => update::Msg::Failed(e),
            })
        });
    }

    /// On macOS private windows and other profiles run from the files that are about to be replaced. The user closes them.
    fn others_first(&mut self) -> bool {
        #[cfg(target_os = "macos")]
        if crate::renew::others() {
            self.modals.push(Modal::Msg(tr("Tutup jendela Gennium yang lain dulu, lalu coba lagi.").into()));
            return true;
        }
        false
    }

    /// A notification from Gennium itself. `file`: shown in its folder after a click.
    fn tell(&self, title: String, body: String, file: Option<PathBuf>) {
        if self.set.no_notes {
            return;
        }
        let m = crate::note::Message { from: crate::note::From::Own(file), origin: String::new(), title, body, tag: String::new(), silent: false };
        let _ = crate::note::show(self.hwnd, &self.dir, m, "", None);
    }

    /// The open site may show notifications: hear those of its background worker too.
    fn hear_notes(&self, i: usize) {
        let t = &self.tabs[i];
        let ok = !self.set.no_notes && t.burn.is_none() && crate::note::origin(&t.url).is_some_and(|o| self.set.notes.iter().any(|n| n == o));
        if let (true, Some(v)) = (ok, &t.view) {
            v.hear_workers(t.id);
        }
    }

    fn update_msg(&mut self) {
        let Some(m) = self.upd.as_ref().and_then(|r| r.try_recv().ok()) else { return };
        let fail = |e: String| Modal::Msg(format!("{}\n\n{e}", tr("Pembaruan gagal. Coba lagi nanti.")));
        match m {
            update::Msg::News(n) => {
                // The first notification makes macOS ask whether Gennium may send any, so there the window says it alone.
                if cfg!(windows) {
                    self.tell(trf("Gennium {} sudah tersedia", &[&n.version]), tr("Klik untuk membuka Gennium dan memperbarui.").into(), None);
                }
                self.renews = update::by_itself();
                self.news = Some(n);
            }
            update::Msg::Ready(ready) => {
                self.fetching = false;
                // One may have been opened since the click.
                if self.others_first() {
                    let _ = std::fs::remove_dir_all(ready);
                    return;
                }
                match update::start(&ready) {
                    Ok(()) => self.handle(Ev::ForceQuit),
                    Err(e) => {
                        self.renews = cfg!(windows);
                        self.modals.push(fail(e));
                    }
                }
            }
            update::Msg::Failed(e) => {
                self.fetching = false;
                self.renews = cfg!(windows); // elsewhere the button now leads to the page of the release
                self.modals.push(fail(e));
            }
        }
    }

    fn view_failed(&mut self, i: usize, e: &windows::core::Error) {
        self.tabs[i].creating = false;
        self.tabs[i].loading = false;
        self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Halaman tidak bisa dibuka."))));
    }

    fn env_failed(&mut self, e: &windows::core::Error) {
        self.env_creating = false;
        for t in &mut self.tabs {
            t.creating = false;
            t.loading = false;
        }
        self.modals.push(Modal::Msg(format!(
            "{}\n\n{e}",
            tr("Mesin web (WebView2 Runtime) tidak bisa dijalankan. Pastikan sudah terpasang dan disk tidak penuh.")
        )));
    }

    fn open_new(&mut self, url: &str) {
        self.open_with(url, None);
    }

    fn open_with(&mut self, url: &str, burn: Option<Instant>) {
        let i = self.add_tab(url, "");
        self.tabs[i].burn = burn;
        // Place it next to the active tab, like other browsers.
        let t = self.tabs.remove(i);
        let at = if self.tabs.is_empty() { 0 } else { self.active + 1 };
        self.tabs.insert(at, t);
        self.activate(at);
    }

    /// Whether the page in this tab may open `to` in another one.
    fn may_open(&self, id: u64, to: &str) -> bool {
        // What really is in the tab: `Tab::url` runs ahead of that.
        let from = self.index(id).and_then(|i| self.tabs[i].view.as_ref()).map_or(String::new(), |v| v.source());
        store::may_open(&from, to)
    }

    /// Links from the same tab line up in the order they were opened.
    fn open_back(&mut self, from: u64, url: &str) {
        let Some(own) = self.index(from) else { return };
        let i = self.add_tab(url, "");
        let mut t = self.tabs.remove(i);
        (t.burn, t.opener) = (self.tabs[own].burn, from);
        let mut at = own + 1;
        while self.tabs.get(at).is_some_and(|t| t.opener == from) {
            at += 1;
        }
        self.tabs.insert(at, t);
        if at <= self.active {
            self.active += 1;
        }
        self.ensure_view(at);
    }

    fn navigate(&mut self, url: &str) {
        self.typed = false;
        self.hide_suggest();
        self.scroll = 0;
        if url.to_ascii_lowercase().starts_with(look::SCHEME) {
            self.cur().page = Page::from_url(url);
            self.entered_page();
        } else {
            let icon = self.logo(host_of(url));
            let t = self.cur();
            t.page = Page::Web;
            t.url = crate::climb::lift(url).unwrap_or_else(|| url.into());
            t.title = host_of(url).into();
            t.icon = icon;
            t.loading = true;
            (t.err, t.plain, t.climbing) = (None, false, None);
            match &t.view {
                Some(v) => {
                    if !v.go(url) {
                        t.loading = false;
                        self.modals.push(Modal::Msg(format!("{}\n{url}", tr("Alamat tidak valid:"))));
                    }
                }
                None => self.ensure_view(self.active),
            }
        }
        self.focus_content();
    }

    fn open_page(&mut self, p: Page) {
        let url = p.info().map_or(own!("home"), |x| x.1);
        if let Some(i) = self.tabs.iter().position(|t| t.page == p) {
            self.activate(i);
        } else if self.cur().page == Page::Home && self.cur().view.is_none() && self.cur().burn.is_none() {
            self.navigate(url);
        } else {
            self.open_new(url);
        }
    }

    /// The same button closes its page again when it is showing.
    fn toggle_page(&mut self, p: Page) {
        if self.cur().page == p && self.tabs.len() > 1 {
            self.close(self.active, false);
        } else {
            self.open_page(p);
        }
    }

    fn close(&mut self, i: usize, force: bool) {
        if !force && self.dl_busy(Some(self.tabs[i].id)) {
            self.modals.push(Modal::ConfirmClose(self.tabs[i].id));
            return;
        }
        let was_active = i == self.active;
        if self.tabs.len() == 1 {
            if self.set.arc.enabled && self.tabs[i].page != Page::Home {
                // Arc keeps a Home tab available when the last live tab is closed.
                self.open_new(own!("home"));
            } else {
                self.quit();
                return;
            }
        }
        self.dl_guard(Some(self.tabs[i].id));
        let t = self.tabs.remove(i);
        if t.page == Page::Web && t.burn.is_none() {
            self.closed.push((t.url.clone(), t.title.clone()));
            if self.closed.len() > 25 {
                self.closed.remove(0);
            }
        }
        drop(t);
        if i == self.active {
            if self.set.arc.enabled {
                let recent = self.tabs.iter().enumerate()
                    .filter(|(_, t)| !t.sleeps())
                    .max_by_key(|(_, t)| t.seen)
                    .map(|(j, _)| j);
                if let Some(j) = recent {
                    self.active = j;
                    self.activate(j);
                } else {
                    self.active = self.active.min(self.tabs.len() - 1);
                    self.open_new(own!("home"));
                }
            } else {
                self.active = i.min(self.tabs.len() - 1);
                self.activate(self.active);
            }
        } else if i < self.active {
            self.active -= 1;
        }
        if was_active && self.set.arc.enabled && self.tabs[self.active].page == Page::Home {
            self.arc_home_no_selection();
        }
    }

    pub(super) fn arc_home_no_selection(&self) {
        if self.set.arc.enabled && self.tabs[self.active].page == Page::Home {
            let end = own!("home").encode_utf16().count();
            unsafe {
                let _ = SetFocus(Some(self.hwnd));
                SendMessageW(self.edit, 0x00B1 /* EM_SETSEL */, Some(WPARAM(end)), Some(LPARAM(end as isize)));
            }
        }
    }

    /// The tabs before or after `id` that closing that side would close: not the pinned or downloading ones.
    pub(super) fn beside(&self, id: u64, after: bool) -> Vec<u64> {
        let Some(i) = self.index(id) else { return Vec::new() };
        let side = if after { &self.tabs[i + 1..] } else { &self.tabs[..i] };
        side.iter().filter(|t| !t.pinned && t.downloads == 0).map(|t| t.id).collect()
    }

    /// Close several tabs at once, never the active one. Tabs that are downloading stay open.
    fn shut(&mut self, ids: &[u64]) {
        let cur = self.tabs[self.active].id;
        let (gone, kept): (Vec<Tab>, Vec<Tab>) =
            std::mem::take(&mut self.tabs).into_iter().partition(|t| t.id != cur && t.downloads == 0 && ids.contains(&t.id));
        self.tabs = kept;
        self.active = self.index(cur).unwrap_or(0);
        self.closed.extend(gone.iter().filter(|t| t.page == Page::Web && t.burn.is_none()).map(|t| (t.url.clone(), t.title.clone())));
        let extra = self.closed.len().saturating_sub(25);
        self.closed.drain(..extra);
    }

    /// Run a media lookup in the background; its answer arrives as `Ev::MediaMsg`.
    fn media_probe(&self, id: u64, of: String, look: impl FnOnce() -> Vec<crate::media::MediaItem> + Send + 'static) {
        let (tx, hwnd) = (self.media_tx.clone(), self.hwnd.0 as isize);
        std::thread::spawn(move || {
            let _ = tx.send((id, of, look()));
            let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_MEDIA, WPARAM(0), LPARAM(0)) };
        });
    }

    /// Open the media menu once every answer is in, if the user is still on that tab.
    fn media_ready(&mut self, id: u64) {
        let ready = self.index(id).is_none_or(|i| self.tabs[i].media_wait == 0);
        if ready && self.media_silent.remove(&id) {
            if self.tabs[self.active].id == id {
                let category = self.downloads_category[0] as usize;
                let count = self.tabs[self.active].media.iter().filter(|item| item.kind.sidebar_index() == category).count();
                self.capture_status = if count == 0 { "No media found for this category.".into() } else { format!("Found {count} media item(s).") };
            }
            return;
        }
        let t = &self.tabs[self.active];
        if t.id == id && t.media_wait == 0 && t.page == Page::Web {
            self.modals.push(if t.media.is_empty() {
                Modal::Msg(tr("Tidak ada media yang terdeteksi di halaman ini.").into())
            } else {
                Modal::MediaMenu
            });
        }
    }

    fn scan_download_capture(&mut self) {
        let category = self.downloads_category[0] as usize;
        if !self.capture_enabled[category] {
            self.capture_status = "Capture is paused for this category.".into();
            return;
        }
        let tab = &mut self.tabs[self.active];
        let Some(view) = tab.view.as_ref().filter(|_| tab.page == Page::Web && tab.url.starts_with("http")) else {
            self.capture_status = "Open a web page to scan for media.".into();
            return;
        };
        tab.media_wait = tab.media_wait.saturating_add(1);
        self.media_silent.insert(tab.id);
        self.capture_status = "Scanning this page for media…".into();
        view.ask_media(tab.id);
    }

    fn download_capture_bulk(&mut self) {
        let category = self.downloads_category[0] as usize;
        let items: Vec<_> = self.tabs[self.active].media.iter()
            .filter(|item| item.kind.sidebar_index() == category).cloned().collect();
        let selected = items.iter().any(|item| self.capture_selected.contains(&item.canonical));
        let targets: Vec<_> = items.into_iter()
            .filter(|item| !selected || self.capture_selected.contains(&item.canonical)).collect();
        for item in targets { self.handle(Ev::MediaDl(item)); }
    }

    fn download_ytdlp_bulk(&mut self) {
        let category = self.downloads_category[1] as usize;
        let url = self.yt_url.clone();
        let items: Vec<_> = self.yt_formats.iter()
            .filter(|item| item.category.sidebar_index() == category).cloned().collect();
        let selected = items.iter().any(|item| self.yt_selected.contains(&ytdlp_key(&url, item)));
        let targets: Vec<_> = items.into_iter()
            .filter(|item| !selected || self.yt_selected.contains(&ytdlp_key(&url, item))).collect();
        for item in targets { self.dl_ytdlp(item, url.clone()); }
    }

    fn toggle_capture_selection(&mut self, index: usize) {
        if let Some(item) = self.tabs[self.active].media.get(index) {
            let key = item.canonical.clone();
            if !self.capture_selected.remove(&key) { self.capture_selected.insert(key); }
        }
    }

    fn toggle_ytdlp_selection(&mut self, index: usize) {
        let url = self.yt_url.clone();
        if let Some(item) = self.yt_formats.get(index) {
            let key = ytdlp_key(&url, item);
            if !self.yt_selected.remove(&key) { self.yt_selected.insert(key); }
        }
    }

    fn clear_download_selection(&mut self) {
        match self.downloads_tab {
            0 => {
                let category = self.downloads_category[0] as usize;
                let keys: Vec<_> = self.tabs[self.active].media.iter()
                    .filter(|item| item.kind.sidebar_index() == category)
                    .map(|item| item.canonical.clone()).collect();
                for key in keys { self.capture_selected.remove(&key); }
            }
            1 => {
                let category = self.downloads_category[1] as usize;
                let url = self.yt_url.clone();
                let keys: Vec<_> = self.yt_formats.iter()
                    .filter(|item| item.category.sidebar_index() == category)
                    .map(|item| ytdlp_key(&url, item)).collect();
                for key in keys { self.yt_selected.remove(&key); }
            }
            _ => {}
        }
    }

    fn quit(&mut self) {
        if self.dl_busy(None) {
            self.modals.push(Modal::ConfirmQuit);
        } else {
            self.dl_guard(None);
            self.count_carbon(false);
            self.save_all();
            self.save_carbon();
            self.modals.push(Modal::Destroy);
        }
    }

    // ---- storage ----

    fn store<T: serde::Serialize + ?Sized>(dir: &std::path::Path, warned: &mut bool, modals: &mut Vec<Modal>, name: &str, v: &T) -> bool {
        let ok = store::save(dir, name, v);
        if !ok && !*warned {
            *warned = true;
            modals.push(Modal::Msg(tr("Data Gennium gagal disimpan. Periksa ruang kosong di disk.").into()));
        }
        ok
    }
    fn save_settings(&mut self) {
        if !self.private {
            Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "pengaturan.json", &self.set);
        }
    }
    fn save_marks(&mut self) {
        if !self.private {
            Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "bookmark.json", &self.marks);
        }
    }
    /// Rearrange the tabs: pinned ones to the left, then grouped by color, with the rest following. Drops empty
    /// groups and renumbers the ids by order of appearance.
    fn regroup(&mut self) {
        let mut map = [0u8; 256];
        let mut newg: Vec<store::Group> = Vec::new();
        for t in &self.tabs {
            let g = t.group as usize;
            if g != 0 && map[g] == 0 {
                if let Some(info) = self.groups.get(g - 1) {
                    newg.push(info.clone());
                    map[g] = newg.len() as u8;
                }
            }
        }
        for t in &mut self.tabs {
            if t.group != 0 {
                t.group = map[t.group as usize];
            }
        }
        self.groups = newg;
    }

    fn reorder(&mut self) {
        self.regroup();
        let aid = self.tabs[self.active].id;
        let mut order: Vec<usize> = (0..self.tabs.len()).collect();
        // A group gathers where its first tab is; tabs without a group keep their order.
        let first = |g: u8| self.tabs.iter().position(|t| t.group == g).unwrap_or(0);
        order.sort_by_key(|&i| (!self.tabs[i].pinned, if self.tabs[i].group == 0 { i } else { first(self.tabs[i].group) }));
        if order.iter().enumerate().all(|(n, &i)| n == i) {
            return;
        }
        let mut old: Vec<Option<Tab>> = self.tabs.drain(..).map(Some).collect();
        self.tabs = order.into_iter().map(|i| old[i].take().unwrap()).collect();
        self.active = self.index(aid).unwrap_or(0);
    }

    /// Bytes loaded since the last time join those of today. `true` when the toolbar shows another number.
    fn count_carbon(&mut self, soon: bool) -> bool {
        if !self.tool(ui::CARBON) {
            return false;
        }
        let t = unsafe { GetLocalTime() };
        let changed = self.carbon.add(carbon::day_number(t.wYear as i32, t.wMonth as i32, t.wDay as i32), engine::traffic(self.env.as_ref(), soon));
        if self.carbon.dirty && self.carbon_saved.elapsed() > Duration::from_secs(60) {
            self.save_carbon();
        }
        changed
    }

    fn save_carbon(&mut self) {
        if self.carbon.dirty && !self.private {
            self.carbon.dirty = !Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "karbon.json", &self.carbon.days);
        }
        self.carbon_saved = Instant::now();
    }

    fn save_all(&mut self) {
        if self.private {
            return;
        }
        self.save_place();
        if self.history_dirty {
            self.history_dirty =
                !Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "riwayat.json", &self.history);
        }
        // Meteor tabs are never written to disk.
        let s = Session {
            arc_nodes: self.arc.snapshot(&self.tabs),
            tabs: self
                .tabs
                .iter()
                .filter(|t| t.burn.is_none())
                .map(|t| store::SavedTab {
                    url: t.page.info().map_or(t.url.clone(), |p| p.1.into()),
                    title: t.title.clone(),
                    pinned: t.pinned,
                    group: t.group,
                })
                .collect(),
            active: self.tabs[..self.active].iter().filter(|t| t.burn.is_none()).count(),
            groups: self.groups.clone(),
        };
        let raw = serde_json::to_string(&s).unwrap_or_default();
        if raw != self.saved_session
            && Self::store(&self.dir, &mut self.save_warned, &mut self.modals, "sesi.json", &s)
        {
            self.saved_session = raw;
        }
    }

    /// Fetch missing bookmark and search-engine logos from their first-party sites.
    pub(super) fn load_icons(&mut self) {
        if self.private {
            return;
        }
        self.icons.get_mut().retain(|_, v| v.is_some()); // the saved files may have changed
        let mut want: Vec<String> = Vec::new();
        for b in self.marks.iter().filter(|b| b.url.starts_with("http")) {
            let host = host_of(&b.url);
            if !self.icons_asked.contains(host) {
                self.icons_asked.insert(host.to_string());
                want.push(b.url.clone());
            }
        }
        for url in store::ENGINES.iter().map(|(_, url)| *url).chain(self.set.searches.iter().map(String::as_str)) {
            let host = host_of(url);
            if !host.is_empty() && !self.icons_asked.contains(host) {
                self.icons_asked.insert(host.to_string());
                want.push(url.to_string());
            }
        }
        if want.is_empty() {
            return;
        }
        let (dir, tx, hwnd) = (self.dir.clone(), self.ext_tx.clone(), self.hwnd.0 as isize);
        let next = std::sync::Arc::new((want, std::sync::atomic::AtomicUsize::new(0)));
        for _ in 0..next.0.len().min(3) {
            let (dir, tx, next) = (dir.clone(), tx.clone(), next.clone());
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(1)); // the first page goes first
                while let Some(url) = next.0.get(next.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    // Thousands of bookmarks are thousands of files, so their age is not checked on the window's thread.
                    if icon::stale(&dir, host_of(url)) && icon::fetch(&dir, url) && tx.send(crate::crx::Msg::Icon(host_of(url).to_string())).is_ok() {
                        let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_EXT, WPARAM(0), LPARAM(0)) };
                    }
                }
            });
        }
    }

    /// The saved logo of a site. Only the ones on screen are read, so thousands of bookmarks cost nothing.
    pub(super) fn logo(&self, host: &str) -> Option<Rc<Image>> {
        let mut all = self.icons.borrow_mut();
        if let Some(v) = all.get(host) {
            return v.clone();
        }
        if self.private || host.is_empty() {
            return None;
        }
        if all.len() >= 500 {
            all.clear();
        }
        let img = std::fs::read(store::icon_file(&self.dir, host)).ok().and_then(|b| Image::from_bytes(&b)).map(Rc::new);
        all.insert(host.to_string(), img.clone());
        img
    }

    fn visit(&mut self, i: usize) {
        let t = &self.tabs[i];
        if self.private || t.burn.is_some() || !t.url.starts_with("http") {
            return;
        }
        if self.history.last().is_some_and(|v| v.url == t.url) {
            return;
        }
        self.history.push(Visit { url: t.url.clone(), title: t.title.clone(), time: now() });
        if self.history.len() > HISTORY_MAX {
            let n = self.history.len() - HISTORY_MAX;
            self.history.drain(..n);
        }
        self.history_dirty = true;
    }

    // ---- events ----

    fn handle(&mut self, ev: Ev) {
        let mut paint = true;
        match ev {
            Ev::Arc(a) => self.arc_action(a),
            Ev::UseArcStyle => {
                self.enable_arc_style();
                self.save_settings();
                self.sync();
            }
            Ev::TabLayout(side_tabs) => {
                self.set.arc.enabled = false;
                self.set.side_tabs = side_tabs;
                self.side_show(false);
                self.save_settings();
                self.sync();
            }
            Ev::EnvReady(Ok(env)) => {
                self.env_creating = false;
                self.env = Some(env);
                for i in 0..self.tabs.len() {
                    if std::mem::take(&mut self.tabs[i].creating) {
                        self.ensure_view(i);
                    }
                }
            }
            Ev::EnvReady(Err(e)) => self.env_failed(&e),
            Ev::ViewReady(id, r) => self.view_ready(id, r),
            Ev::EngineDied => {
                if self.env.take().is_some() {
                    self.ext_pop = None;
                    self.ext_synced = false;
                    for t in &mut self.tabs {
                        t.view = None;
                        t.creating = false;
                        t.shown = false;
                        t.loading = false;
                        t.downloads = 0;
                        t.audio = false;
                        t.translated = false;
                        t.translating = false;
                    }
                    self.page_full = false;
                    let again = self.last_death.is_some_and(|d| d.elapsed() < Duration::from_secs(20));
                    self.last_death = Some(Instant::now());
                    if again {
                        self.cur().page = Page::Home;
                        self.modals.push(Modal::Msg(tr("Mesin web berhenti berulang kali. Tab dikembalikan ke home page.").into()));
                    } else {
                        self.entered_page();
                    }
                }
            }
            Ev::Title(id, t) => {
                if let Some(i) = self.index(id) {
                    let url = self.tabs[i].url.clone();
                    let burn = self.tabs[i].burn.is_some();
                    if let Some(v) = self.history.iter_mut().rev().take(20).find(|v| !burn && v.url == url) {
                        v.title = t.clone();
                        self.history_dirty = true;
                    }
                    self.tabs[i].title = t;
                }
            }
            Ev::Source(id, url, new_doc) => {
                if let Some(i) = self.index(id) {
                    let moved = host_of(&url) != host_of(&self.tabs[i].url);
                    if moved {
                        self.tabs[i].icon = self.logo(host_of(&url));
                    }
                    // Sites such as YouTube change pages without reloading.
                    let t = &mut self.tabs[i];
                    if !new_doc && t.tidy == 0 && url != t.url && t.tidied.is_none_or(|a| a.elapsed() > Duration::from_secs(60)) {
                        t.tidy = 3;
                    }
                    self.tabs[i].url = url;
                    self.tabs[i].tr_asked &= !new_doc;
                    if new_doc {
                        self.tabs[i].climbing = None;
                    }
                    if moved || new_doc {
                        self.hear_notes(i);
                    }
                    // Meteor tabs keep whatever was set until they move to another site.
                    if moved || new_doc && self.tabs[i].burn.is_none() {
                        self.tabs[i].zoom_due = new_doc;
                        self.fit_zoom(i);
                    }
                    if !new_doc {
                        self.visit(i);
                    }
                }
            }
            Ev::Loading(id) => {
                if let Some(i) = self.index(id) {
                    self.tabs[i].loading = true;
                    self.tabs[i].err = None;
                    self.tabs[i].plain = false;
                    self.tabs[i].pip = false;
                    self.tabs[i].readable = false;
                    self.tabs[i].forget_media();
                }
            }
            Ev::First(id) => {
                if let Some(t) = self.index(id).map(|i| &self.tabs[i]) {
                    if let Some(v) = &t.view {
                        v.go(&t.url);
                    }
                }
            }
            Ev::Loaded(engine::POP_ID, ..) => self.ext_loaded(),
            Ev::Loaded(id, ok, code) => {
                self.count_carbon(true);
                if let Some(i) = self.index(id) {
                    self.tabs[i].loading = false;
                    self.tabs[i].zoom_due = false;
                    self.tabs[i].err = if ok { None } else if self.tabs[i].plain { Some(PLAIN) } else { engine::why_failed(code) };
                    if ok {
                        self.tabs[i].tidy = 2;
                        self.visit(i);
                        if let Some(v) = self.tabs[i].view.as_ref().filter(|_| self.tabs[i].url.starts_with("http")) {
                            v.ask_readable(id);
                        }
                    }
                }
            }
            Ev::Climb(id, u) => {
                if let Some(t) = self.index(id).map(|i| &mut self.tabs[i]) {
                    if let Some(v) = &t.view {
                        t.climbing = Some(Instant::now());
                        v.go(&u);
                        unsafe { SetTimer(Some(self.hwnd), 6, CLIMB_MS, None) };
                    }
                }
            }
            Ev::Climbing => {
                let _ = unsafe { KillTimer(Some(self.hwnd), 6) };
                let mut wait = false;
                for t in &mut self.tabs {
                    let Some(at) = t.climbing else { continue };
                    if at.elapsed().as_millis() as u32 + 200 < CLIMB_MS {
                        wait = true;
                        continue;
                    }
                    t.climbing = None;
                    // Some servers without encryption do not even say no.
                    if let Some((u, v)) = t.view.as_ref().and_then(|v| Some((v.give_up()?, v))) {
                        v.stop();
                        post(Ev::Plain(t.id, u));
                    }
                }
                if wait {
                    unsafe { SetTimer(Some(self.hwnd), 6, 1000, None) };
                }
            }
            Ev::Bare(id, u) => {
                crate::climb::allow(&u);
                if self.tabs[self.active].id == id {
                    self.navigate(&u);
                }
            }
            Ev::Plain(id, u) => {
                if let Some(i) = self.index(id) {
                    let icon = self.logo(host_of(&u));
                    let t = &mut self.tabs[i];
                    (t.title, t.icon) = (host_of(&u).into(), icon); // not those of the page before
                    (t.url, t.err, t.plain, t.climbing, t.loading) = (u, Some(PLAIN), true, None, false);
                }
            }
            Ev::Nav(id, b, f) => {
                if let Some(i) = self.index(id) {
                    self.tabs[i].back = b;
                    self.tabs[i].fwd = f;
                }
            }
            Ev::Favicon(id, img, bytes) => {
                if let Some(i) = self.index(id) {
                    let host = host_of(&self.tabs[i].url).to_string();
                    let img = img.map(Rc::new);
                    let marked = self.marks.iter().any(|b| host_of(&b.url) == host);
                    // A sharper bookmark logo is not replaced by the small one from the page.
                    let sharper = marked && matches!((self.logo(&host), &img), (Some(a), Some(b)) if a.size().0 > b.size().0);
                    if let Some(m) = &img {
                        if !sharper {
                            let all = self.icons.get_mut();
                            if all.len() >= 500 {
                                all.clear();
                            }
                            all.insert(host.clone(), Some(m.clone()));
                        }
                    }
                    // Save the site's logo so that bookmarks keep it after Gennium is reopened.
                    if !self.private && !bytes.is_empty() {
                        if marked && !sharper {
                            let _ = std::fs::write(store::icon_file(&self.dir, &host), &bytes);
                        }
                        if self.fav_bytes.len() > 60 {
                            self.fav_bytes.clear();
                        }
                        self.fav_bytes.insert(host, bytes);
                    }
                    self.tabs[i].icon = img;
                }
            }
            Ev::Audio(id, on) => {
                if let Some(i) = self.index(id) {
                    self.tabs[i].audio = on;
                    self.tabs[i].seen = Instant::now();
                }
            }
            Ev::Download(id, d) => {
                if let Some(i) = self.index(id) {
                    self.tabs[i].downloads = (self.tabs[i].downloads + d).max(0);
                }
                self.dl_poll();
            }
            Ev::PageFullscreen(id, on) => {
                if self.tabs[self.active].id == id {
                    self.page_full = on;
                }
            }
            Ev::OpenTab(id, u) | Ev::OpenBack(id, u) if !self.may_open(id, &u) => {}
            Ev::OpenTab(id, u) => {
                // Links from a Meteor tab stay in one, with the same time left.
                let burn = self.index(id).and_then(|i| self.tabs[i].burn);
                self.open_with(&u, burn);
            }
            Ev::OpenBack(id, u) => self.open_back(id, &u),
            Ev::Search(id, t) => {
                let u = store::search(&t, self.set.search_base());
                self.handle(Ev::OpenTab(id, u));
            }
            Ev::TrText(id, t, at) => {
                let Some(i) = self.index(id) else { return };
                if let Some(v) = &self.tabs[i].view {
                    v.focus();
                    v.translate_text(&t, at);
                    self.tabs[i].tr_asked = true;
                }
            }
            Ev::SearchEdit(i) => {
                if let Some(u) = self.set.searches.get(i).cloned() {
                    self.search_for = Some(i);
                    self.open_name(ui::SEARCH_NEW, &u);
                }
            }
            Ev::Readable(id, yes) => {
                if let Some(i) = self.index(id) {
                    self.tabs[i].readable = yes && self.tabs[i].page == Page::Web;
                }
            }
            Ev::UrlCom => match store::dotcom(&if self.filled().is_some() { self.last_typed.clone() } else { self.edit_text() }) {
                Some(u) => self.navigate(&u),
                None => self.handle(Ev::UrlEnter),
            },
            Ev::MarkRename(i) => {
                if let Some(t) = self.marks.get(i).map(|m| m.title.clone()) {
                    self.mark_for = i;
                    self.open_name(ui::MARK_NAME, &t);
                }
            }
            Ev::CloseTab(engine::POP_ID) => self.ext_pop = None,
            Ev::CloseTab(id) => {
                if let Some(i) = self.index(id) {
                    self.close(i, false);
                }
            }
            Ev::Front(id) => {
                if let Some(i) = self.index(id) {
                    self.activate(i);
                }
            }
            Ev::ForceClose(id) => {
                if let Some(i) = self.index(id) {
                    self.close(i, true);
                }
            }
            Ev::CloseOthers(id) => {
                if let Some(i) = self.index(id) {
                    self.activate(i);
                    let gone: Vec<u64> = self.tabs.iter().map(|t| t.id).filter(|t| *t != id).collect();
                    self.shut(&gone);
                }
            }
            Ev::PageMenu(id, mut m) => {
                // Without this tab in front the menu has no place; dropping it tells the engine.
                if self.tabs[self.active].id == id && self.tabs[self.active].page == Page::Web {
                    (m.at.x, m.at.y) = (m.at.x + self.content.left, m.at.y + self.content.top);
                    let _ = unsafe { ClientToScreen(self.hwnd, &mut m.at) };
                    self.modals.push(Modal::PageMenu(id, m));
                }
            }
            Ev::NoteAsk(id, ask, url, clicked) => {
                let t = &self.tabs[self.active];
                let private = t.burn.is_some() || self.private;
                if let (true, false, false, Some(o)) = (t.id == id, private, self.set.no_notes, crate::note::origin(&url)) {
                    // A site that asks by itself, without a click, gets one question until Gennium is closed.
                    let first = !self.note_asked.iter().any(|a| a == o);
                    if first {
                        self.note_asked.push(o.into());
                    }
                    if first || clicked {
                        self.modals.push(Modal::AskNotes(ask, o.into()));
                    }
                }
            }
            Ev::NoteAllow(ask, origin) => {
                ask.allow();
                // A sleeping tab receives no messages.
                self.keep_awake(&origin);
                if !self.set.notes.contains(&origin) {
                    self.set.notes.push(origin);
                }
                self.save_settings();
                self.hear_notes(self.active);
                if crate::note::off(&self.dir) {
                    self.modals.push(Modal::NotesOff);
                }
            }
            Ev::WinNotes => {
                #[cfg(windows)]
                let _ = std::process::Command::new("explorer.exe").arg("ms-settings:notifications").spawn();
                #[cfg(not(windows))]
                crate::shell::open_notes();
            }
            Ev::Site(id, may) => self.modals.push(Modal::Site(id, may)),
            Ev::Revoke(id, what) => {
                let t = self.index(id).map(|i| &self.tabs[i]);
                if let Some((v, o)) = t.and_then(|t| t.view.as_ref().zip(crate::note::origin(&t.url))) {
                    v.revoke(what, o);
                }
            }
            Ev::Traced => {
                paint = self.tabs[self.active].page == Page::Memory;
                if paint {
                    self.mem = engine::memory_report(self.env.as_ref());
                }
            }
            Ev::NoteForget(origin) => {
                if let Some(v) = self.tabs.iter().find_map(|t| t.view.as_ref().filter(|_| t.burn.is_none())) {
                    v.forget_notes(&origin);
                }
                self.set.notes.retain(|o| *o != origin);
                self.set.awake.retain(|d| !store::on_site(std::slice::from_ref(d), &origin));
                self.save_settings();
            }
            Ev::Note(m) => {
                paint = false;
                if !self.set.no_notes && self.set.notes.contains(&m.origin) {
                    let host = host_of(&m.origin).to_string();
                    let icon = Some(store::icon_file(&self.dir, &host)).filter(|p| p.exists());
                    let _ = crate::note::show(self.hwnd, &self.dir, m, &host, icon.as_deref());
                }
            }
            Ev::NoteAnswer(n, clicked) => {
                let goal = crate::note::answer(n, clicked);
                if let Some(crate::note::Goal::File(f)) = &goal {
                    show_file(f);
                } else if let Some(goal) = goal {
                    unsafe {
                        if IsIconic(self.hwnd).as_bool() {
                            let _ = ShowWindow(self.hwnd, SW_RESTORE);
                        }
                        let _ = SetForegroundWindow(self.hwnd);
                    }
                    if let crate::note::Goal::Tab(id) = goal {
                        if let Some(i) = self.index(id) {
                            self.activate(i);
                        }
                    }
                }
            }
            Ev::Inspector => {
                paint = false;
                // Any page can reach the DevTools windows of the same web engine.
                if let Some(v) = self.tabs[self.active].view.as_ref().or_else(|| self.tabs.iter().find_map(|t| t.view.as_ref())) {
                    v.dress_tools();
                }
            }
            Ev::PageMore(m) => self.modals.push(Modal::PageMenu(0, m)),
            Ev::PagePick(ask, pick) => {
                // Paste and the like go to the box that had the focus before the menu took it.
                if let Some(v) = &self.tabs[self.active].view {
                    v.focus();
                }
                ask.pick(pick);
            }
            Ev::CloseSide(id, after) => {
                let gone = self.beside(id, after);
                if gone.contains(&self.tabs[self.active].id) {
                    if let Some(i) = self.index(id) {
                        self.activate(i);
                    }
                }
                self.shut(&gone);
            }
            Ev::Duplicate(id) => {
                if let Some(i) = self.index(id) {
                    let t = &self.tabs[i];
                    let u = t.page.info().map_or(t.url.clone(), |p| p.1.into());
                    let burn = t.burn;
                    self.open_with(&u, burn);
                }
            }
            Ev::Mute(id) => {
                if let Some(i) = self.index(id) {
                    let t = &mut self.tabs[i];
                    t.muted = !t.muted;
                    if let Some(v) = &t.view {
                        v.mute(t.muted);
                    }
                }
            }
            Ev::GroupMenu(id) => {
                if self.index(id).is_some() {
                    self.modals.push(Modal::GroupMenu(id));
                }
            }
            Ev::Pin(id) => {
                if let Some(i) = self.index(id) {
                    self.tabs[i].pinned = !self.tabs[i].pinned;
                    if self.tabs[i].pinned {
                        self.tabs[i].group = 0;
                    }
                    self.reorder();
                    self.save_all();
                }
            }
            Ev::Group(id, g) => {
                if let Some(i) = self.index(id) {
                    self.tabs[i].group = if self.tabs[i].group == g { 0 } else { g };
                    if self.tabs[i].group != 0 {
                        self.tabs[i].pinned = false;
                    }
                    self.reorder();
                    self.save_all();
                }
            }
            Ev::NewGroup(id) => {
                if let Some(i) = self.index(id) {
                    let color = (self.groups.len() % 6) as u8 + 1;
                    let name = trf("Grup {}", &[&(self.groups.len() + 1)]);
                    self.groups.push(store::Group { color, name, collapsed: false });
                    self.tabs[i].group = self.groups.len() as u8;
                    self.tabs[i].pinned = false;
                    self.reorder();
                    self.save_all();
                }
            }
            Ev::Recolor(g, c) => {
                if let Some(info) = self.groups.get_mut(g as usize - 1) {
                    info.color = c;
                    self.save_all();
                }
            }
            Ev::Collapse(g) => {
                let collapsing = self.groups.get(g as usize - 1).is_some_and(|i| !i.collapsed);
                if collapsing && self.tabs[self.active].group == g {
                    match (0..self.tabs.len()).find(|&j| self.tabs[j].group != g) {
                        Some(j) => self.activate(j),
                        None => return,
                    }
                }
                if let Some(info) = self.groups.get_mut(g as usize - 1) {
                    info.collapsed = collapsing;
                    self.save_all();
                }
            }
            Ev::RenameGroup(g) => self.open_rename(g),
            Ev::ProfileMenu => self.modals.push(Modal::ProfileMenu),
            Ev::SwitchProfile(name) => self.switch_profile(&name),
            Ev::NewProfile => self.open_new_profile(),
            Ev::OpenMark(u) => self.navigate(&u),
            Ev::OpenNew(u) => {
                if self.set.torrent_links && crate::torrent::is_link(&u) {
                    let input = if u.trim_start().get(..7).is_some_and(|s| s.eq_ignore_ascii_case("magnet:")) { crate::torrent::Input::Magnet(u) } else { crate::torrent::Input::Url(u) };
                    self.add_torrent(input);
                } else {
                    // Match the regular new-tab path exactly, then load the requested address in that tab.
                    let i = self.add_tab(&u, "");
                    self.activate(i);
                }
            }
            Ev::MarkDir(f) => {
                self.mark_dir = f;
                self.clear_seek();
                self.scroll = 0;
                self.open_page(Page::Bookmarks);
            }
            Ev::MoveMenu(i) => self.modals.push(Modal::MoveMenu(i)),
            Ev::MoveMark(i, f) => {
                if self.marks.get(i).is_some_and(|m| m.folder != f) {
                    store::move_mark(&mut self.marks, i, f);
                    self.save_marks();
                }
            }
            Ev::FolderNew(i) => {
                self.mark_for = i;
                self.open_name(ui::FOLDER_NEW, "");
            }
            Ev::FolderRename(i) => {
                if let Some(f) = self.marks.get(i).map(|m| m.folder.clone()) {
                    self.mark_for = i;
                    self.open_name(ui::FOLDER_NAME, &f);
                }
            }
            Ev::FolderOpen(f) => {
                // Limited so that a large folder does not open hundreds of tabs at once.
                let l: Vec<String> = self.marks.iter().filter(|m| m.folder == f).take(20).map(|m| m.url.clone()).collect();
                l.iter().for_each(|u| self.open_new(u));
            }
            Ev::FolderFree(f) => {
                self.marks.iter_mut().filter(|m| m.folder == f).for_each(|m| m.folder.clear());
                self.save_marks();
            }
            Ev::FolderAsk(f) => self.modals.push(Modal::AskFolder(f)),
            Ev::FolderDel(f) => {
                self.marks.retain(|m| m.folder != f);
                self.save_marks();
            }
            Ev::DelBookmark(i) => {
                if i < self.marks.len() {
                    self.marks.remove(i);
                    self.save_marks();
                }
            }
            Ev::DelHistory(i) => {
                let n = self.history.len();
                if i < n {
                    self.history.remove(n - 1 - i);
                    self.history_dirty = true;
                    self.save_all();
                }
            }
            Ev::Wallpaper(w) => {
                self.set.wallpaper = w;
                self.wall = None;
                self.save_settings();
            }
            Ev::PickedImage(p) => self.use_image(p),
            Ev::ClearHistory => {
                self.history.clear();
                self.history_dirty = true;
                // The zoom list names sites too.
                if !std::mem::take(&mut self.zooms).is_empty() {
                    self.save_zooms();
                }
                self.closed.clear();
                self.scroll = 0;
                self.save_all();
            }
            Ev::ClearData => match self.tabs.iter().filter(|t| t.burn.is_none()).find_map(|t| t.view.as_ref()) {
                Some(v) => {
                    v.clear_data();
                    self.modals.push(Modal::Msg(tr("Cookie, cache, dan data situs dihapus.").into()));
                }
                None => self.modals.push(Modal::Msg(tr("Buka satu situs dulu, lalu coba lagi. Mesin web sedang tidak menyala.").into())),
            },
            Ev::Cmd(c) => self.command(c),
            Ev::Go(t) => {
                if self.set.torrent_links && crate::torrent::is_link(&t) {
                    let input = if t.trim_start().get(..7).is_some_and(|s| s.eq_ignore_ascii_case("magnet:")) { crate::torrent::Input::Magnet(t) } else { crate::torrent::Input::Url(t) };
                    self.add_torrent(input);
                } else {
                    let u = store::resolve(&t, self.set.search_base());
                    self.open_new(&u);
                }
            }
            Ev::Size(min) => {
                self.minimized = min;
                if min && !self.asking() {
                    self.close_pop();
                }
                self.cur().seen = Instant::now();
                if self.newtab_dialog {
                    if min {
                        unsafe {
                            let _ = ShowWindow(self.engine_popup, SW_HIDE);
                            let _ = ShowWindow(self.popup, SW_HIDE);
                        }
                    } else {
                        self.resize_newtab_dialog();
                        unsafe {
                            let _ = ShowWindow(self.popup, SW_SHOW);
                            let _ = ShowWindow(self.dialog_edit, SW_SHOW);
                            let _ = SetFocus(Some(self.dialog_edit));
                        }
                    }
                } else {
                    self.hide_suggest();
                }
                // The window was minimized: nothing is visible, so put the tabs to sleep at once and release their
                // memory, which keeps Gennium light while working in other applications. sync() first so that the
                // view is hidden (required by TrySuspend), only then suspend.
                if min {
                    self.sync();
                    self.sleep_all_now();
                } else {
                    self.ext_msg(); // installations that finished while the window was minimized
                }
            }
            Ev::Moved => {
                if self.newtab_dialog {
                    if !self.minimized { self.resize_newtab_dialog(); }
                } else {
                    self.hide_suggest();
                }
                if let Some(v) = &self.cur().view {
                    v.moved();
                }
                paint = false;
            }
            Ev::Dpi(d) => {
                self.screen_dpi = d as i32;
                self.rescale();
            }
            Ev::Focus => {
                // The user may have just returned from Windows settings.
                self.is_default = crate::shell::is_default();
                if self.cur().page == Page::Web && !self.minimized {
                    if let Some(v) = &self.cur().view {
                        v.focus();
                    }
                }
                paint = false;
            }
            Ev::Save => {
                self.save_all();
                self.save_carbon();
            }
            Ev::Tick => {
                self.ask_update();
                self.look_exts();
                paint = self.tick();
                self.close_shop();
            }
            Ev::Update => self.update_msg(),
            Ev::SceneReady => {
                if let Some((key, w, h, px)) = self.painting.take().and_then(|r| r.try_recv().ok()) {
                    let dc = unsafe { GetDC(Some(self.hwnd)) };
                    self.wall = Some((key, Surface::from_pixels(dc, &px, w, h)));
                    unsafe { ReleaseDC(Some(self.hwnd), dc) };
                }
            }
            Ev::MouseDown(x, y, b) => {
                let overlay = self.arc_overlay_contains(x, y);
                self.mouse_down(x, y, b);
                if overlay && self.set.arc.hidden {
                    self.arc_overlay_invalidate();
                    paint = false;
                }
            }
            Ev::MouseUp(x, y) => {
                let overlay = self.arc_overlay_contains(x, y);
                self.mouse_up(x, y);
                if overlay && self.set.arc.hidden {
                    self.arc_overlay_invalidate();
                    paint = false;
                }
            }
            Ev::MouseMove(x, y, left) => paint = self.mouse_move(x, y, left),
            Ev::MouseLeave => {
                self.side_hover(false);
                let old = self.hover.take();
                if self.set.arc.hidden
                    && matches!(
                        old,
                        Some(
                            Hit::Arc(_)
                                | Hit::Menu
                                | Hit::Omni
                                | Hit::Lock
                                | Hit::Tool(_)
                                | Hit::Back
                                | Hit::Forward
                                | Hit::Reload
                                | Hit::NewTab
                                | Hit::Star
                                | Hit::Translate
                                | Hit::Media
                        )
                    )
                {
                    self.arc_overlay_invalidate();
                    paint = false;
                } else {
                    paint = old.is_some();
                }
            }
            Ev::ArcRenameCommit => {
                #[cfg(windows)]
                self.arc_inline_finish(true);
            }
            Ev::ArcRenameCancel => {
                #[cfg(windows)]
                self.arc_inline_finish(false);
            }
            Ev::ArcRenameTyping => {
                #[cfg(windows)]
                self.arc_inline_typed();
                paint = false;
            }
            Ev::Pip(id, on, off) => {
                if let Some(i) = self.index(id) {
                    self.tabs[i].pip = on;
                }
                if !on && !off {
                    self.modals.push(Modal::Msg(tr("Tidak ada video yang bisa dipindah di halaman ini. Putar videonya dulu, lalu coba lagi.").into()));
                }
            }
            Ev::Import(f) => self.import(&f),
            Ev::ImportFile => self.modals.push(Modal::ImportFile),
            Ev::PassFile(f) => match std::fs::read(&f).ok().and_then(|b| crate::passwords::read(&b)) {
                Some((v, skipped)) if !v.is_empty() => self.modals.push(Modal::AskPass(v, skipped)),
                _ => self.modals.push(Modal::Msg(tr("Tidak ada kata sandi situs di berkas itu. Pakai berkas CSV hasil ekspor kata sandi dari browser atau pengelola kata sandi.").into())),
            },
            Ev::PassGo(v) => {
                if self.dl_running() {
                    self.modals.push(Modal::Msg(tr("Tunggu unduhan selesai dulu, lalu coba lagi.").into()));
                } else {
                    self.pass_in = Some(v);
                    self.restart_engine();
                }
            }
            Ev::ExportMarks(f) => {
                let m = match std::fs::write(&f, crate::shell::to_html(&self.marks)) {
                    Ok(_) => trf("{} bookmark disimpan ke berkas.", &[&self.marks.len()]),
                    Err(e) => format!("{}\n\n{e}", tr("Bookmark gagal disimpan ke berkas.")),
                };
                self.modals.push(Modal::Msg(m));
            }
            Ev::DataOut(f) => self.data_out(&f),
            Ev::DataIn(f) => self.data_in(&f),
            Ev::DataGo(m) => self.data_go(*m),
            Ev::Ext(e) => self.ext_event(e),
            Ev::ExtMsg => self.ext_msg(),
            Ev::InstallCrx(id) => self.fetch_ext(id),
            Ev::TrReq(id, _) if !self.set.tr_quick && !self.index(id).is_some_and(|i| self.tabs[i].tr_asked) => paint = false,
            Ev::TrReq(id, raw) => {
                let v = serde_json::from_str::<serde_json::Value>(&raw).unwrap_or_default();
                if v["kind"] == "state" {
                    if let Some(i) = self.index(id) {
                        self.tabs[i].translated = v["on"] == true;
                        self.tabs[i].translating = v["busy"] == true;
                    }
                } else {
                    let (tx, hwnd) = (self.tr_tx.clone(), self.hwnd.0 as isize);
                    std::thread::spawn(move || {
                        if let Some(reply) = crate::translate::handle_req(&raw) {
                            let _ = tx.send((id, reply));
                            let _ = unsafe { PostMessageW(Some(HWND(hwnd as _)), WM_TRANSLATE, WPARAM(0), LPARAM(0)) };
                        }
                    });
                    paint = false;
                }
            }
            Ev::TrMsg => {
                while let Ok((id, reply)) = self.tr_rx.try_recv() {
                    if let Some(v) = self.index(id).and_then(|i| self.tabs[i].view.as_ref()) {
                        v.post_msg(&reply);
                    }
                }
                paint = false;
            }
            Ev::SuggestMsg => {
                while let Ok((id, results)) = self.suggest_rx.try_recv() {
                    if self.newtab_dialog && id == self.suggest_request {
                        self.sugg = results.into_iter().take(7).map(|text| Bookmark {
                            url: store::search(&text, self.set.search_base()), title: text, ..Default::default()
                        }).take(5).collect();
                        self.resize_newtab_dialog();
                        let _ = unsafe { InvalidateRect(Some(self.popup), None, false) };
                    }
                }
            }
            Ev::TrPage => {
                let t = &mut self.tabs[self.active];
                match &t.view {
                    Some(v) if t.page == Page::Web && t.url.starts_with("http") => {
                        t.tr_asked = true;
                        v.translate_page(&self.set.tr_lang)
                    }
                    _ => self.modals.push(Modal::Msg(tr("Buka halaman web dulu untuk memakai fitur ini.").into())),
                }
            }
            Ev::TrRestore => {
                if let Some(v) = self.cur().view.as_ref() {
                    v.translate_restore();
                }
            }
            Ev::TrQuick => {
                self.set.tr_quick = !self.set.tr_quick;
                self.save_settings();
                self.sync_translate_cfg();
            }
            Ev::TrLang(code) => {
                self.set.tr_lang = code;
                self.save_settings();
                self.sync_translate_cfg();
                self.handle(Ev::TrPage);
            }
            Ev::LoadCrx if !self.private => self.modals.push(Modal::LoadCrx),
            Ev::LoadCrx => {}
            Ev::LoadFolder if !self.private => self.modals.push(Modal::LoadFolder),
            Ev::LoadFolder => {}
            Ev::FolderPicked(path) => self.open_ext_folder(path),
            Ev::DownloadDir(path) => {
                // The usual folder is kept as "none chosen", so that it follows Windows when Downloads moves.
                self.set.downloads = if path == crate::media::default_dir() { String::new() } else { path.display().to_string() };
                self.save_settings();
                if let Some(v) = self.tabs.iter().find_map(|t| t.view.as_ref()) {
                    v.download_dir(&self.set.downloads); // applies to every tab
                }
            }
            Ev::TorrentPick => self.modals.push(Modal::TorrentFile),
            Ev::TorrentClipboard => {
                let link = store::one_line(&crate::clip_text(self.hwnd));
                self.handle(Ev::TorrentAddMagnet(link));
            }
            Ev::TorrentAddMagnet(link) => {
                if link.trim_start().to_ascii_lowercase().starts_with("magnet:") {
                    self.add_torrent(crate::torrent::Input::Magnet(link));
                } else {
                    self.modals.push(Modal::Msg("Clipboard does not contain a magnet link.".into()));
                }
            }
            Ev::TorrentAddPath(path) => self.add_torrent(crate::torrent::Input::File(path)),
            Ev::TorrentLink(url) => {
                let input = if url.trim_start().get(..7).is_some_and(|s| s.eq_ignore_ascii_case("magnet:")) { crate::torrent::Input::Magnet(url) } else { crate::torrent::Input::Url(url) };
                self.add_torrent(input);
            }
            Ev::DlClear(action) => self.dl_clear_action(action),
            Ev::CrxPicked(path) => self.open_crx(path),
            Ev::WheelAt(d, x, y) if self.downloads_sidebar && self.download_panel_contains(x, y) => {
                self.downloads_scroll = if d > 0 { self.downloads_scroll.saturating_sub(1) } else { self.downloads_scroll.saturating_add(1) };
            }
            Ev::WheelAt(d, x, y) if self.arc_contains(x, y) => {
                self.arc_wheel(d);
                if self.set.arc.hidden {
                    self.arc_overlay_invalidate();
                    paint = false;
                }
            }
            Ev::WheelAt(d, x, y) if self.over_side_at(x, y) => self.side_scroll -= d * self.s(74) / 120,
            Ev::WheelAt(d, _, _) => self.scroll = (self.scroll - d * self.s(90) / 120).clamp(0, self.scroll_max),
            Ev::Scroll(k) if self.cur().page != Page::Web => {
                let page = (self.content.bottom - self.content.top - self.s(70)).max(self.s(60));
                let to = match VIRTUAL_KEY(k) {
                    VK_HOME => 0,
                    VK_END => self.scroll_max,
                    VK_PRIOR => self.scroll - page,
                    VK_NEXT => self.scroll + page,
                    VK_UP => self.scroll - self.s(60),
                    _ => self.scroll + self.s(60),
                };
                self.scroll = to.clamp(0, self.scroll_max);
            }
            Ev::Scroll(_) => paint = false,
            Ev::Seek => {
                let t = win_text(self.seek_box);
                if t != self.seek {
                    self.seek = t;
                    self.scroll = 0;
                }
            }
            Ev::SeekFocus if self.seek_shown() => {
                self.focus_seek();
                unsafe { SendMessageW(self.seek_box, 0x00B1 /* EM_SETSEL */, Some(WPARAM(0)), Some(LPARAM(-1))) };
            }
            Ev::SeekFocus => paint = false,
            Ev::SeekOpen if self.cur().page == Page::Store => self.beyond_shop(),
            Ev::SeekOpen => {
                if !self.seek.trim().is_empty() && self.row_count() > 0 {
                    self.row_click(0);
                }
            }
            Ev::SeekClear => {
                // The first press empties the box, the second one leaves it.
                if self.seek.is_empty() {
                    let _ = unsafe { SetFocus(Some(self.hwnd)) };
                }
                self.clear_seek();
                self.scroll = 0;
            }
            Ev::UrlTyped => {
                self.typed = true;
                let t = self.edit_text();
                if self.newtab_dialog {
                    self.sugg.clear();
                    let q = t.trim().to_lowercase();
                    self.newtab_visits = if q.is_empty() { Vec::new() } else {
                        self.history.iter().rev()
                            .filter(|v| v.url.to_lowercase().contains(&q) || v.title.to_lowercase().contains(&q))
                            .fold(Vec::new(), |mut found, v| {
                                if found.len() < 3 && !found.iter().any(|b: &Bookmark| b.url == v.url) {
                                    found.push(Bookmark { url: v.url.clone(), title: v.title.clone(), ..Default::default() });
                                }
                                found
                            })
                    };
                    self.fill = None;
                    self.last_typed = t.clone();
                    self.sugg_sel = -1;
                    self.start_search_suggest(t);
                    self.resize_newtab_dialog();
                    let _ = unsafe { InvalidateRect(Some(self.popup), None, false) };
                    return;
                }
                self.sugg = suggest(&t, &self.marks, &self.history, 7);
                // Only after one more letter at the end: never while erasing, and not for pasted text.
                let more = t.strip_prefix(self.last_typed.as_str()).is_some_and(|x| x.chars().count() == 1);
                self.fill = if more && !self.set.no_complete { store::complete(&t, &self.marks, &self.history) } else { None };
                self.last_typed = t;
                if let Some((full, _)) = self.fill.clone() {
                    self.set_edit(&full);
                    // The added part is selected, so the next letter replaces it.
                    let _ = unsafe { SendMessageW(self.input_edit(), 0x00B1, Some(WPARAM(self.last_typed.len())), Some(LPARAM(full.len() as isize))) };
                }
                self.sugg_sel = -1;
                self.show_suggest();
                paint = false;
            }
            Ev::UrlEnter => {
                if self.newtab_dialog {
                    if self.engine_picker_open {
                        if let Some(row) = self.engine_picker_sel {
                            self.choose_newtab_engine(row);
                            return;
                        }
                    }
                    let selected = if self.sugg_sel >= 0 {
                        self.newtab_row_url(self.sugg_sel as usize)
                    } else { None };
                    let text = self.edit_text();
                    if let Some(url) = selected {
                        self.open_newtab_result(&text, url);
                    } else if !text.trim().is_empty() {
                        self.open_newtab_result(&text, String::new());
                    }
                    return;
                }
                let selected = if self.newtab_dialog && self.sugg_sel >= 0 {
                    let at = self.sugg_sel as usize;
                    if self.newtab_clip.is_some() {
                        if at == 0 { self.newtab_clip.clone() } else { self.sugg.get(at - 1).map(|b| b.url.clone()) }
                    } else { self.sugg.get(at).map(|b| b.url.clone()) }
                } else { None };
                let t = selected.clone().unwrap_or_else(|| self.edit_text());
                if !t.trim().is_empty() {
                    if !self.typed_dns(&t) {
                        let u = selected.unwrap_or_else(|| self.filled().unwrap_or_else(|| store::undecided(&t, store::resolve(&t, self.set.search_base()))));
                        self.navigate(&u);
                    }
                }
            }
            Ev::EditMenu => {
                if unsafe { GetFocus() } != self.input_edit() {
                    self.focus_url();
                }
                self.modals.push(Modal::EditMenu);
            }
            Ev::MediaFound(id, item) => {
                if self.capture_enabled[item.kind.sidebar_index()] {
                    if let Some(i) = self.index(id) {
                        crate::media::merge_item(&mut self.tabs[i].media, item);
                    }
                }
            }
            Ev::MediaPage(id, v) => {
                let Some(i) = self.index(id) else { return };
                let t = &mut self.tabs[i];
                t.media_wait = t.media_wait.saturating_sub(1);
                let (title, ua, items) = crate::media::parse_page(&v);
                let url = t.url.clone();
                let items: Vec<_> = items.into_iter().filter(|item| self.capture_enabled[item.kind.sidebar_index()]).collect();
                crate::media::enrich_from_dom(&mut t.media, if title.is_empty() { &t.title } else { &title }, &ua, &items, &url);
                for m in t.media.iter_mut().filter(|m| m.kind == crate::media::Kind::Hls && !m.probed).take(4) {
                    let Some(v) = &t.view else { break };
                    m.probed = true;
                    t.media_wait += 1;
                    let item = m.clone();
                    v.cookies_for(&m.url, move |cookie| post(Ev::MediaProbe(id, item, cookie)));
                }
                self.media_ready(id);
            }
            Ev::MediaProbe(id, item, cookie) => {
                self.media_probe(id, item.canonical.clone(), move || crate::media::probe_hls(&item, &cookie));
            }
            Ev::MediaMsg => {
                while let Ok((id, of, items)) = self.media_rx.try_recv() {
                    let Some(i) = self.index(id) else { continue };
                    let t = &mut self.tabs[i];
                    // The tab moved to another page while this was being read.
                    if t.media_wait == 0 {
                        continue;
                    }
                    t.media_wait -= 1;
                    let Some(at) = t.media.iter().position(|m| m.canonical == of) else { continue };
                    // The playlist makes room for the qualities it lists.
                    t.media.remove(at);
                    items.into_iter().for_each(|m| crate::media::merge_item(&mut t.media, m));
                    self.media_ready(id);
                }
            }
            Ev::MediaDl(item) => {
                let t = &self.tabs[self.active];
                let keep = !self.private && t.burn.is_none();
                match &t.view {
                    Some(v) => {
                        let url = item.url.clone();
                        v.cookies_for(&url, move |cookie| post(Ev::MediaGo(item, cookie, keep)));
                    }
                    None => post(Ev::MediaGo(item, String::new(), keep)),
                }
            }
            Ev::MediaGo(item, cookie, keep) if self.set.ask_dl => self.modals.push(Modal::SaveAs(Save::Media(item, cookie, keep))),
            Ev::MediaGo(item, cookie, keep) => self.dl_media(item, cookie, keep, None),
            Ev::MediaTo(item, cookie, keep, dir) => self.dl_media(item, cookie, keep, Some(dir)),
            Ev::YtResolve(url) => {
                if !crate::ytdlp::is_ytdlp_installed() || !crate::ytdlp::is_ffmpeg_installed() {
                    self.yt_status = "yt-dlp / FFmpeg not installed. Confirm the dialog to install them.".into();
                    self.modals.push(Modal::AskYtTools(crate::ytdlp::missing_tools_message()));
                    return;
                }
                self.yt_request = self.yt_request.wrapping_add(1);
                let request = self.yt_request;
                self.yt_url = url.clone();
                self.yt_status = "Fetching available formats…".into();
                self.yt_formats.clear();
                self.yt_selected.clear();
                let (tx, hwnd_raw) = (self.lb_tx.clone(), self.hwnd.0 as isize);
                std::thread::spawn(move || {
                    let res = crate::ytdlp::resolve(&url);
                    let _ = tx.send(LbMsg::Resolved(request, url, res));
                    let _ = unsafe { PostMessageW(Some(HWND(hwnd_raw as _)), WM_LB, WPARAM(0), LPARAM(0)) };
                });
            }
            Ev::ToolsInstall => {
                if self.yt_installing { return; }
                self.yt_installing = true;
                self.yt_install_progress = Some((0.05, "Preparing runtime download…".into()));
                self.yt_status = "Installing yt-dlp & FFmpeg…".into();
                let (tx, hwnd_raw) = (self.lb_tx.clone(), self.hwnd.0 as isize);
                std::thread::spawn(move || {
                    let tx_p = tx.clone();
                    let res = crate::ytdlp::install_missing_tools_progress(move |pct, label| {
                        let _ = tx_p.send(LbMsg::InstallProgress(pct, label));
                        let _ = unsafe { PostMessageW(Some(HWND(hwnd_raw as _)), WM_LB, WPARAM(0), LPARAM(0)) };
                    });
                    let _ = tx.send(LbMsg::Installed(res));
                    let _ = unsafe { PostMessageW(Some(HWND(hwnd_raw as _)), WM_LB, WPARAM(0), LPARAM(0)) };
                });
            }
            Ev::LbMsg => {
                while let Ok(msg) = self.lb_rx.try_recv() {
                    match msg {
                        LbMsg::Resolved(request, url, result) if request == self.yt_request => {
                            self.yt_url = url;
                            match result {
                                Ok(formats) => { self.yt_status = format!("{} formats found", formats.len()); self.yt_formats = formats; }
                                Err(error) => { self.yt_status = error; self.yt_formats.clear(); }
                            }
                        }
                        LbMsg::Resolved(..) => {}
                        LbMsg::InstallProgress(pct, label) => {
                            self.yt_install_progress = Some((pct.clamp(0.0, 1.0), label));
                        }
                        LbMsg::Installed(result) => {
                            self.yt_installing = false;
                            self.yt_install_progress = None;
                            match result {
                                Ok(msg) => {
                                    self.yt_status = format!("{msg}. Fetching formats…");
                                    let url = self.tabs[self.active].url.clone();
                                    if url.starts_with("http://") || url.starts_with("https://") {
                                        self.handle(Ev::YtResolve(url));
                                    }
                                }
                                Err(err) => {
                                    self.yt_status = format!("Install failed: {err}");
                                    self.modals.push(Modal::Msg(format!("Failed to install yt-dlp / FFmpeg:\n\n{err}")));
                                }
                            }
                        }
                        LbMsg::Updated(msg) => {
                            self.yt_notice = Some(msg.clone());
                            self.modals.push(Modal::Msg(msg));
                        }
                        LbMsg::Thumb(url, bytes) => {
                            let img = bytes.and_then(|b| Image::from_bytes(&b));
                            self.media_thumbs.insert(url, img);
                        }
                    }
                }
            }
            Ev::Tool(i) => {
                self.set.tools = if i == ui::TOOL_RESET { store::TOOLS_DEFAULT } else { self.set.tools ^ 1 << i };
                if self.tool(ui::CARBON) {
                    self.tabs.iter().filter_map(|t| t.view.as_ref()).for_each(|v| v.count_traffic());
                }
                self.save_settings();
            }
            Ev::HomePart(i) => {
                self.set.home = if i == ui::TOOL_RESET { store::HOME_DEFAULT } else { self.set.home ^ 1 << i };
                self.save_settings();
            }
            Ev::Awake(url) => {
                if store::on_site(&self.set.awake, &url) {
                    self.set.awake.retain(|d| !store::on_site(std::slice::from_ref(d), &url));
                } else {
                    self.keep_awake(&url);
                }
                self.save_settings();
            }
            Ev::EditDo(m) => unsafe {
                let edit = self.input_edit();
                let _ = SetFocus(Some(edit));
                // Sent through the queue: the box answers with EN_CHANGE, which needs this App.
                let all = m == 0x00B1; // EM_SETSEL
                let _ = PostMessageW(Some(self.input_edit()), m, WPARAM(0), LPARAM(if all { -1 } else { 0 }));
            },
            Ev::PasteGo => {
                let t = store::one_line(&crate::clip_text(self.hwnd));
                if !t.is_empty() {
                    self.set_edit(&t);
                    self.typed = true;
                    self.handle(Ev::UrlEnter);
                }
            }
            Ev::UrlRetype => {
                self.unfill();
                paint = false;
            }
            Ev::UrlEsc => {
                if self.newtab_dialog {
                    if self.engine_picker_open {
                        self.engine_picker_open = false;
                        self.engine_picker_sel = None;
                        self.engine_picker_hover = None;
                        let _ = unsafe { ShowWindow(self.engine_popup, SW_HIDE) };
                        return;
                    }
                    self.close_newtab_dialog(true);
                    return;
                }
                self.unfill();
                if self.sugg.is_empty() {
                    self.typed = false;
                    self.shown_url.1 = "\0".into();
                    self.sync();
                    if self.cur().page != Page::Home {
                        self.focus_content();
                    }
                }
                self.hide_suggest();
            }
            Ev::UrlArrow(d) => {
                if self.newtab_dialog && self.engine_picker_open {
                    let count = self.newtab_engine_count();
                    if count > 0 {
                        let base = self.engine_picker_sel.unwrap_or_else(|| self.active_newtab_engine());
                        let next = (base as i32 + d).rem_euclid(count as i32) as usize;
                        self.engine_picker_sel = Some(next);
                        if next < self.engine_picker_scroll {
                            self.engine_picker_scroll = next;
                        } else if next >= self.engine_picker_scroll + NEWTAB_ENGINE_VISIBLE {
                            self.engine_picker_scroll = next + 1 - NEWTAB_ENGINE_VISIBLE;
                        }
                        self.place_engine_picker();
                    }
                } else {
                    let count = if self.newtab_dialog { self.newtab_row_count() } else { self.sugg.len() as i32 };
                    if count > 0 {
                        let n = count;
                        self.sugg_sel = if self.sugg_sel < 0 && d < 0 { n - 1 } else { (self.sugg_sel + d).rem_euclid(n) };
                        if self.newtab_dialog {
                            if let Some(u) = self.newtab_row_url(self.sugg_sel as usize) {
                                self.set_edit(&u);
                                unsafe { SendMessageW(self.input_edit(), 0x00B1, Some(WPARAM(u.len())), Some(LPARAM(u.len() as isize))); }
                            }
                            unsafe { let _ = InvalidateRect(Some(self.popup), None, false); }
                        } else {
                            let u = self.sugg[self.sugg_sel as usize].url.clone();
                            self.set_edit(&u);
                            unsafe { SendMessageW(self.input_edit(), 0x00B1, Some(WPARAM(u.len())), Some(LPARAM(u.len() as isize))); }
                        }
                    }
                }
                paint = false;
            }
            Ev::UrlFocus => {
                let full = self.current_address();
                if !self.typed && !full.is_empty() {
                    self.set_edit(&full);
                    unsafe { SendMessageW(self.input_edit(), 0x00B1 /* EM_SETSEL */, Some(WPARAM(0)), Some(LPARAM(-1))) };
                }
                paint = false;
            }
            Ev::UrlBlur => {
                self.hide_suggest();
                let full = self.current_address();
                if !self.typed {
                    self.set_edit(&self.address_display(&full));
                }
            }
            Ev::SuggestClick(y) => {
                let i = (y / self.s(ui::SUGG_ROW)).max(0) as usize;
                if let Some(b) = self.sugg.get(i) {
                    let u = b.url.clone();
                    self.navigate(&u);
                }
            }
            // Where to save it has been answered when this is only another try.
            #[cfg(windows)]
            Ev::DlAsk(a) if self.dl_again(a.op()).is_some() => {
                let to = self.dl_again(a.op()).map(|n| self.dl_path(n));
                a.answer(to.as_deref());
            }
            Ev::DlAsk(a) => self.modals.push(Modal::SaveAs(Save::File(a))),
            Ev::Zoomed(id) => {
                if let Some(i) = self.index(id) {
                    if self.tabs[i].zoom_due {
                        self.fit_zoom(i);
                    } else {
                        self.keep_zoom(i);
                    }
                }
                paint = false;
            }
            Ev::DlNew(id, op) => {
                self.dl_new(id, op);
                // A download link is not a page: the address returns to the page being shown.
                if let Some(i) = self.index(id) {
                    let src = self.tabs[i].view.as_ref().map(|v| v.source()).unwrap_or_default();
                    if src.starts_with("http") || src.starts_with("file") {
                        self.tabs[i].url = src;
                    } else if self.set.open_new_downloads {
                        if self.set.dl_sidebar_default {
                            self.downloads_sidebar = true;
                            self.downloads_tab = 2;
                            self.downloads_history = false;
                        } else {
                            self.tabs[i].page = Page::Downloads;
                        }
                    }
                }
            }
            Ev::SideTick => {
                let _ = unsafe { KillTimer(Some(self.hwnd), 5) };
                if !self.side_hot && self.side_open && (POP_OPEN.get() || self.pressed.is_some()) {
                    // A menu of the panel is open, or a tab is being dragged: wait.
                    unsafe { SetTimer(Some(self.hwnd), 5, 260, None) };
                    return;
                }
                paint = self.side_open != self.side_hot;
                self.side_open = self.side_hot;
            }
            Ev::WebBack(x, y) => {
                // While the tab has history, the web engine goes back. Once it runs out, do the same as the Back
                // button.
                let a = self.content;
                let t = &self.tabs[self.active];
                let inside = x >= a.left && x < a.right && y >= a.top && y < a.bottom;
                if inside && t.page == Page::Web && !t.back && !t.creating {
                    self.command(Cmd::Back);
                }
            }
            Ev::DlTick => {
                self.dl_poll();
                self.dl_fade();
                for notice in self.torrents.take_notices() { self.modals.push(Modal::Msg(notice)); }
                paint = !self.minimized;
            }
            Ev::Dom(id) => {
                if let Some(i) = self.index(id) {
                    self.tabs[i].translated = false;
                    self.tabs[i].translating = false;
                }
                if let Some(v) = self.index(id).and_then(|i| self.tabs[i].view.as_ref()) {
                    v.paper(0xffffff);
                }
                paint = false;
            }
            Ev::Peek => {
                let mut p = POINT::default();
                let mut r = RECT::default();
                unsafe {
                    let _ = GetCursorPos(&mut p);
                    let _ = ScreenToClient(self.hwnd, &mut p);
                    let _ = GetClientRect(self.hwnd, &mut r);
                }
                let typing = unsafe { GetFocus() } == self.edit;
                let inside = p.x >= 0 && p.x < r.right;
                let want = inside && p.y >= 0 && (p.y <= 1 || self.peek && p.y < self.chrome_h() + self.s(24))
                    || self.peek && (typing || self.pop.is_some());
                paint = want != self.peek;
                self.peek = want;
            }
            Ev::Key(k) => match VIRTUAL_KEY(k) {
                VK_RIGHT if lang::rtl() => self.intro_go(1),
                VK_RETURN | VK_RIGHT => self.intro_go(0),
                VK_LEFT => self.intro_go(!lang::rtl() as _),
                _ => paint = false,
            },
            Ev::Anim => self.step(),
            Ev::Theme => {
                paint = self.set.mode == 0 && crate::system_dark() != self.dark;
                if paint {
                    self.apply_mode();
                }
            }
            Ev::Douse => {
                let mut n = 0;
                for t in self.tabs.iter_mut().filter(|t| t.can_sleep(&self.set.awake)) {
                    if let Some(v) = &mut t.view {
                        v.suspend();
                        n += 1;
                    }
                }
                // Those that slept already still take memory here.
                #[cfg(not(windows))]
                for t in self.tabs.iter_mut().filter(|t| t.view.as_ref().is_some_and(|v| v.suspended)) {
                    n += !t.going as i32;
                    t.going = true;
                }
                self.doused = Some((self.mem_total(), if n == 0 { Some(0) } else { None }, Instant::now()));
            }
            Ev::Section(i) => {
                self.section = i;
                self.clear_seek();
                self.scroll = 0;
                self.open_page(Page::Settings);
            }
            Ev::Refuel(id) => {
                let end = self.fuse();
                if let Some(i) = self.index(id) {
                    self.tabs[i].burn = Some(end);
                }
            }
            Ev::PickImage => self.modals.push(Modal::PickImage),
            Ev::ForceQuit => {
                self.dl_guard(None);
                self.save_all();
                self.modals.push(Modal::Destroy);
            }
            Ev::PopMove(x, y) => {
                self.pop_move(x, y);
                paint = false;
            }
            Ev::PopClick(x, y) => self.pop_click(x, y),
            Ev::DialogClick(x, y) => self.newtab_dialog_click(x, y),
            Ev::EnginePickerClick(row) => self.choose_newtab_engine(row),
            Ev::EnginePickerWheel(delta) => self.newtab_engine_wheel(delta),
            Ev::EnginePickerHover(row) => {
                if self.engine_picker_hover != row {
                    self.engine_picker_hover = row;
                    let _ = unsafe { InvalidateRect(Some(self.engine_popup), None, false) };
                }
                paint = false;
            }
            Ev::DialogClose => self.close_newtab_dialog(false),
            Ev::PopKey(k) => {
                self.pop_key(k);
                paint = false;
            }
            Ev::PopBlur => {
                // Ignore stale news when another menu is already open. A question does not disappear just because
                // the user switched to another application.
                let fg = unsafe { GetForegroundWindow() };
                let mut pid = 0;
                unsafe { GetWindowThreadProcessId(fg, Some(&mut pid)) };
                let away = pid != std::process::id();
                if fg != self.menu && !(away && self.asking()) {
                    self.close_pop();
                }
                paint = false;
            }
        }
        self.sync();
        self.drive();
        if paint {
            let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
        }
    }

    /// Turn the animation timer on or off as needed.
    fn drive(&mut self) {
        self.side_timers();
        let ms = match self.moving() {
            false => 0,
            true if self.easing() => 15,
            true => 33, // only the loading circle: 30 frames per second is enough
        };
        if ms != self.anim_ms {
            self.anim_ms = ms;
            unsafe {
                if ms == 0 {
                    let _ = KillTimer(Some(self.hwnd), 2);
                } else {
                    SetTimer(Some(self.hwnd), 2, ms, None);
                }
            }
        }
    }

    /// Timers that only run when needed: downloads (3) and peeking in full screen (4).
    fn side_timers(&mut self) {
        #[cfg(windows)]
        self.arc_corner_timer();
        let want = (self.dl_moving(), self.user_full);
        for (id, ms, on, was) in [(3, 250, want.0, self.timers.0), (4, 120, want.1, self.timers.1)] {
            unsafe {
                if on && !was {
                    SetTimer(Some(self.hwnd), id, ms, None);
                } else if was && !on {
                    let _ = KillTimer(Some(self.hwnd), id);
                }
            }
        }
        self.timers = want;
    }

    fn fuse(&self) -> Instant {
        Instant::now() + Duration::from_secs(self.set.burn_min * 60)
    }

    fn view_ready(&mut self, id: u64, r: windows::core::Result<engine::Ctl>) {
        let i = self.index(id);
        let ctl = match r {
            Ok(c) if id == engine::POP_ID => return self.ext_view(c),
            Ok(c) => c,
            Err(e) => {
                if let Some(i) = i {
                    self.view_failed(i, &e);
                }
                return;
            }
        };
        let (Some(i), Some(env)) = (i, &self.env) else {
            let _ = unsafe { ctl.Close() }; // the tab was closed while the engine was still being prepared
            return;
        };
        match View::new(ctl, env, id) {
            Ok(mut v) => {
                let web = self.web_rect();
                crate::inspeksi::watch(v.process());
                v.download_dir(&self.set.downloads);
                v.bounds(web);
                v.show(false);
                let t = &mut self.tabs[i];
                v.mute(t.muted);
                let normal = t.burn.is_none();
                let url = t.url.clone();
                t.creating = false;
                t.shown = false;
                t.view = Some(v);
                // Extensions are prepared before the first page loads.
                if normal && (!std::mem::replace(&mut self.ext_synced, true) || self.has_stale()) {
                    self.sync_exts();
                }
                self.arm_scripts();
                if self.tool(ui::CARBON) {
                    self.tabs.iter().filter_map(|t| t.view.as_ref()).for_each(|v| v.count_traffic());
                }
                let fresh = self.blocker.take().and_then(|b| b.join().ok()).flatten() == Some(true);
                let t = &mut self.tabs[i];
                if let Some(v) = &t.view {
                    v.use_blocker(fresh);
                    #[cfg(not(windows))]
                    match t.kept.take() {
                        Some((u, k)) if u == url => v.revive(k),
                        _ => v.first(id, &url),
                    }
                    #[cfg(windows)]
                    v.first(id, &url);
                }
                if i == self.active && t.page == Page::Web && unsafe { GetFocus() } != self.edit {
                    self.focus_content();
                }
            }
            Err(e) => self.view_failed(i, &e),
        }
    }

    fn command(&mut self, c: Cmd) {
        if c == Cmd::Reload && self.cur().err.is_some() {
            if self.cur().view.as_ref().is_some_and(|v| v.to_form()) {
                return;
            }
            let u = self.cur().url.clone();
            self.navigate(&u);
            return;
        }
        if self.intro.is_some() && !matches!(c, Cmd::Quit | Cmd::Fullscreen | Cmd::Unfull) {
            return;
        }
        let n = self.tabs.len();
        match c {
            Cmd::NewTab => {
                self.open_newtab_dialog();
            }
            Cmd::Burn => {
                let i = self.add_tab(own!("home"), "");
                self.tabs[i].burn = Some(self.fuse());
                self.activate(i);
            }
            Cmd::CloseTab => self.close(self.active, false),
            Cmd::Reopen => {
                if let Some((u, _)) = self.closed.pop() {
                    self.open_new(&u);
                }
            }
            Cmd::NextTab => self.activate((self.active + 1) % n),
            Cmd::PrevTab => self.activate((self.active + n - 1) % n),
            Cmd::TabN(8) => self.activate(n - 1),
            Cmd::TabN(i) => {
                if i < n {
                    self.activate(i);
                }
            }
            Cmd::FocusUrl => {
                if self.set.arc.enabled && self.set.arc.hidden { self.arc_toggle(); self.sync(); }
                if self.user_full {
                    self.user_full = false;
                    self.sync();
                }
                self.focus_url();
            }
            Cmd::Reload => {
                let t = self.cur();
                match (t.page, &t.view) {
                    (Page::Web, Some(v)) if t.loading => v.stop(),
                    (Page::Web, Some(v)) => v.reload(),
                    _ => self.entered_page(),
                }
            }
            Cmd::Back => {
                let t = self.cur();
                if t.page == Page::Web {
                    match &t.view {
                        Some(v) if t.back => v.back(),
                        _ => {
                            t.page = Page::Home;
                            self.focus_content();
                        }
                    }
                } else if t.page != Page::Home {
                    t.page = Page::Home;
                    self.focus_content();
                }
            }
            Cmd::Forward => {
                let t = self.cur();
                if t.page != Page::Web && !t.url.is_empty() {
                    t.page = Page::Web;
                    self.entered_page();
                    self.focus_content();
                } else if let Some(v) = &t.view {
                    v.forward();
                }
            }
            Cmd::Translate => {
                let on = self.tabs[self.active].translated;
                self.handle(if on { Ev::TrRestore } else { Ev::TrPage });
            }
            Cmd::Media => {
                let t = &mut self.tabs[self.active];
                match &t.view {
                    Some(_) if t.media_wait > 0 => {}
                    Some(_) if t.page == Page::Web && crate::media::refused(&t.url) => {
                        self.modals.push(Modal::Msg(tr("YouTube tidak mengizinkan unduhan, jadi Gennium tidak menyediakannya di sini.").into()));
                    }
                    Some(v) if t.page == Page::Web && t.url.starts_with("http") => {
                        t.media_wait = 1;
                        v.ask_media(t.id);
                    }
                    _ => self.modals.push(Modal::Msg(tr("Buka halaman web dulu untuk memakai fitur ini.").into())),
                }
            }
            Cmd::Home => {
                self.cur().page = Page::Home;
                self.typed = false;
                self.focus_content();
            }
            Cmd::Star => {
                let t = &self.tabs[self.active];
                if t.page == Page::Web && !self.private {
                    let b = Bookmark { url: t.url.clone(), title: t.label().into(), ..Default::default() };
                    match self.marks.iter().position(|m| m.url == b.url) {
                        Some(i) => {
                            self.marks.remove(i);
                        }
                        None => {
                            if let Some(bytes) = self.fav_bytes.get(host_of(&b.url)) {
                                let _ = std::fs::write(store::icon_file(&self.dir, host_of(&b.url)), bytes);
                            }
                            self.marks.push(b);
                        }
                    }
                    self.save_marks();
                    self.load_icons();
                }
            }
            Cmd::History => self.open_page(Page::History),
            Cmd::Bookmarks => self.open_page(Page::Bookmarks),
            Cmd::Settings => self.open_page(Page::Settings),
            #[cfg(target_os = "linux")]
            Cmd::Find => windows::host::later(crate::find_here),
            Cmd::Memory => self.open_page(Page::Memory),
            Cmd::Downloads => {
                if self.set.dl_sidebar_default {
                    self.downloads_sidebar = true;
                    self.downloads_tab = 2;
                    self.downloads_history = false;
                } else {
                    self.open_page(Page::Downloads);
                }
            }
            Cmd::Extensions => self.open_page(Page::Extensions),
            Cmd::SideTabs => {
                self.side_turn();
                self.save_settings();
            }
            Cmd::Pip | Cmd::Reader | Cmd::Print | Cmd::SavePage | Cmd::ZoomIn | Cmd::ZoomOut | Cmd::ZoomReset => {
                let dark = self.dark;
                let t = self.cur();
                match (t.page, &t.view) {
                    (Page::Web, Some(v)) => match c {
                        Cmd::Pip => v.pip(t.id),
                        Cmd::Reader => v.reader(dark),
                        Cmd::Print => v.print(),
                        Cmd::SavePage => v.save_page(),
                        Cmd::ZoomIn => v.zoom(0.1),
                        Cmd::ZoomOut => v.zoom(-0.1),
                        _ => v.zoom(0.0),
                    },
                    _ => self.modals.push(Modal::Msg(tr("Buka halaman web dulu untuk memakai fitur ini.").into())),
                }
                if matches!(c, Cmd::ZoomIn | Cmd::ZoomOut | Cmd::ZoomReset) {
                    self.keep_zoom(self.active);
                }
            }
            Cmd::Private => self.modals.push(Modal::Private),
            Cmd::ToggleBar => {
                self.set.bookmark_bar = !self.set.bookmark_bar;
                self.save_settings();
            }
            Cmd::Fullscreen => {
                if self.page_full {
                    return;
                }
                self.set_full(!self.user_full);
            }
            Cmd::Unfull => self.set_full(false),
            Cmd::Quit => self.quit(),
        }
    }

    /// Enter or leave full screen. Focus leaves the address box, which gets hidden too, so that F11 and Esc are
    /// still read.
    fn set_full(&mut self, on: bool) {
        self.user_full = on;
        self.peek = false;
        self.sync();
        match (&self.tabs[self.active].view, self.tabs[self.active].page) {
            (Some(v), Page::Web) => v.focus(),
            _ => {
                let _ = unsafe { SetFocus(Some(self.hwnd)) };
            }
        }
    }

    /// Put every tab that may sleep to sleep now (used when the window is minimized). Same rules as `can_sleep`:
    /// tabs that are pinned, audible, in PiP, downloading, or loading keep running.
    fn sleep_all_now(&mut self) {
        for t in self.tabs.iter_mut().filter(|t| t.can_sleep(&self.set.awake)) {
            if let Some(v) = &mut t.view {
                v.suspend();
            }
        }
    }

    /// Memory saver: put tabs to sleep that are neither visible nor audible.
    fn tick(&mut self) -> bool {
        dl::release_old();
        self.save_all();
        let mut changed = self.burn_out();
        if !self.minimized {
            if self.tabs[self.active].page == Page::Memory {
                engine::trace(self.env.as_ref());
            }
            self.mem = engine::memory_report(self.env.as_ref());
            // Drawing takes memory itself, and 5 seconds later a part of it is still there. A change only counts when two
            // looks agree; otherwise one drawing of the meter is the reason for the next, as long as the window is open.
            let (total, (drawn, before)) = (self.mem_total(), self.meter_at);
            let far = drawn.abs_diff(total);
            let show = far >= METER_STEP.0 && before.abs_diff(total) < METER_STEP.0 || far >= METER_STEP.1 || far > 0 && self.tabs[self.active].page == Page::Memory;
            self.meter_at = (if show { total } else { drawn }, total);
            changed |= show;
        }
        changed |= self.count_carbon(false);
        // The glow only changes on a clear shift, so that the wallpaper is not repainted back and forth.
        let level = self.heat() * 4.0;
        if (level - self.glow_at as f32).abs() > 0.65 {
            self.glow_at = level.round() as i32;
        }
        let total = self.mem_total();
        if let Some((before, saved, at)) = &mut self.doused {
            // On macOS the round before this one has let the tabs go.
            if saved.is_none() && at.elapsed() > Duration::from_millis(if cfg!(windows) { 2500 } else { 5200 }) {
                *saved = Some(before.saturating_sub(total));
                changed = true;
            } else if at.elapsed() > Duration::from_secs(12) {
                self.doused = None;
                changed = true;
            }
        }
        let over = self.set.mem_limit > 0 && total > self.set.mem_limit;
        let sleep_secs = if over { self.set.sleep_secs.min(5) } else { self.set.sleep_secs };
        let (sleep, drop_after) = (Duration::from_secs(sleep_secs), Duration::from_secs(self.set.discard_min * 60));
        let quiet = crate::shell::idle_ms() >= 700;
        #[cfg(not(windows))]
        crate::shell::watch_lock();
        for t in self.tabs.iter_mut().filter(|t| t.tidy > 0 && !t.loading) {
            // Waits until the user is idle for a moment, because the cleanup briefly pauses the page's scripts.
            if t.tidy > 1 || !quiet {
                t.tidy = (t.tidy - 1).max(1);
                continue;
            }
            t.tidy = 0;
            if let Some(v) = t.view.as_ref().filter(|v| !v.suspended) {
                v.tidy();
                t.tidied = Some(Instant::now());
            }
        }
        for (i, t) in self.tabs.iter_mut().enumerate() {
            if t.shown || t.pinned || t.audio || t.pip || t.downloads > 0 || t.loading || store::on_site(&self.set.awake, &t.url) {
                t.seen = Instant::now();
                #[cfg(not(windows))]
                {
                    t.going = false;
                }
                continue;
            }
            let idle = t.seen.elapsed();
            let Some(v) = &mut t.view else { continue };
            #[cfg(not(windows))]
            v.sync();
            if !v.suspended && idle >= sleep {
                v.suspend();
                changed = true;
            }
            if self.set.discard_min > 0 && idle >= drop_after && i != self.active {
                changed |= t.let_go();
            }
        }
        #[cfg(not(windows))]
        {
            changed |= self.lighten(over);
        }
        if self.intro.is_none() && self.tabs[self.active].page != Page::Home || self.minimized {
            self.wall = None; // the wallpaper bitmap is only kept while the start page is in use
        }
        if matches!(&self.tabs[self.active], t if t.page == Page::Home || t.page == Page::Web && t.err.is_none()) || self.minimized {
            self.sky.take();
        }
        if self.intro.is_none() && self.tabs[self.active].page != Page::Settings || self.minimized {
            self.thumbs.clear();
            self.own_thumb = None;
        }
        let m = unsafe { GetLocalTime() }.wMinute;
        if m != std::mem::replace(&mut self.minute, m) && self.tabs[self.active].page == Page::Home {
            changed = true;
        }
        changed
    }

    /// What memory each tab still takes, for a script; see `uji.rs`.
    #[cfg(feature = "uji")]
    pub fn tab_states(&self) -> String {
        let one = |t: &Tab| match &t.view {
            None => "dilepas",
            Some(v) if v.suspended && v.typed() => "tidur, ada ketikan",
            Some(v) if v.suspended => "tidur",
            _ if t.shown => "tampil",
            _ => "jalan",
        };
        self.tabs.iter().map(one).collect::<Vec<_>>().join(" | ")
    }

    /// Everything that may be asked of a tab, asked of those that sleep; see `uji.rs`.
    #[cfg(feature = "uji")]
    pub fn disturb_sleepers(&mut self) -> usize {
        let mut n = 0;
        for v in self.tabs.iter().filter_map(|t| t.view.as_ref()).filter(|v| v.suspended) {
            v.scheme();
            v.night();
            v.translate_cfg();
            v.translate_restore();
            v.still_script();
            v.mute(true);
            v.mute(false);
            v.zoom_to(1.1);
            v.zoom_to(1.0);
            v.paper(0xffffff);
            v.reader(false);
            v.ask_readable(0);
            v.ask_media(0);
            v.forget_notes("https://situs.id");
            v.use_blocker(false);
            let _ = (v.source(), v.zoom_now(), v.keep().is_some());
            n += 1;
        }
        n
    }

    /// WebKit keeps nearly all memory of a sleeping page, so sleeping alone does not bring memory use below the limit.
    /// Above it, the tab that was left alone longest is let go: one per round, until the others fit.
    #[cfg(not(windows))]
    fn lighten(&mut self, over: bool) -> bool {
        let mut changed = false;
        for t in self.tabs.iter_mut().filter(|t| t.going) {
            changed |= t.let_go();
        }
        let late = |t: &Tab| t.view.as_ref().is_some_and(|v| v.suspended && !v.typed()) && t.seen.elapsed() >= Duration::from_secs(180);
        if over && !changed {
            let active = self.active;
            let old = self.tabs.iter_mut().enumerate().filter(|(i, t)| *i != active && late(t)).max_by_key(|(_, t)| t.seen.elapsed());
            changed = old.is_some_and(|(_, t)| t.let_go());
        }
        changed
    }

    /// Close Meteor tabs whose time is up. A tab that is downloading waits for its download to finish.
    fn burn_out(&mut self) -> bool {
        while let Some(i) = self.tabs.iter().position(|t| t.downloads == 0 && t.burn.is_some_and(|b| b <= Instant::now())) {
            if self.tabs.len() == 1 {
                self.add_tab(own!("home"), "");
            }
            self.close(i, true);
        }
        self.tabs.iter().any(|t| t.burn.is_some()) && !self.minimized
    }

    pub(super) fn client_w(&self) -> i32 {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        r.right
    }

    /// Position of the web page in the window. `content` itself is always measured from the left.
    fn web_rect(&self) -> RECT {
        let a = self.content;
        let w = a.right - a.left;
        rect(side_x(a.left, w, self.client_w()), a.top, w, a.bottom - a.top)
    }

    /// The language changed: the layout direction may flip too, so all child windows are laid out again.
    pub(super) fn turn_around(&mut self) {
        self.content = RECT::default();
        crate::edit_side(self.edit);
        crate::edit_side(self.seek_box);
    }

    /// The cursor is over the side tab bar.
    fn over_side_at(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.content.left && y >= self.content.top
    }

    pub(super) fn download_panel_max(&self, whole_w: i32) -> i32 {
        let side = self.side_w(whole_w);
        let min_page = self.s(260);
        (whole_w - side - min_page).clamp(0, self.s(640))
    }

    pub(super) fn download_panel_w(&self, whole_w: i32) -> i32 {
        if !self.downloads_sidebar {
            return 0;
        }
        let max_w = self.download_panel_max(whole_w);
        let pref = self.s(self.set.downloads_w.clamp(280, 640));
        let min_w = self.s(280).min(max_w);
        pref.clamp(min_w, max_w)
    }

    /// Logical left coordinate of Downloads, on the side opposite Arc when Arc is enabled.
    pub(super) fn download_panel_x(&self, whole_w: i32) -> i32 {
        let width = self.download_panel_w(whole_w);
        if self.set.arc.enabled && self.set.arc.right {
            0
        } else {
            whole_w - width
        }
    }

    pub fn downloads_resize_cursor(&self) -> bool {
        self.arc_resizing() || (self.downloads_sidebar && self.hover == Some(Hit::DownloadsResize)) || self.pressed == Some(Hit::DownloadsResize)
    }

    pub(super) fn media_thumb(&mut self, url: &str) -> Option<&Image> {
        if url.is_empty() || (!url.starts_with("http://") && !url.starts_with("https://")) {
            return None;
        }
        if !self.media_thumbs.contains_key(url) {
            self.media_thumbs.insert(url.to_string(), None);
            let url_owned = url.to_string();
            let (tx, hwnd_raw) = (self.lb_tx.clone(), self.hwnd.0 as isize);
            std::thread::spawn(move || {
                let bytes = crate::web::http_max("GET", &url_owned, "Accept: image/*,*/*;q=0.8\r\n", &[], 6_000_000).ok();
                let _ = tx.send(LbMsg::Thumb(url_owned, bytes));
                let _ = unsafe { PostMessageW(Some(HWND(hwnd_raw as _)), WM_LB, WPARAM(0), LPARAM(0)) };
            });
        }
        self.media_thumbs.get(url).and_then(|v| v.as_ref())
    }

    fn download_panel_contains(&self, x: i32, y: i32) -> bool {
        let w = self.client_w();
        let panel = self.download_panel_w(w);
        let left = self.download_panel_x(w);
        self.downloads_sidebar && panel > 0 && x >= left && x < left + panel && y >= self.content.top
    }

    /// Take bookmarks from a file, or bookmarks and history from another browser's profile folder.
    fn import(&mut self, file: &std::path::Path) {
        let (file, tmp) = (file.to_path_buf(), self.dir.join("impor-sementara"));
        self.ext_job(move || {
            let (marks, visits) = if file.is_dir() {
                crate::shell::profile(&file, &tmp)
            } else {
                (std::fs::read(&file).ok().and_then(|b| crate::shell::read(&b)), vec![])
            };
            Some(crate::crx::Msg::Imported(marks, visits))
        });
    }

    pub(super) fn imported(&mut self, marks: Option<Vec<Bookmark>>, visits: Vec<Visit>) {
        if marks.is_none() && visits.is_empty() {
            self.modals.push(Modal::Msg(tr("Bookmark itu tidak bisa dibaca.").into()));
            return;
        }
        // The history was readable but the bookmarks were not: do not pretend that everything was moved.
        let none = marks.as_ref().is_none_or(|m| m.is_empty());
        let mut msg = self.add_marks(marks.unwrap_or_default(), visits);
        if none {
            msg = format!("{msg}\n\n{}", tr("Bookmark tidak ditemukan. Kalau di browser itu ada, ekspor ke berkas HTML dari sana, lalu pilih “Dari berkas HTML…”."));
        }
        self.modals.push(Modal::Msg(msg));
    }

    /// Add what is not here yet, and tell how much that was.
    fn add_marks(&mut self, marks: Vec<Bookmark>, visits: Vec<Visit>) -> String {
        let mut have: std::collections::HashSet<String> = self.marks.iter().map(|m| m.url.clone()).collect();
        let before = self.marks.len();
        self.marks.extend(marks.into_iter().filter(|b| have.insert(b.url.clone())));
        self.save_marks();
        self.load_icons();
        let marks = self.marks.len() - before;
        if visits.is_empty() || self.private {
            return trf("{} bookmark ditambahkan. Yang sudah ada tidak digandakan.", &[&marks]);
        }
        let n = self.history.len();
        self.history = moving::merge_history(visits, &self.history);
        self.history_dirty = true;
        trf("{} bookmark dan {} riwayat ditambahkan. Yang sudah ada tidak digandakan.", &[&marks, &self.history.len().saturating_sub(n)])
    }

    fn use_image(&mut self, src: PathBuf) {
        let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("jpg").to_ascii_lowercase();
        if Image::from_file(&src).is_none() {
            self.modals.push(Modal::Msg(tr("Gambar itu tidak bisa dibaca. Pakai berkas JPG, PNG, atau BMP.").into()));
            return;
        }
        // Copied so that the wallpaper survives when the original image is moved.
        let name = format!("wallpaper-{}.{ext}", now());
        match std::fs::copy(&src, self.dir.join(&name)) {
            Ok(_) => {
                let old = self.set.wallpaper.strip_prefix("file:").map(|n| self.dir.join(n));
                self.set.wallpaper = format!("file:{name}");
                self.wall = None;
                self.save_settings();
                if let (Some(old), false) = (old, self.private) {
                    let _ = std::fs::remove_file(old);
                }
            }
            Err(e) => {
                let _ = std::fs::remove_file(self.dir.join(&name));
                self.modals.push(Modal::Msg(format!("{}\n\n{e}", tr("Wallpaper gagal disimpan."))));
            }
        }
    }

    // ---- layout ----

    /// Match the child windows (address box, web page) with the state.
    fn sync(&mut self) {
        self.apply_fullscreen();
        FULL.set(self.user_full);
        self.fit_meters();
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(self.hwnd, &mut r) };
        let top = self.chrome_h();
        let side = self.side_w(r.right);
        let panel = self.download_panel_w(r.right);
        let panel_x = self.download_panel_x(r.right);
        let panel_right = panel_x + panel;
        // Widened side tabs push the page aside instead of narrowing it, so its content is not laid out again.
        let wide = self.side_grows() && self.side_open && side > 0;
        let left = if wide { self.s(224).min(panel_x) } else { side };
        let (start, end) = if self.set.arc.enabled {
            if self.set.arc.right {
                (panel_right, r.right - side)
            } else {
                (side, panel_x)
            }
        } else {
            (left, panel_x)
        };
        let content = rect(start, top, (end - start).max(0), (r.bottom - top).max(0));
        let resized = content != self.content && !self.minimized;
        if resized {
            self.content = content;
        }
        let web = self.web_rect();
        let (active, min, intro) = (self.active, self.minimized, self.intro.is_some());
        for (i, t) in self.tabs.iter_mut().enumerate() {
            let on = i == active && t.page == Page::Web && !min && !intro && t.err.is_none();
            let Some(v) = &mut t.view else { continue };
            if on && (resized || !t.shown) {
                v.bounds(web);
            }
            if on != t.shown {
                v.show(on);
                t.shown = on;
                t.seen = Instant::now();
            }
        }
        if resized && self.set.arc.enabled && !self.newtab_dialog && !self.sugg.is_empty() {
            self.show_suggest();
        }
        if !self.newtab_dialog {
            let o = self.omni_rect(r.right);
            let h = self.s(19);
            let reserve = self.s(34) + self.omni_icons();
            let reserve = if self.set.arc.enabled {
                self.s(76 + if self.has_media() { 34 } else { 0 })
            } else { reserve + self.offer_w };
            let w = (o.right - o.left - reserve).max(0);
            let x = side_x(o.left + self.s(34), w, r.right);
            let overlay_edit = self.set.arc.enabled
                && self.set.arc.hidden
                && self.arc_overlay_edit_attached();
            unsafe {
                let _ = SetWindowPos(self.edit, None, x, o.top + (o.bottom - o.top - h) / 2, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
                let want = overlay_edit || !self.bar_hidden() && (!self.set.arc.enabled || side > 0 && self.arc_edit_visible());
                if IsWindowVisible(self.edit).as_bool() != want && !min {
                    let _ = ShowWindow(self.edit, if want { SW_SHOWNA } else { SW_HIDE });
                }
            }
        }
        // The words typed on one page do not search the other one.
        let page = self.tabs[active].page;
        if self.seek_shown() && page != self.seek_page {
            self.seek_page = page;
            self.clear_seek();
        }
        // While it is empty and not in use, the page draws a hint in its place.
        let h = self.s(19);
        let used = !self.seek.is_empty() || unsafe { GetFocus() } == self.seek_box;
        let want = self.seek_shown() && used && !min && !intro;
        let b = self.seek_rect();
        let w = (b.right - b.left - self.s(80)).max(0);
        let x = side_x(self.content.left + b.left + self.s(40), w, r.right);
        unsafe {
            if self.seek_shown() && !min {
                let _ = SetWindowPos(self.seek_box, None, x, b.top + (b.bottom - b.top - h) / 2, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
            }
            if IsWindowVisible(self.seek_box).as_bool() != want && !min {
                if !want && GetFocus() == self.seek_box {
                    let _ = SetFocus(Some(self.hwnd));
                }
                let _ = ShowWindow(self.seek_box, if want { SW_SHOWNA } else { SW_HIDE });
            }
        }
        let t = &self.tabs[active];
        let address = if t.page == Page::Home { own!("home").to_string() } else { t.address().to_string() };
        let now = (t.id, address);
        if now != self.shown_url && !(self.typed && now.0 == self.shown_url.0) {
            let focused = unsafe { GetFocus() } == self.edit;
            let shown = if focused { now.1.clone() } else { self.address_display(&now.1) };
            self.set_edit(&shown);
            self.shown_url = now;
        }
        let title = format!("{} - {}{}", self.tabs[active].label(), look::NAME, if self.private { " (Privat)" } else { "" });
        unsafe {
            let mut buf = [0u16; 512];
            let n = GetWindowTextW(self.hwnd, &mut buf) as usize;
            let new: Vec<u16> = title.encode_utf16().take(500).collect();
            if buf[..n] != new[..] {
                let _ = SetWindowTextW(self.hwnd, &HSTRING::from_wide(&new));
            }
        }
        #[cfg(windows)]
        self.arc_overlay_update();
    }

    /// macOS has its own full screen, which also brings the window back.
    #[cfg(not(windows))]
    fn apply_fullscreen(&mut self) {
        crate::full_screen(self.full());
        #[cfg(target_os = "macos")]
        crate::set_lights(self.lights());
    }

    #[cfg(windows)]
    fn apply_fullscreen(&mut self) {
        unsafe {
            if self.full() && self.windowed.is_none() {
                let style = GetWindowLongPtrW(self.hwnd, GWL_STYLE);
                let mut wp = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
                let _ = GetWindowPlacement(self.hwnd, &mut wp);
                self.windowed = Some((style, wp));
                let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
                let _ = GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut mi);
                SetWindowLongPtrW(self.hwnd, GWL_STYLE, style & !(WS_OVERLAPPEDWINDOW.0 as Long));
                let m = mi.rcMonitor;
                let _ = SetWindowPos(self.hwnd, None, m.left, m.top, m.right - m.left, m.bottom - m.top, SWP_NOZORDER | SWP_FRAMECHANGED);
            } else if !self.full() {
                if let Some((style, wp)) = self.windowed.take() {
                    SetWindowLongPtrW(self.hwnd, GWL_STYLE, style);
                    let _ = SetWindowPlacement(self.hwnd, &wp);
                    let _ = SetWindowPos(self.hwnd, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
                }
            }
        }
    }

    fn edit_text(&self) -> String {
        let edit = self.input_edit();
        unsafe {
            let n = GetWindowTextLengthW(edit).max(0) as usize;
            let mut b = vec![0u16; n + 1];
            let n = GetWindowTextW(edit, &mut b) as usize;
            String::from_utf16_lossy(&b[..n])
        }
    }

    /// The address to open while the address box shows a completed site name.
    fn filled(&self) -> Option<String> {
        self.fill.as_ref().filter(|f| f.0 == self.edit_text()).map(|f| f.1.clone())
    }

    /// Take the added part out again, leaving what the user typed.
    fn unfill(&mut self) {
        if self.filled().is_some() {
            let t = self.last_typed.clone();
            self.set_edit(&t);
            let _ = unsafe { SendMessageW(self.input_edit(), 0x00B1, Some(WPARAM(t.len())), Some(LPARAM(t.len() as isize))) };
        }
        self.fill = None;
    }

    fn address_display(&self, url: &str) -> String {
        if url.starts_with("http://") || url.starts_with("https://") {
            let host = store::host_of(url);
            if !host.is_empty() {
                return host.strip_prefix("www.").unwrap_or(host).to_string();
            }
        }
        url.to_string()
    }

    fn current_address(&self) -> String {
        let tab = &self.tabs[self.active];
        if tab.page == Page::Home { own!("home").to_string() } else { tab.address().to_string() }
    }

    fn set_edit(&self, s: &str) {
        SETTING_TEXT.set(true);
        let _ = unsafe { SetWindowTextW(self.input_edit(), &HSTRING::from(s)) };
        SETTING_TEXT.set(false);
    }

    // ---- search on Gennium's own pages, and the scroll bar ----

    pub(super) fn seek_shown(&self) -> bool {
        match self.tabs[self.active].page {
            Page::Bookmarks => !self.marks.is_empty(),
            p => matches!(p, Page::Settings | Page::Store),
        }
    }

    /// Box around the search of the page, counted from the left edge of the page.
    pub(super) fn seek_rect(&self) -> RECT {
        if self.tabs[self.active].page == Page::Settings {
            return self.find_rect();
        }
        let cw = self.content.right - self.content.left;
        let w = self.s(860).min(cw - self.s(40));
        rect((cw - w) / 2, self.content.top + self.s(12), w, self.s(32))
    }

    fn clear_seek(&mut self) {
        self.seek.clear();
        SETTING_TEXT.set(true);
        let _ = unsafe { SetWindowTextW(self.seek_box, w!("")) };
        SETTING_TEXT.set(false);
    }

    fn focus_seek(&self) {
        unsafe {
            let _ = ShowWindow(self.seek_box, SW_SHOWNA); // a hidden window cannot take the focus
            let _ = SetFocus(Some(self.seek_box));
        }
    }

    /// Height of the scroll bar's track and its handle: top and height, relative to the page.
    pub(super) fn bar(&self) -> Option<(i32, i32, i32)> {
        let h = self.content.bottom - self.content.top;
        let track = h - self.s(8);
        if self.scroll_max <= 0 || track < self.s(80) {
            return None;
        }
        let size = ((track as i64 * h as i64 / (h + self.scroll_max) as i64) as i32).max(self.s(36));
        let at = ((track - size) as i64 * self.scroll.clamp(0, self.scroll_max) as i64 / self.scroll_max as i64) as i32;
        Some((track, self.s(4) + at, size))
    }

    fn bar_drag(&mut self, y: i32) {
        if let Some((track, _, size)) = self.bar() {
            let to = self.bar_from.1 as i64 + (y - self.bar_from.0) as i64 * self.scroll_max as i64 / (track - size).max(1) as i64;
            self.scroll = to.clamp(0, self.scroll_max as i64) as i32;
        }
    }

    fn show_suggest(&mut self) {
        if self.newtab_dialog {
            let _ = unsafe { InvalidateRect(Some(self.popup), None, false) };
            return;
        }
        if self.sugg.is_empty() {
            self.hide_suggest();
            return;
        }
        let mut r = RECT::default();
        unsafe {
            let _ = GetClientRect(self.hwnd, &mut r);
            let o = self.omni_rect(r.right);
            let mut p = POINT { x: side_x(o.left, o.right - o.left, r.right), y: o.bottom + self.s(2) };
            let _ = ClientToScreen(self.hwnd, &mut p);
            let row = self.s(ui::SUGG_ROW);
            if self.set.arc.enabled {
                self.sugg.truncate(((r.bottom - o.bottom - self.s(4)) / row).max(1) as usize);
                self.sugg_sel = self.sugg_sel.min(self.sugg.len() as i32 - 1);
            }
            let h = row * self.sugg.len() as i32;
            let _ = SetWindowPos(self.popup, Some(HWND_TOP), p.x, p.y, o.right - o.left, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            let _ = InvalidateRect(Some(self.popup), None, false);
        }
    }

    fn hide_suggest(&mut self) {
        if self.newtab_dialog {
            self.close_newtab_dialog(false);
            return;
        }
        self.sugg.clear();
        self.sugg_sel = -1;
        let _ = unsafe { ShowWindow(self.popup, SW_HIDE) };
    }

    fn newtab_row_count(&self) -> i32 {
        let mut client = RECT::default();
        let _ = unsafe { GetClientRect(self.popup, &mut client) };
        self.newtab_visible_rows(client.bottom) as i32
    }

    /// Row zero submits the current text; following rows open a copied, visited, or search suggestion URL.
    fn newtab_row_url(&self, row: usize) -> Option<String> {
        if row == 0 { return None; }
        let mut at = row - 1;
        if let Some(url) = &self.newtab_clip {
            if at == 0 { return Some(url.clone()); }
            at -= 1;
        }
        if at < self.newtab_visits.len() { return Some(self.newtab_visits[at].url.clone()); }
        at -= self.newtab_visits.len();
        self.sugg.get(at).map(|item| item.url.clone())
    }

    fn newtab_engine_count(&self) -> usize {
        store::ENGINE_ORDER.len() + self.set.searches.len()
    }

    fn active_newtab_engine(&self) -> usize {
        self.set.own_search()
            .map(|i| store::ENGINE_ORDER.len() + i)
            .or_else(|| store::ENGINE_ORDER.iter().position(|i| *i == self.set.engine))
            .unwrap_or(0)
    }

    fn choose_newtab_engine(&mut self, row: usize) {
        if row < store::ENGINE_ORDER.len() {
            self.set.engine = store::ENGINE_ORDER[row];
            self.set.search_own.clear();
        } else if let Some(url) = self.set.searches.get(row - store::ENGINE_ORDER.len()).cloned() {
            self.set.search_own = url;
        } else {
            return;
        }
        self.save_settings();
        self.engine_picker_open = false;
        self.engine_picker_scroll = 0;
        self.engine_picker_sel = None;
        self.engine_picker_hover = None;
        unsafe { let _ = ShowWindow(self.engine_popup, SW_HIDE); }
        self.sugg.clear();
        let query = self.edit_text();
        self.start_search_suggest(query);
        unsafe { let _ = InvalidateRect(Some(self.popup), None, false); }
    }

    fn newtab_engine_wheel(&mut self, delta: i32) {
        if !self.newtab_dialog || !self.engine_picker_open { return; }
        let max = self.newtab_engine_count().saturating_sub(NEWTAB_ENGINE_VISIBLE);
        if delta < 0 {
            self.engine_picker_scroll = (self.engine_picker_scroll + 1).min(max);
        } else if delta > 0 {
            self.engine_picker_scroll = self.engine_picker_scroll.saturating_sub(1);
        }
        self.engine_picker_sel = None;
        self.place_engine_picker();
    }

    fn newtab_dialog_click(&mut self, x: i32, y: i32) {
        if !self.newtab_dialog { return; }
        unsafe { let _ = SetFocus(Some(self.dialog_edit)); }
        let inset = self.s(NEWTAB_SIDE_INSET);
        let field_top = self.s(NEWTAB_INPUT_TOP);
        let field_right = unsafe {
            let mut r = RECT::default();
            let _ = GetClientRect(self.popup, &mut r);
            r.right - inset
        };
        let badge_left = field_right - self.newtab_provider_width() - self.s(8);
        if y >= field_top + self.s(8) && y <= field_top + self.s(44) && x >= badge_left {
            self.engine_picker_open = !self.engine_picker_open;
            self.engine_picker_sel = None;
            self.engine_picker_hover = None;
            if self.engine_picker_open {
                self.engine_picker_scroll = self.active_newtab_engine().saturating_sub(NEWTAB_ENGINE_VISIBLE - 1);
                self.load_icons();
                self.place_engine_picker();
            } else {
                self.engine_picker_scroll = 0;
                unsafe { let _ = ShowWindow(self.engine_popup, SW_HIDE); }
            }
            return;
        }
        if self.engine_picker_open {
            self.engine_picker_open = false;
            self.engine_picker_scroll = 0;
            self.engine_picker_sel = None;
            self.engine_picker_hover = None;
            unsafe { let _ = ShowWindow(self.engine_popup, SW_HIDE); }
        }
        let row_top = self.s(NEWTAB_LIST_TOP);
        let row_h = self.s(NEWTAB_ROW_HEIGHT).max(1);
        if y < row_top { return; }
        let at = y - row_top;
        if at < self.newtab_row_count() * row_h {
            let row = (at / row_h) as usize;
            if let Some(url) = self.newtab_row_url(row) {
                self.open_newtab_result("", url);
            } else {
                let text = self.edit_text();
                if !text.trim().is_empty() { self.open_newtab_result(&text, String::new()); }
            }
        } else {
            let text = self.edit_text();
            if !text.trim().is_empty() { self.open_newtab_result(&text, String::new()); }
        }
    }

    fn open_newtab_result(&mut self, text: &str, url: String) {
        if url.is_empty() && self.set.torrent_links && crate::torrent::is_link(text) {
            self.close_newtab_dialog(false);
            let input = if text.trim_start().get(..7).is_some_and(|s| s.eq_ignore_ascii_case("magnet:")) { crate::torrent::Input::Magnet(text.to_string()) } else { crate::torrent::Input::Url(text.to_string()) };
            self.add_torrent(input);
            return;
        }
        let typed = url.is_empty();
        let resolved = if typed {
            store::undecided(text, store::resolve(text, self.set.search_base()))
        } else { url };
        if typed && self.typed_dns(text) { return; }
        self.close_newtab_dialog(false);
        post(Ev::OpenNew(resolved));
    }

    // ---- mouse ----

    fn find(&self, x: i32, y: i32) -> Option<Hit> {
        self.hits.iter().rev().find(|(r, _)| hit(r, x, y)).map(|h| h.1)
    }

    /// Drag the pressed tab group, bookmark, or folder to the place under the cursor.
    fn drag(&mut self, p: Hit, x: i32, y: i32) -> bool {
        let Some((r, t)) = self.hits.iter().rev().find(|(r, _)| hit(r, x, y)).copied() else { return false };
        // Only swap when the cursor ends up over the dragged item afterwards, so that it does not flip back and
        // forth.
        let clear = |after: bool, at: i32, lo: i32, hi: i32, len: i32| tab_fits(at, (lo, hi), len, after);
        if let Hit::Group(g) = p {
            let to = match t {
                Hit::Tab(id) | Hit::TabClose(id) | Hit::TabAudio(id) => self.index(id),
                Hit::Group(o) => self.tabs.iter().position(|t| t.group == o),
                _ => None,
            };
            let (Some(to), Some(from)) = (to, self.tabs.iter().position(|t| t.group == g)) else { return false };
            let o = self.tabs[to].group;
            if o == g || self.tabs[to].pinned {
                return false;
            }
            let side = self.set.side_tabs;
            // Extent of one group, or of one tab when `one` is given.
            let span = |g: u8, one: Option<u64>| {
                let mine = |h: Hit| match h {
                    Hit::Tab(id) if one.is_some() => one == Some(id),
                    Hit::Tab(id) => self.index(id).is_some_and(|i| self.tabs[i].group == g),
                    Hit::Group(o) => one.is_none() && o == g,
                    _ => false,
                };
                self.hits.iter().filter(|(_, h)| mine(*h)).fold((i32::MAX, i32::MIN), |(a, b), (r, _)| if side { (a.min(r.top), b.max(r.bottom)) } else { (a.min(r.left), b.max(r.right)) })
            };
            let (a, b) = span(g, None);
            let (lo, hi) = span(o, (o == 0).then_some(self.tabs[to].id));
            let after = to > from;
            if !clear(after, if side { y } else { x }, lo, hi, b - a) {
                return false;
            }
            let near = |t: &Tab| t.group == o && (o != 0 || t.id == self.tabs[to].id);
            let edge = if after { self.tabs.iter().rfind(|t| near(t)) } else { self.tabs.iter().find(|t| near(t)) }.map(|t| t.id);
            let now = self.tabs[self.active].id;
            let (block, mut rest): (Vec<Tab>, Vec<Tab>) = self.tabs.drain(..).partition(|t| t.group == g);
            let at = rest.iter().position(|t| Some(t.id) == edge).map_or(rest.len(), |i| i + after as usize);
            rest.splice(at..at, block);
            self.tabs = rest;
            self.active = self.index(now).unwrap_or(0);
        } else {
            let row = matches!(p, Hit::Row(_));
            let place = |h: Hit| match h {
                Hit::Mark(i) if !row => Some((i, false)),
                Hit::Folder(i) if !row => Some((i, true)),
                Hit::Row(i) | Hit::RowDel(i) if row && self.tabs[self.active].page == Page::Bookmarks => match self.mark_rows().get(i) {
                    Some(Entry::Mark(i)) => Some((*i, false)),
                    Some(Entry::Folder(i, _)) => Some((*i, true)),
                    _ => None,
                },
                _ => None,
            };
            let (Some((from, whole)), Some((to, _))) = (place(p), place(t)) else { return false };
            let a = self.held;
            let ok = if row { clear(to > from, y, r.top, r.bottom, a.bottom - a.top) } else { clear(to > from, x, r.left, r.right, a.right - a.left) };
            if from == to || !ok {
                return false;
            }
            let n = store::shift_mark(&mut self.marks, from, to, whole);
            self.pressed = Some(match p {
                Hit::Mark(_) => Hit::Mark(n),
                Hit::Folder(_) => Hit::Folder(n),
                _ => Hit::Row(self.mark_rows().iter().position(|e| matches!(e, Entry::Mark(i) | Entry::Folder(i, _) if *i == n)).unwrap_or(0)),
            });
        }
        self.dragged = true;
        self.hover = None;
        self.hits.clear(); // the position has changed; filled in again while painting
        true
    }

    /// Drag the pressed tab to the place under the cursor. The places come from what was painted, because pinned tabs are
    /// narrower and group names take room of their own.
    fn drag_tab(&mut self, id: u64, at: i32) -> bool {
        let side = self.set.side_tabs;
        let spots: Vec<(i32, i32, u64)> = self.hits.iter().filter_map(|(r, h)| match *h {
            Hit::Tab(t) => Some(if side { (r.top, r.bottom, t) } else { (r.left, r.right, t) }),
            _ => None,
        }).collect();
        let (Some(lo), Some(hi)) = (spots.iter().map(|s| s.0).min(), spots.iter().map(|s| s.1).max()) else { return false };
        // Past either end counts as the outermost tab.
        let at = at.clamp(lo, hi - 1);
        let (Some(mine), Some(over)) = (spots.iter().find(|s| s.2 == id), spots.iter().find(|s| (s.0..s.1).contains(&at))) else { return false };
        let (Some(from), Some(to)) = (self.index(id), self.index(over.2)) else { return false };
        if from == to || !tab_fits(at, (over.0, over.1), mine.1 - mine.0, to > from) || self.tabs[from].pinned != self.tabs[to].pinned {
            return false;
        }
        let now = self.tabs[self.active].id;
        let t = self.tabs.remove(from);
        self.tabs.insert(to, t);
        self.active = self.index(now).unwrap_or(0);
        self.dragged = true;
        self.hits.clear(); // filled in again while painting
        true
    }

    /// Save the new order once the drag is released.
    fn drop_drag(&mut self) -> bool {
        if !std::mem::take(&mut self.dragged) {
            return false;
        }
        if let Some(Hit::Group(_) | Hit::Tab(_)) = self.pressed.take() {
            self.reorder();
            self.save_all();
        } else {
            self.save_marks();
        }
        true
    }

    fn tab_strip_empty_at(&self, x: i32, y: i32) -> bool {
        if self.set.arc.enabled { return false; }
        let width = self.client_w();
        if self.set.side_tabs {
            let side = self.side_w(width);
            let left = side_x(0, side, width);
            side > 0 && x >= left && x < left + side && y >= self.content.top
        } else {
            let top = self.s(if self.set.compact { 3 } else { 6 });
            (top..top + self.s(33)).contains(&y)
        }
    }

    fn mouse_down(&mut self, x: i32, y: i32, button: u8) {
        self.drop_drag();
        self.copied = false;
        let h = self.find(x, y);
        match (button, h) {
            (0, Some(Hit::Tab(id))) => {
                if let Some(i) = self.index(id) {
                    if i != self.active {
                        self.activate(i);
                    }
                }
            }
            (0, Some(Hit::Omni)) => self.focus_url(),
            (0, Some(Hit::Seek)) => self.focus_seek(),
            (0, Some(Hit::Bar)) => {
                if let Some((_, top, size)) = self.bar() {
                    let mid = self.content.top + top + size / 2;
                    let inside = (y - mid).abs() <= size / 2;
                    // Outside the handle: bring the handle to the cursor first.
                    self.bar_from = (if inside { y } else { mid }, self.scroll);
                    self.bar_drag(y);
                    self.bar_from = (y, self.scroll);
                }
            }
            (0, _) => {
                if self.cur().page != Page::Web {
                    let _ = unsafe { SetFocus(Some(self.hwnd)) };
                }
            }
            (1, Some(Hit::Tab(id) | Hit::TabClose(id) | Hit::TabAudio(id))) => {
                if let Some(i) = self.index(id) {
                    self.close(i, false);
                }
            }
            (1, Some(Hit::Mark(i))) => {
                let u = self.marks[i].url.clone();
                self.open_new(&u);
            }
            (2, Some(Hit::Tab(id) | Hit::TabClose(id) | Hit::TabAudio(id))) => {
                let m = self.index(id).is_some_and(|i| self.tabs[i].muted);
                self.modals.push(Modal::TabMenu(id, m));
            }
            (2, Some(Hit::Menu)) if self.set.arc.enabled => self.modals.push(Modal::MainMenu),
            (2, Some(Hit::Arc(a))) => self.arc_context(a),
            (2, None) if self.tab_strip_empty_at(x, y) => self.modals.push(Modal::TabLayoutMenu),
            (2, Some(Hit::Mark(i))) => self.modals.push(Modal::MarkMenu(i)),
            (2, Some(Hit::Folder(i))) => self.modals.push(Modal::FolderMenu(i)),
            (2, Some(Hit::Row(i) | Hit::RowDel(i))) if self.cur().page == Page::Bookmarks => match self.mark_rows().get(i) {
                Some(Entry::Mark(i)) => self.modals.push(Modal::MarkMenu(*i)),
                Some(Entry::Folder(i, _)) => self.modals.push(Modal::FolderMenu(*i)),
                _ => {}
            },
            (2, Some(Hit::Row(_))) if self.cur().page == Page::Store => {}
            (2, Some(Hit::DownloadsClear)) if self.downloads_tab == 2 && self.downloads_history => self.modals.push(Modal::DownloadsClearMenu),
            (2, Some(Hit::Row(i) | Hit::RowDel(i))) => self.modals.push(Modal::RowMenu(i)),
            (2, Some(Hit::Ext(i, ext::OPEN))) => self.modals.push(Modal::ExtOne(i)),
            (2, Some(Hit::Side | Hit::Back | Hit::Forward | Hit::Reload | Hit::Home | Hit::Star | Hit::Translate | Hit::Media | Hit::Menu | Hit::Meter | Hit::Carbon | Hit::Tool(_) | Hit::Ext(0, ext::PUZZLE))) => self.modals.push(Modal::ToolMenu),
            (2, None) if (self.tool_y()..self.base_h()).contains(&y) && !self.bar_hidden() => self.modals.push(Modal::ToolMenu),
            (2, None) if y >= self.content.top && self.cur().page == Page::Home => self.modals.push(Modal::HomeMenu),
            _ => {}
        }
        if button == 0 {
            self.held = self.hits.iter().rev().find(|(r, _)| hit(r, x, y)).map_or(RECT::default(), |h| h.0);
            self.pressed = h;
        }
    }

    fn window_action(&mut self, h: Hit) {
        match h {
            Hit::Close => self.command(Cmd::Quit),
            Hit::Max if self.user_full => self.set_full(false),
            Hit::Max | Hit::Min => unsafe {
                let how = match h {
                    Hit::Min => SW_MINIMIZE,
                    _ if IsZoomed(self.hwnd).as_bool() => SW_RESTORE,
                    _ => SW_MAXIMIZE,
                };
                let _ = ShowWindow(self.hwnd, how);
            },
            _ => {}
        }
    }

    fn mouse_up(&mut self, x: i32, y: i32) {
        if self.drop_drag() {
            return;
        }
        let p = self.pressed.take();
        if let Some(Hit::Arc(action)) = p {
            self.arc_release(action, x, y);
            return;
        }
        if p == Some(Hit::DownloadsResize) {
            self.save_settings();
            return;
        }
        let h = self.find(x, y);
        if p != h {
            return;
        }
        let Some(h) = h else { return };
        match h {
            Hit::Arc(_) | Hit::Tab(_) | Hit::Omni | Hit::Seek | Hit::Bar | Hit::DownloadsResize => {}
            Hit::SeekClear => self.handle(Ev::SeekClear),
            Hit::TabClose(id) => {
                if let Some(i) = self.index(id) {
                    self.close(i, false);
                }
            }
            Hit::TabAudio(id) => self.handle(Ev::Mute(id)),
            Hit::NewTab => self.command(Cmd::NewTab),
            Hit::Side => {
                self.set.side_shut = !self.set.side_shut;
                self.side_show(false);
                self.save_settings();
            }
            Hit::Back => self.command(Cmd::Back),
            Hit::Forward => self.command(Cmd::Forward),
            Hit::Reload => self.command(Cmd::Reload),
            Hit::Bare => {
                let (id, u) = (self.cur().id, self.cur().url.clone());
                self.handle(Ev::Bare(id, u));
            }
            Hit::Home => self.command(Cmd::Home),
            Hit::Star => self.command(Cmd::Star),
            Hit::Lock => {
                let t = &self.tabs[self.active];
                match (&t.view, crate::note::origin(&t.url)) {
                    (Some(v), Some(o)) => v.permits(t.id, o),
                    _ => self.modals.push(Modal::Site(t.id, Vec::new())),
                }
            }
            Hit::Reader => self.command(Cmd::Reader),
            Hit::Tool(i) => match i as usize {
                ui::LINK => self.copied = !self.cur().address().is_empty() && crate::set_clip(self.hwnd, self.cur().address()),
                ui::HISTORY => self.toggle_page(Page::History),
                ui::MARKS => self.toggle_page(Page::Bookmarks),
                _ => {
                    if self.set.dl_sidebar_default {
                        self.downloads_sidebar = !self.downloads_sidebar;
                        if self.downloads_sidebar {
                            self.downloads_tab = 2;
                            self.downloads_history = false;
                        }
                    } else {
                        self.toggle_page(Page::Downloads);
                    }
                }
            },
            Hit::Translate => self.modals.push(Modal::TranslateMenu),
            Hit::Media => self.command(Cmd::Media),
            Hit::Menu => self.modals.push(Modal::MainMenu),
            Hit::Wall => self.modals.push(Modal::WallMenu),
            Hit::ClearHistory => self.modals.push(Modal::ConfirmClearHistory),
            Hit::AddMark => self.open_add_mark(),
            Hit::Group(g) => self.handle(Ev::Collapse(g)),
            Hit::Close | Hit::Max | Hit::Min => self.window_action(h),
            Hit::Meter => self.modals.push(Modal::Meter),
            Hit::Carbon => self.modals.push(Modal::Carbon),
            Hit::Burn => self.command(Cmd::Burn),
            Hit::Shield => self.handle(Ev::Section(ui::PRIVACY)),
            Hit::Nav(i) => {
                self.section = i;
                self.clear_seek();
                self.scroll = 0;
            }
            Hit::Set(key, v) => self.set_option(key, v),
            Hit::Downloads => {
                self.downloads_sidebar = !self.downloads_sidebar;
            }
            Hit::DownloadsTab(tab) => {
                self.downloads_tab = tab.min(2);
                self.downloads_scroll = 0;
            }
            Hit::DownloadsCategory(category) => {
                let source = usize::from(self.downloads_tab == 1);
                self.downloads_category[source] = category.min(3);
                self.downloads_scroll = 0;
                if source == 0 { self.capture_status.clear(); }
            }
            Hit::DownloadsView(grid) => {
                let source = usize::from(self.downloads_tab == 1);
                self.downloads_grid[source] = grid;
                self.downloads_scroll = 0;
            }
            Hit::DownloadsClearSelect => self.clear_download_selection(),
            Hit::DownloadsCaptureToggle => {
                let category = self.downloads_category[0] as usize;
                self.capture_enabled[category] = !self.capture_enabled[category];
                self.capture_status = if self.capture_enabled[category] { "Capture enabled for this category." } else { "Capture paused for this category." }.into();
            }
            Hit::DownloadsScan => self.scan_download_capture(),
            Hit::DownloadsBulk => match self.downloads_tab {
                0 => self.download_capture_bulk(),
                1 => self.download_ytdlp_bulk(),
                _ => {}
            },
            Hit::DownloadsClear => {
                match self.downloads_tab {
                    0 => {
                        let category = self.downloads_category[0] as usize;
                        let removed: HashSet<_> = self.tabs[self.active].media.iter()
                            .filter(|item| item.kind.sidebar_index() == category)
                            .map(|item| item.canonical.clone()).collect();
                        self.tabs[self.active].media.retain(|item| item.kind.sidebar_index() != category);
                        self.capture_selected.retain(|key| !removed.contains(key));
                    }
                    1 => {
                        let category = self.downloads_category[1] as usize;
                        let url = self.yt_url.clone();
                        let removed: HashSet<_> = self.yt_formats.iter()
                            .filter(|item| item.category.sidebar_index() == category)
                            .map(|item| ytdlp_key(&url, item)).collect();
                        self.yt_formats.retain(|item| item.category.sidebar_index() != category);
                        self.yt_selected.retain(|key| !removed.contains(key));
                    }
                    _ if self.downloads_history => {
                        self.dl_clear_history();
                    }
                    _ => {}
                }
            }
            Hit::DownloadsChoosePath => self.modals.push(Modal::DownloadDir),
            Hit::DownloadsHistory(history) => {
                self.downloads_history = history;
                self.downloads_scroll = 0;
            }
            Hit::CaptureSelect(i) => self.toggle_capture_selection(i),
            Hit::CaptureDownload(i) => {
                if let Some(item) = self.tabs[self.active].media.get(i).cloned() { self.handle(Ev::MediaDl(item)); }
            }
            Hit::YtFetch => {
                let url = self.tabs[self.active].url.clone();
                self.handle(Ev::YtResolve(url));
            }
            Hit::YtDownload(i) => {
                if let Some(item) = self.yt_formats.get(i).cloned() { self.dl_ytdlp(item, self.yt_url.clone()); }
            }
            Hit::YtSelect(i) => self.toggle_ytdlp_selection(i),
            Hit::Upgrade => self.upgrade(),
            Hit::NoNews => self.news = None,
            Hit::PickDns => self.handle(Ev::Section(ui::DNS_SEC)),
            Hit::Dl(i, what) => self.dl_act(i, what),
            Hit::DlHistoryRemove(i) if !self.downloads_history => self.dl_remove_active(i, false),
            Hit::DlHistoryDeleteFile(i) if !self.downloads_history => self.dl_remove_active(i, true),
            Hit::DlHistoryRemove(i) => self.dl_act(i, 4),
            Hit::DlHistoryDeleteFile(i) => self.dl_delete_history_file(i),
            Hit::DlHistoryDelete(_) => {}
            Hit::TorrentAdd => self.modals.push(Modal::TorrentAddMenu),
            Hit::Ext(i, what) => self.ext_act(i, what),
            Hit::Shop(i) => self.shop_take(i),
            Hit::Intro(how) => self.intro_go(how),
            Hit::Mark(i) => {
                if let Some(b) = self.marks.get(i) {
                    let u = b.url.clone();
                    self.navigate(&u);
                }
            }
            Hit::Folder(i) => self.modals.push(Modal::FolderList(i)),
            Hit::MoreMarks(n) => self.modals.push(Modal::MoreMarks(n)),
            Hit::Row(i) => self.row_click(i),
            Hit::RowDel(i) => match self.cur().page {
                Page::History => {
                    let n = self.history.len();
                    if i < n {
                        self.history.remove(n - 1 - i);
                        self.history_dirty = true;
                    }
                }
                Page::Bookmarks => match self.mark_rows().get(i) {
                    Some(Entry::Mark(i)) => self.handle(Ev::DelBookmark(*i)),
                    Some(Entry::Folder(i, _)) => self.handle(Ev::FolderAsk(self.marks[*i].folder.clone())),
                    _ => {}
                },
                _ => {}
            },
        }
    }

    fn mouse_move(&mut self, x: i32, y: i32, left: bool) -> bool {
        if left && self.pressed == Some(Hit::Arc(ui::arc::Action::Resize)) {
            return self.arc_resize(x);
        }
        if left && self.pressed == Some(Hit::DownloadsResize) {
            let w = self.client_w();
            let max_w = self.download_panel_max(w);
            let min_w = self.s(280).min(max_w);
            let px = if self.set.arc.enabled && self.set.arc.right {
                x
            } else {
                w - x
            }
            .clamp(min_w, max_w);
            let logical = (px * 96 / self.dpi.max(1)).clamp(280, 640);
            if logical != self.set.downloads_w {
                self.set.downloads_w = logical;
                self.sync();
                return true;
            }
            return false;
        }
        if let (true, Some(Hit::Arc(ui::arc::Action::Node(_)))) = (left, self.pressed) {
            return self.arc_drag(x, y);
        }
        if left && self.pressed == Some(Hit::Bar) {
            let old = self.scroll;
            self.bar_drag(y);
            return self.scroll != old;
        }
        if let (true, Some(Hit::Tab(id))) = (left, self.pressed) {
            if self.drag_tab(id, if self.set.side_tabs { y } else { x }) {
                return true;
            }
        }
        if let (true, Some(p @ (Hit::Group(_) | Hit::Mark(_) | Hit::Folder(_) | Hit::Row(_)))) = (left, self.pressed) {
            // Search results are not in their real order.
            let found = matches!(p, Hit::Row(_)) && !self.seek.trim().is_empty();
            if !found && self.drag(p, x, y) {
                return true;
            }
        } else if !left && self.drop_drag() {
            return true;
        }
        self.side_hover(x >= 0 && x < self.content.left && y >= self.content.top);
        let h = self.find(x, y);
        let overlay_hit = self.arc_overlay_contains(x, y)
            || matches!(
                self.hover,
                Some(
                    Hit::Arc(_)
                        | Hit::Menu
                        | Hit::Omni
                        | Hit::Lock
                        | Hit::Tool(_)
                        | Hit::Back
                        | Hit::Forward
                        | Hit::Reload
                        | Hit::NewTab
                        | Hit::Star
                        | Hit::Translate
                        | Hit::Media
                )
            );
        let changed = h != self.hover;
        self.hover = h;
        if self.arc_overlay_contains(x, y) {
            self.anim.clear();
            if let Some(h) = h {
                self.anim.insert(h, 1.0);
            }
        }
        if changed && self.set.arc.enabled && self.set.arc.hidden && overlay_hit {
            self.arc_overlay_invalidate();
            return false;
        }
        changed
    }

    // ---- list pages ----

    /// The open folder, or empty when nothing is left in it.
    pub(super) fn open_dir(&self) -> &str {
        if self.marks.iter().any(|m| m.folder == self.mark_dir) { &self.mark_dir } else { "" }
    }

    pub(super) fn mark_rows(&self) -> Vec<Entry> {
        if self.seek.trim().is_empty() {
            entries(&self.marks, self.open_dir())
        } else {
            store::seek_marks(&self.marks, &self.seek)
        }
    }

    /// Memory per site, the largest first, and at the end what all tabs share.
    fn mem_sites(&self) -> Vec<Site> {
        let mut all: Vec<Site> = Vec::new();
        let mut rest: u64 = self.mem.iter().map(|m| m.bytes).sum();
        for t in self.tabs.iter().filter(|t| t.page == Page::Web && !t.url.is_empty()) {
            let place = t.view.as_ref().map_or(0, |v| v.place());
            // One process can show several pages; they share it evenly.
            let bytes: u64 = self.mem.iter().filter(|m| place != 0 && m.pages.contains(&place)).map(|m| m.bytes / m.pages.len() as u64).sum();
            rest = rest.saturating_sub(bytes);
            let host = host_of(&t.url);
            let at = all.iter().position(|s| host_of(&s.url) == host).unwrap_or_else(|| {
                all.push(Site { url: t.url.clone(), tabs: 0, asleep: 0, id: t.id, always: store::on_site(&self.set.awake, &t.url), bytes: 0 });
                all.len() - 1
            });
            let s = &mut all[at];
            s.tabs += 1;
            s.asleep += t.sleeps() as usize;
            s.bytes += bytes;
        }
        all.sort_by_key(|s| std::cmp::Reverse(s.bytes));
        all.push(Site { url: String::new(), tabs: 0, asleep: 0, id: 0, always: false, bytes: rest });
        all
    }

    fn row_count(&self) -> usize {
        match self.tabs[self.active].page {
            Page::History => self.history.len(),
            Page::Bookmarks => self.mark_rows().len(),
            Page::Memory => self.mem_sites().len(),
            _ => 0,
        }
    }

    /// Title, description, text on the right, removable. `marks`: the rows of the bookmark page.
    fn row(&self, i: usize, marks: &[Entry]) -> (String, String, String, bool) {
        match self.tabs[self.active].page {
            Page::History => {
                let v = &self.history[self.history.len() - 1 - i];
                (v.title.clone(), v.url.clone(), when(v.time), true)
            }
            Page::Bookmarks => match marks[i] {
                Entry::Up => (tr("Semua bookmark").into(), String::new(), String::new(), false),
                Entry::Folder(i, n) => (self.marks[i].folder.clone(), String::new(), trf("{} bookmark", &[&n]), true),
                Entry::Mark(i) => {
                    // Results come from every folder, so each one tells where it is.
                    let place = if self.seek.trim().is_empty() { String::new() } else { self.marks[i].folder.clone() };
                    (self.marks[i].title.clone(), self.marks[i].url.clone(), place, true)
                }
            },
            _ => Default::default(),
        }
    }

    fn row_click(&mut self, i: usize) {
        match self.cur().page {
            Page::History => {
                if i < self.history.len() {
                    let u = self.history[self.history.len() - 1 - i].url.clone();
                    self.open_new(&u);
                }
            }
            Page::Bookmarks => {
                match self.mark_rows().get(i) {
                    Some(Entry::Mark(i)) => {
                        let u = self.marks[*i].url.clone();
                        self.open_new(&u);
                    }
                    Some(Entry::Folder(i, _)) => self.handle(Ev::MarkDir(self.marks[*i].folder.clone())),
                    Some(Entry::Up) => self.handle(Ev::MarkDir(String::new())),
                    None => {}
                }
            }
            Page::Memory => {
                if let Some(s) = self.mem_sites().get(i).filter(|s| !s.url.is_empty()) {
                    post(Ev::Front(s.id));
                }
            }
            Page::Store => self.shop_click(i),
            _ => {}
        }
    }
}

/// Date in the chosen language. `short` uses the compact pattern.
fn date(t: &SYSTEMTIME, short: bool) -> String {
    use windows::Win32::Globalization::{GetDateFormatEx, DATE_LONGDATE, ENUM_DATE_FORMATS_FLAGS};
    let mut b = [0u16; 128];
    let loc = HSTRING::from(lang::code());
    let n = unsafe {
        if short {
            GetDateFormatEx(&loc, ENUM_DATE_FORMATS_FLAGS(0), Some(t), w!("d MMM"), Some(&mut b), None)
        } else {
            GetDateFormatEx(&loc, DATE_LONGDATE, Some(t), None, Some(&mut b), None)
        }
    };
    String::from_utf16_lossy(&b[..(n - 1).max(0) as usize])
}

/// Text of a window control.
fn win_text(h: HWND) -> String {
    let mut buf = [0u16; 2048];
    let n = unsafe { GetWindowTextW(h, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

fn ytdlp_key(url: &str, format: &crate::ytdlp::Format) -> String {
    format!("{url}\n{}\n{}", format.format_id, format.direct_url.as_deref().unwrap_or(""))
}

fn when(unix: u64) -> String {
    let ticks = (unix + 11_644_473_600) * 10_000_000;
    let ft = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    let (mut utc, mut loc) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe {
        let _ = FileTimeToSystemTime(&ft, &mut utc);
        let _ = SystemTimeToTzSpecificLocalTime(None, &utc, &mut loc);
    }
    format!("{} {:02}:{:02}", date(&loc, true), loc.wHour, loc.wMinute)
}

thread_local! {
    /// Files waiting for their turn, whether a dialog is already open, and the folder chosen last.
    static SAVES: std::cell::RefCell<(VecDeque<Save>, bool, Option<PathBuf>)> = const { std::cell::RefCell::new((VecDeque::new(), false, None)) };
}

/// Ask where to save, one file at a time: a page can start several downloads at once, and the dialog keeps
/// handling messages while it is open.
fn save_as(first: Save) {
    let busy = SAVES.with_borrow_mut(|s| {
        s.0.push_back(first);
        std::mem::replace(&mut s.1, true)
    });
    if busy {
        return;
    }
    while let Some(it) = SAVES.with_borrow_mut(|s| s.0.pop_front()) {
        let base = APP.with(|a| a.borrow().as_ref().map(|a| a.set.downloads.clone())).unwrap_or_default();
        let start = match &it {
            Save::File(a) => a.path.clone(),
            Save::Media(m, ..) => crate::media::suggested_path(m, &base),
        };
        let last = SAVES.with_borrow(|s| s.2.clone()).filter(|d| d.is_dir());
        let start = last.and_then(|d| Some(d.join(start.file_name()?))).unwrap_or(start);
        // Without a dialog the file goes to the usual folder, as if the option were off. It must never just vanish.
        let to = crate::save_file_as(MAIN.get(), &start, matches!(it, Save::File(_))).unwrap_or_else(|_| {
            Some(match &it {
                Save::File(a) => a.path.clone(),
                Save::Media(m, ..) => crate::media::suggested_path(m, &base),
            })
        });
        if let Some(d) = to.as_ref().and_then(|p| p.parent()) {
            SAVES.with_borrow_mut(|s| s.2 = Some(d.into()));
        }
        match (it, to) {
            (Save::File(a), to) => a.answer(to.as_deref()),
            (Save::Media(mut m, cookie, keep), Some(p)) => {
                m.title = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                m.quality.clear();
                dispatch(Ev::MediaTo(m, cookie, keep, p.parent().map(PathBuf::from).unwrap_or_default()));
            }
            (Save::Media(..), None) => {}
        }
    }
    SAVES.with_borrow_mut(|s| s.1 = false);
}

/// Whether the cursor is over the dragged item once it has traded places with the one that spans `spot`.
fn tab_fits(at: i32, spot: (i32, i32), len: i32, after: bool) -> bool {
    if after { at >= spot.1 - len } else { at < spot.0 + len }
}

#[cfg(not(windows))]
use crate::shell::show_file;

/// Open the folder of a file with the file selected.
#[cfg(windows)]
fn show_file(f: &std::path::Path) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", f.display())).spawn();
}

/// Tell the user about a failure that happened outside of `App`.
#[cfg(not(windows))]
pub fn fail(t: &'static str) {
    APP.with_borrow_mut(|a| a.iter_mut().for_each(|a| a.modals.push(Modal::Msg(tr(t).into()))));
    dispatch(Ev::Moved);
}

/// Only what needs a Windows dialog or closes the window; the rest is drawn in `ui`.
fn run_modal(m: Modal) {
    match m {
        Modal::PickImage => {
            if let Some(p) = crate::pick_image(MAIN.get()) {
                dispatch(Ev::PickedImage(p));
            }
        }
        Modal::ImportFile => {
            if let Some(p) = crate::pick_marks(MAIN.get()) {
                dispatch(Ev::Import(p));
            }
        }
        Modal::ImportPass => {
            if let Some(p) = crate::pick_csv(MAIN.get()) {
                dispatch(Ev::PassFile(p));
            }
        }
        Modal::ExportMarks => {
            if let Some(p) = crate::save_marks_as(MAIN.get()) {
                dispatch(Ev::ExportMarks(p));
            }
        }
        Modal::ExportData => {
            let t = unsafe { GetLocalTime() };
            let name = format!("gennium-{:04}-{:02}-{:02}.json", t.wYear, t.wMonth, t.wDay);
            if let Ok(Some(p)) = crate::save_file_as(MAIN.get(), std::path::Path::new(&name), true) {
                dispatch(Ev::DataOut(p));
            }
        }
        Modal::ImportData => {
            if let Some(p) = crate::pick_data(MAIN.get()) {
                dispatch(Ev::DataIn(p));
            }
        }
        Modal::SaveAs(s) => save_as(s),
        Modal::LoadCrx => {
            if let Some(p) = crate::pick_crx(MAIN.get()) {
                dispatch(Ev::CrxPicked(p));
            }
        }
        Modal::LoadFolder => {
            match crate::pick_folder(MAIN.get(), tr("Pilih folder ekstensi")) {
                Ok(Some(p)) => dispatch(Ev::FolderPicked(p)),
                Ok(None) => {}
                Err(e) => run_modal(Modal::Msg(format!("{}\n\n{e}", tr("Ekstensi tidak bisa dipasang.")))),
            }
        }
        Modal::DownloadDir => {
            if let Ok(Some(p)) = crate::pick_folder(MAIN.get(), tr("Pilih folder unduhan")) {
                dispatch(Ev::DownloadDir(p));
            }
        }
        Modal::TorrentFile => {
            if let Some(p) = crate::pick_torrent(MAIN.get()) {
                dispatch(Ev::TorrentAddPath(p));
            }
        }
        Modal::AskYtTools(t) => unsafe {
            let r = MessageBoxW(Some(MAIN.get()), &HSTRING::from(t), &HSTRING::from(look::NAME), MB_YESNO | MB_ICONINFORMATION);
            if r == IDYES {
                dispatch(Ev::ToolsInstall);
            }
        },
        Modal::Msg(t) => unsafe {
            MessageBoxW(Some(MAIN.get()), &HSTRING::from(t), &HSTRING::from(look::NAME), MB_OK | MB_ICONINFORMATION);
        },
        Modal::Private => {
            let r = std::env::current_exe().and_then(|e| {
                // A private window uses the settings of the profile that opened it.
                let profile = APP.with(|a| a.borrow().as_ref().map(|a| a.current_profile())).unwrap_or_default();
                std::process::Command::new(e).arg("--private").arg(format!("--profile={profile}")).spawn()
            });
            if let Err(e) = r {
                run_modal(Modal::Msg(format!("{}\n\n{e}", tr("Jendela privat gagal dibuka."))));
            }
        }
        Modal::Destroy => {
            crate::note::clear();
            let _ = unsafe { DestroyWindow(MAIN.get()) };
        }
        _ => {}
    }
}

/// Called after the main window has closed.
pub fn release_downloads() {
    crate::media::abandon_all();
    dl::release_after_engine();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alamat_pendek() {
        for (u, short) in [("https://www.a.example/", "a.example"), ("https://a.example/b/?c", "a.example/b/?c"), ("http://www.a.example/", "http://www.a.example"), ("gennium://settings", "gennium://settings")] {
            assert_eq!(ui::short(u), short);
        }
    }

    #[test]
    fn halaman_internal() {
        assert!(Page::from_url(own!("HISTORY/")) == Page::History);
        assert!(Page::from_url(own!("pengaturan")) == Page::Settings);
        assert!(Page::from_url(own!("ngawur")) == Page::Home);
        assert_eq!(cr(0x112233).0, 0x332211);
    }
}
