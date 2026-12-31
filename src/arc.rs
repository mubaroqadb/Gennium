//! Independent Arc sidebar. Shared tabs and WebViews remain owned by App.
use super::*;

#[cfg(windows)]
#[path = "arc_window.rs"]
mod corner;

// Legacy profiles explicitly serialized side_tabs even when it was false.
// Only profiles without either choice should receive the new default.
#[derive(serde::Deserialize)]
#[serde(try_from = "serde_json::Value")]
struct ProfileSettings(Settings);

impl TryFrom<serde_json::Value> for ProfileSettings {
    type Error = serde_json::Error;
    fn try_from(value: serde_json::Value) -> Result<Self, Self::Error> {
        let unconfigured = value.get("side_tabs").is_none() && value.get("arc").is_none();
        let mut settings: Settings = serde_json::from_value(value)?;
        if unconfigured {
            settings.arc.enabled = true;
        }
        Ok(Self(settings))
    }
}

pub(in crate::app) fn profile_settings(dir: &std::path::Path) -> Settings {
    load::<ProfileSettings>(dir, "pengaturan.json")
        .map(|profile| profile.0)
        .unwrap_or_else(|| Settings {
            arc: ArcPreferences {
                enabled: true,
                ..Default::default()
            },
            lang: lang::first(),
            ..Default::default()
        })
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Background,
    Toggle,
    Resize,
    Node(ArcKey),
    Header(u64),
    Move(u64, u64),
    OpenFolder(u64),
    ChooseFolder(u64),
    Create(u64),
    Rename(u64),
    Delete(u64),
    DeleteWithTabs(u64),
    FolderColors(u64),
    Window(u8),
    BookmarkPage,
    TranslatePage,
    Remove(u64),
    Sleep(u64),
    Clear,
    Email,
    CopyLink,
    FindPage,
    Ads,
    Night,
    Manage,
    Shop,
    Install,
    Footprint,
    Spaces,
    ShowDownloads,
    GridPage(usize),
    PinsPage(usize, bool),
}

pub(super) const NAME: u8 = 249;
const ROOT: u64 = 0;
const GRID: u64 = u64::MAX;
use Action::*;
use ArcKey::{Folder, Tab as Leaf};

#[derive(Default)]
pub(in crate::app) struct State {
    nodes: Vec<ArcNode>,
    scroll: i32,
    wheel_remainder: i32,
    grid_page: usize,
    pins_page: usize,
    naming: Option<(u64, bool)>,
    #[cfg(windows)]
    inline_rename: Option<(u64, bool)>,
    #[cfg(windows)]
    inline_replace: bool,
    dragging: bool,
    pointer: (i32, i32),
    reveal: Option<u64>,
    preview: Preview,
    #[cfg(windows)]
    corner: corner::Corner,
    #[cfg(windows)]
    overlay: Option<HWND>,
    #[cfg(windows)]
    overlay_region: (i32, i32, i32, i32),
    #[cfg(windows)]
    overlay_screen: (i32, i32, i32, i32),
}

// The stored preference remains hidden throughout a preview. Only a click
// on the visibility button (or the existing focus shortcut) changes it.
#[derive(Default)]
struct Preview {
    frame: u8,
    leaving: Option<Instant>,
    closing: bool,
    keep_open_under_pointer: bool,
}
impl Preview {
    const FRAMES: u8 = 8;
    fn tick(&mut self, now: Instant, edge: bool, inside: bool, held: bool) -> bool {
        let old = self.frame;
        if edge || self.frame > 0 && (inside || held) {
            self.closing = false;
            self.leaving = None;
        } else if self.frame == 0 {
            return false;
        } else if now.duration_since(*self.leaving.get_or_insert(now)) >= Duration::from_millis(60)
        {
            self.closing = true;
        }
        if self.closing {
            self.frame -= 1;
        } else {
            self.frame = (self.frame + 1).min(Self::FRAMES);
        }
        old != self.frame
    }
    fn extent(&self, w: i32) -> i32 {
        if self.frame == 0 {
            0
        } else {
            w
        }
    }
    fn offset(&self, distance: i32) -> i32 {
        if self.frame == 0 {
            return -distance;
        }
        let t = f32::from(self.frame) / f32::from(Self::FRAMES);
        let spring = -(1. - t) + 0.65 * (std::f32::consts::PI * t).sin();
        (distance as f32 * spring).round() as i32
    }
}

struct Destination {
    parent: u64,
    relative: Option<(ArcKey, bool)>,
    valid: bool,
}

fn remap(nodes: &[ArcNode], map: &HashMap<u64, u64>) -> Vec<ArcNode> {
    nodes
        .iter()
        .filter_map(|node| {
            let mut n = node.clone();
            if let Leaf(id) = n.key {
                n.key = Leaf(*map.get(&id)?);
            }
            Some(n)
        })
        .collect()
}
impl State {
    pub(in crate::app) fn snapshot(&self, tabs: &[Tab]) -> Vec<ArcNode> {
        let map = tabs
            .iter()
            .filter(|t| t.burn.is_none())
            .enumerate()
            .filter(|(_, t)| t.pinned)
            .map(|(i, t)| (t.id, i as u64))
            .collect();
        remap(&self.nodes, &map)
    }
    pub(in crate::app) fn restore(&mut self, nodes: Vec<ArcNode>, map: &HashMap<u64, u64>) {
        self.nodes = remap(&nodes, map);
        let mut seen = HashSet::new();
        self.nodes
            .retain(|n| seen.insert(n.key) && !matches!(n.key, Folder(ROOT | GRID)));
        for i in 0..self.nodes.len() {
            let n = &self.nodes[i];
            if !self.accepts(n.key, n.parent) {
                self.nodes[i].parent = ROOT;
            }
        }
    }
    fn get(&self, key: ArcKey) -> Option<&ArcNode> {
        self.nodes.iter().find(|n| n.key == key)
    }
    fn accepts(&self, key: ArcKey, mut parent: u64) -> bool {
        if parent == GRID {
            return matches!(key, Leaf(_));
        }
        for _ in 0..=self.nodes.len() {
            if parent == ROOT {
                return true;
            }
            if key == Folder(parent) {
                return false;
            }
            let Some(n) = self.get(Folder(parent)) else {
                return false;
            };
            parent = n.parent;
        }
        false
    }
    fn place(&mut self, key: ArcKey, parent: u64, relative: Option<(ArcKey, bool)>) {
        if !self.accepts(key, parent) || relative.is_some_and(|(k, _)| k == key) {
            return;
        }
        let mut n = if let Some(i) = self.nodes.iter().position(|n| n.key == key) {
            self.nodes.remove(i)
        } else {
            ArcNode {
                key,
                parent,
                name: String::new(),
                collapsed: false,
                color: 0,
            }
        };
        n.parent = parent;
        let i = relative
            .and_then(|(k, after)| {
                self.nodes
                    .iter()
                    .position(|n| n.key == k)
                    .map(|i| i + after as usize)
            })
            .unwrap_or(self.nodes.len());
        self.nodes.insert(i, n);
        if let Some(f) = self.nodes.iter_mut().find(|n| n.key == Folder(parent)) {
            f.collapsed = false;
        }
    }
    fn delete_folder(&mut self, id: u64) {
        let Some(parent) = self.get(Folder(id)).map(|n| n.parent) else {
            return;
        };
        self.nodes.retain(|n| n.key != Folder(id));
        for n in &mut self.nodes {
            if n.parent == id {
                n.parent = parent;
            }
        }
    }
    fn rows(&self) -> Vec<(ArcKey, i32)> {
        self.rows_with_active(None)
    }
    fn rows_with_active(&self, active: Option<u64>) -> Vec<(ArcKey, i32)> {
        let mut children = HashMap::<u64, Vec<&ArcNode>>::new();
        for n in self.nodes.iter().rev() {
            children.entry(n.parent).or_default().push(n);
        }
        let mut stack = vec![(ROOT, 0)];
        let mut rows = Vec::new();
        while let Some((parent, level)) = stack.pop() {
            if let Some(items) = children.get_mut(&parent) {
                if let Some(n) = items.pop() {
                    stack.push((parent, level));
                    rows.push((n.key, level));
                    if let Folder(id) = n.key {
                        if !n.collapsed {
                            stack.push((id, level + 1));
                        } else if active.is_some_and(|tab| self.folder_contains(id, tab)) {
                            // Surface only the awake active tab from a collapsed folder.
                            rows.push((Leaf(active.unwrap()), level + 1));
                        }
                    }
                }
            }
        }
        rows
    }
    fn folder_contains(&self, folder: u64, tab: u64) -> bool {
        let Some(node) = self.get(Leaf(tab)) else { return false };
        let mut parent = node.parent;
        while parent != ROOT && parent != GRID {
            if parent == folder { return true; }
            let Some(node) = self.get(Folder(parent)) else { return false };
            parent = node.parent;
        }
        false
    }
    fn descendants(&self, root: u64, all: bool) -> Vec<(ArcKey, i32)> {
        let mut children = HashMap::<u64, Vec<&ArcNode>>::new();
        for n in self.nodes.iter().rev() {
            children.entry(n.parent).or_default().push(n);
        }
        let mut stack = vec![(root, 0)];
        let mut rows = Vec::new();
        while let Some((parent, level)) = stack.pop() {
            if let Some(items) = children.get_mut(&parent) {
                if let Some(n) = items.pop() {
                    stack.push((parent, level));
                    rows.push((n.key, level));
                    if let Folder(id) = n.key {
                        if all || !n.collapsed {
                            stack.push((id, level + 1));
                        }
                    }
                }
            }
        }
        rows
    }
}

fn entry(glyph: &'static str, text: &str, a: Action) -> Item {
    Item {
        look: Look::Row,
        glyph,
        text: text.into(),
        key: String::new(),
        on: false,
        ev: Some(Ev::Arc(a)),
    }
}
impl App {
    #[cfg(windows)]
    pub(in crate::app) fn arc_overlay_contains(&self, x: i32, y: i32) -> bool {
        if !self.set.arc.enabled || !self.set.arc.hidden || self.arc.preview.frame == 0 {
            return false;
        }
        let w = self.client_w();
        let visible = self.arc_width(w);
        let left = self.arc_x(w);
        x >= left && x < left + visible && y >= self.chrome_h() && y < self.content.bottom
    }

    // The native AppKit and GTK windows render the Arc sidebar in their own
    // host window. The transient Win32 overlay implementation is kept on the
    // Windows backend, where its separate HWND and message procedure exist.
    #[cfg(not(windows))]
    pub(in crate::app) fn arc_overlay_contains(&self, _x: i32, _y: i32) -> bool { false }

    #[cfg(not(windows))]
    pub(in crate::app) fn arc_overlay_invalidate(&self) {}

    #[cfg(not(windows))]
    pub(in crate::app) fn arc_overlay_update(&mut self) {}

    #[cfg(not(windows))]
    pub(in crate::app) fn arc_overlay_edit_attached(&self) -> bool { false }

    #[cfg(not(windows))]
    pub(in crate::app) fn arc_corner_timer(&mut self) {}

    pub(in crate::app) fn arc_contains(&self, x: i32, y: i32) -> bool {
        if !self.set.arc.enabled || y < self.content.top {
            return false;
        }
        let w = self.client_w();
        let left = self.arc_x(w);
        x >= left && x < left + self.arc_width(w)
    }
    fn arc_reconcile(&mut self) {
        let mut pins: HashSet<_> = self
            .tabs
            .iter()
            .filter(|t| t.pinned)
            .map(|t| t.id)
            .collect();
        self.arc.nodes.retain(|n| match n.key {
            Leaf(id) => pins.remove(&id),
            Folder(_) => true,
        });
        for t in &self.tabs {
            if pins.contains(&t.id) {
                self.arc.nodes.push(ArcNode {
                    key: Leaf(t.id),
                    parent: ROOT,
                    name: String::new(),
                    collapsed: false,
                    color: 0,
                });
            }
        }
    }
    fn arc_can_move(&self, key: ArcKey, parent: u64) -> bool {
        if !self.arc.accepts(key, parent) {
            return false;
        }
        let Leaf(id) = key else { return true };
        let Some(i) = self.index(id) else {
            return false;
        };
        let t = &self.tabs[i];
        if t.burn.is_some() {
            return false;
        }
        if parent != GRID {
            return true;
        }
        if t.page != Page::Web || t.url.is_empty() {
            return false;
        }
        // Reorder an existing shortcut without duplicating a site from a second tab.
        self.arc.get(key).is_some_and(|n| n.parent == GRID)
            || !self.arc.nodes.iter().any(|n| {
                let Leaf(other) = n.key else { return false };
                n.parent == GRID
                    && self
                        .index(other)
                        .is_some_and(|j| self.tabs[j].pinned && self.tabs[j].url == t.url)
            })
    }

    pub(super) fn arc_tab_menu(&self, v: &mut Vec<Item>, id: u64) {
        let Some(i) = self.index(id) else { return };
        let t = &self.tabs[i];
        if t.burn.is_some() {
            return;
        }
        if t.page == Page::Web && t.pinned {
            v.push(if t.sleeps() {
                entry("\u{E711}", "Remove pinned tab", Remove(id))
            } else {
                entry("\u{E738}", "Close and Keep Pinned", Sleep(id))
            });
        }
        let current = self.arc.get(Leaf(id)).map(|n| n.parent);
        if current == Some(GRID) {
            v.push(entry("\u{E734}", "Remove from Essentials", Move(id, ROOT)));
        } else if self.arc_can_move(Leaf(id), GRID) {
            v.push(entry("\u{E734}", "Move to Essentials", Move(id, GRID)));
        }
        if self
            .arc
            .nodes
            .iter()
            .any(|n| matches!(n.key,Folder(f) if Some(f)!=current))
        {
            v.push(entry("\u{E8B7}", "Move to Folder…", ChooseFolder(id)));
        }
        v.push(entry("\u{E8F4}", "Add Folder", Create(ROOT)));
    }

    fn arc_folder_picker(&mut self, id: u64) {
        let mut v = Vec::new();
        let current = self.arc.get(Leaf(id)).map(|n| n.parent);
        let mut path = Vec::new();
        for (key, level) in self.arc.descendants(ROOT, true) {
            if let Folder(f) = key {
                path.truncate(level as usize);
                path.push(self.arc.get(key).unwrap().name.as_str());
                if current != Some(f) {
                    v.push(entry("\u{E8B7}", &path.join(" / "), Move(id, f)));
                }
            }
        }
        if !v.is_empty() {
            self.open_menu(v, 310, 74, None);
        }
    }

    fn arc_open_folder(&mut self, id: u64) {
        let first = self
            .arc
            .descendants(id, true)
            .into_iter()
            .find_map(|(key, _)| match key {
                Leaf(t) => self.index(t),
                _ => None,
            });
        if let Some(i) = first {
            let mut key = Leaf(self.tabs[i].id);
            while let Some(n) = self.arc.nodes.iter_mut().find(|n| n.key == key) {
                n.collapsed = false;
                if n.parent == ROOT {
                    break;
                }
                key = Folder(n.parent);
            }
            self.activate(i);
            self.save_all();
        }
    }

    pub(in crate::app) fn arc_context(&mut self, a: Action) {
        match a {
            Node(Leaf(id)) | Remove(id) | Sleep(id) => {
                if let Some(i) = self.index(id) {
                    self.modals.push(Modal::TabMenu(id, self.tabs[i].muted))
                }
            }
            Node(Folder(id)) => {
                let Some(n) = self.arc.get(Folder(id)) else {
                    return;
                };
                let mut v = vec![];
                if self
                    .arc
                    .descendants(id, true)
                    .iter()
                    .any(|(k, _)| matches!(k, Leaf(_)))
                {
                    v.push(entry("\u{E838}", "Open Folder", OpenFolder(id)));
                }
                v.push(entry(
                    if n.collapsed { "\u{E70D}" } else { "\u{E70E}" },
                    if n.collapsed { "Expand" } else { "Collapse" },
                    Node(Folder(id)),
                ));
                v.push(entry("\u{E8F4}", "Add Subfolder", Create(id)));
                let mut colors = entry("\u{E7C3}", "Folder Color", FolderColors(id));
                colors.key = "›".into();
                v.push(colors);
                v.push(entry("\u{E70F}", "Rename Folder", Rename(id)));
                v.push(entry("\u{E74D}", "Delete Folder and keep tabs", Delete(id)));
                v.push(entry(
                    "\u{E74D}",
                    "Delete Folder and Tabs",
                    DeleteWithTabs(id),
                ));
                self.open_menu(v, 268, 80, None);
            }
            Background | Header(_) | Clear => self.open_menu(
                vec![
                    entry("\u{E8F4}", "Add Folder", Create(ROOT)),
                    Item { look: Look::Row, glyph: "", text: String::new(), key: String::new(), on: false, ev: None },
                    Item { look: Look::Row, glyph: "\u{E710}", text: "New Tab".into(), key: String::new(), on: false, ev: Some(Ev::Cmd(Cmd::NewTab)) },
                    Item { look: Look::Row, glyph: "\u{E8FD}", text: "Horizontal Tabs".into(), key: String::new(), on: false, ev: Some(Ev::TabLayout(false)) },
                    Item { look: Look::Row, glyph: "\u{E8FD}", text: "Vertical Tabs".into(), key: String::new(), on: false, ev: Some(Ev::TabLayout(true)) },
                ],
                240,
                73,
                None,
            ),
            _ => {}
        }
    }
    pub(in crate::app) fn arc_folder_color(&mut self, id: u64, color: u8) {
        if let Some(node) = self.arc.nodes.iter_mut().find(|node| node.key == Folder(id)) {
            node.color = color.min(FOLDER_COLORS.len() as u8);
            self.save_all();
            let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
            self.arc_overlay_invalidate();
        }
    }
    pub(super) fn arc_name(&mut self, text: &str) {
        let Some((id, new)) = self.arc.naming.take() else {
            return;
        };
        let name: String = text.trim().chars().take(100).collect();
        if name.is_empty() {
            return;
        }
        let target = if new {
            let next = (1..GRID)
                .find(|&i| self.arc.get(Folder(i)).is_none())
                .unwrap();
            self.arc.place(Folder(next), id, None);
            next
        } else {
            id
        };
        if let Some(n) = self.arc.nodes.iter_mut().find(|n| n.key == Folder(target)) {
            n.name = name;
        }
        self.save_all();
    }

    #[cfg(windows)]
    fn arc_inline_begin(&mut self, id: u64, new: bool) {
        if self.arc_name_edit.is_invalid() {
            return;
        }
        let Some(name) = self.arc.get(Folder(id)).map(|node| node.name.clone()) else {
            return;
        };
        self.arc.inline_rename = Some((id, new));
        self.arc.inline_replace = true;
        unsafe {
            let _ = SetWindowTextW(self.arc_name_edit, &HSTRING::from(name));
        }
        self.arc_inline_position();
        self.arc_overlay_invalidate();
        let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
    }

    #[cfg(windows)]
    fn arc_inline_position(&mut self) {
        let Some((id, _)) = self.arc.inline_rename else {
            return;
        };
        let Some((row, _)) = self
            .hits
            .iter()
            .rev()
            .find(|(_, hit)| *hit == Hit::Arc(Node(Folder(id))))
            .copied()
        else {
            return;
        };
        let target = Hit::Arc(Node(Folder(id)));
        let colors = self.col();
        let mut row_color = lerp(colors.bar, colors.field, 0.36);
        row_color = lerp(row_color, colors.hover, self.glow(target) * 0.65);
        if self.pressed == Some(target) {
            row_color = lerp(row_color, self.ac(), 0.24);
        }
        let color = cr(row_color);
        let (old_color, old_brush) = ARC_INLINE_EDIT_COLORS.get();
        if old_color != color || old_brush.is_invalid() {
            let brush = unsafe { CreateSolidBrush(color) };
            if !brush.is_invalid() {
                if !old_brush.is_invalid() {
                    unsafe {
                        let _ = DeleteObject(old_brush.into());
                    }
                }
                ARC_INLINE_EDIT_COLORS.set((color, brush));
            }
        }
        let Some(node) = self.arc.get(Folder(id)) else {
            return;
        };
        let mut level = 0;
        let mut parent = node.parent;
        while parent != ROOT && parent != GRID && level < 6 {
            level += 1;
            let Some(next) = self.arc.get(Folder(parent)) else {
                break;
            };
            parent = next.parent;
        }
        let indent = (self.s(15) * level).min((row.right - row.left - self.s(155)).max(0));
        let left = row.left + self.s(38) + indent;
        let height = self.s(22).min((row.bottom - row.top).max(1));
        let edit = rect(
            left,
            row.top + ((row.bottom - row.top) - height) / 2,
            (row.right - self.s(30) - left).max(self.s(20)),
            height,
        );
        let parent = if self.set.arc.hidden && self.arc.preview.frame > 0 {
            self.arc.overlay.unwrap_or(self.hwnd)
        } else {
            self.hwnd
        };
        unsafe {
            if GetParent(self.arc_name_edit).ok() != Some(parent) {
                let _ = SetParent(self.arc_name_edit, Some(parent));
            }
            let _ = SetWindowPos(
                self.arc_name_edit,
                None,
                edit.left,
                edit.top,
                edit.right - edit.left,
                edit.bottom - edit.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let _ = SendMessageW(self.arc_name_edit, 0x00D3, Some(WPARAM(3)), Some(LPARAM(0)));
            let visible =
                GetWindowLongPtrW(self.arc_name_edit, GWL_STYLE) as u32 & WS_VISIBLE.0 != 0;
            if !visible {
                let _ = ShowWindow(self.arc_name_edit, SW_SHOWNA);
                let _ = SetFocus(Some(self.arc_name_edit));
                let _ = SendMessageW(
                    self.arc_name_edit,
                    0x00B1,
                    Some(WPARAM(0)),
                    Some(LPARAM(-1)),
                );
            }
        }
    }

    #[cfg(windows)]
    pub(in crate::app) fn arc_inline_finish(&mut self, commit: bool) {
        let Some((id, new)) = self.arc.inline_rename.take() else {
            return;
        };
        self.arc.inline_replace = false;
        let text = crate::app::win_text(self.arc_name_edit);
        unsafe {
            let _ = ShowWindow(self.arc_name_edit, SW_HIDE);
            if GetParent(self.arc_name_edit).ok() != Some(self.hwnd) {
                let _ = SetParent(self.arc_name_edit, Some(self.hwnd));
            }
            if GetFocus() == self.arc_name_edit {
                let _ = SetFocus(Some(self.hwnd));
            }
        }
        if commit {
            self.arc.naming = Some((id, false));
            self.arc_name(&text);
        } else if new {
            self.arc.delete_folder(id);
            self.save_all();
        }
        if self.set.arc.hidden && self.arc.preview.frame > 0 {
            let mut point = POINT::default();
            if unsafe { GetCursorPos(&mut point) }.is_ok() {
                let _ = unsafe { ScreenToClient(self.hwnd, &mut point) };
                self.arc.preview.keep_open_under_pointer =
                    self.arc_overlay_contains(point.x, point.y);
                self.arc_preview_pointer(point.x, point.y, true, false, Instant::now());
            }
        }
        self.arc_overlay_invalidate();
        let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
    }

    #[cfg(windows)]
    pub(crate) fn arc_inline_replace_pending(&self) -> bool {
        self.arc.inline_replace
    }

    #[cfg(windows)]
    pub(in crate::app) fn arc_inline_typed(&mut self) {
        self.arc.inline_replace = false;
    }

    fn arc_move(&mut self, key: ArcKey, parent: u64, relative: Option<(ArcKey, bool)>) {
        if !self.arc_can_move(key, parent) {
            return;
        }
        if let (Leaf(id), Some((Leaf(target), after))) = (key, relative) {
            let (Some(source_index), Some(target_index)) = (self.index(id), self.index(target))
            else {
                return;
            };
            if !self.tabs[source_index].pinned && !self.tabs[target_index].pinned {
                let active = self.tabs[self.active].id;
                let moved = self.tabs.remove(source_index);
                let Some(target_index) = self.index(target) else {
                    return;
                };
                self.tabs.insert(target_index + usize::from(after), moved);
                self.active = self.index(active).unwrap_or(self.active);
                self.save_all();
                return;
            }
        }
        if let Leaf(id) = key {
            let Some(i) = self.index(id) else { return };
            if !self.tabs[i].pinned {
                self.handle(Ev::Pin(id));
            }
        }
        self.arc.place(key, parent, relative);
        self.save_all();
    }
    pub(in crate::app) fn arc_drag(&mut self, x: i32, y: i32) -> bool {
        self.arc.pointer = (x, y);
        self.hover = self.find(x, y);
        if !hit(&self.held, x, y) {
            self.arc.dragging = true;
        }
        #[cfg(windows)]
        if self.set.arc.hidden {
            self.arc_overlay_invalidate();
        }
        true
    }
    // Painting and release use the same destination and validity rules.
    fn arc_destination(
        &self,
        source: ArcKey,
        r: RECT,
        action: Action,
        x: i32,
        y: i32,
    ) -> Option<Destination> {
        let (parent, relative) = match action {
            Header(parent) => (parent, None),
            Node(target) if source == target => return None,
            Node(Folder(id))
                if matches!(source, Leaf(_))
                    || (y - (r.top + r.bottom) / 2).abs() < (r.bottom - r.top) / 4 =>
            {
                (id, None)
            }
            Node(target) => {
                let parent = self.arc.get(target).map(|node| node.parent).or_else(|| {
                    let Leaf(id) = target else { return None };
                    self.index(id)
                        .filter(|&index| !self.tabs[index].pinned)
                        .map(|_| ROOT)
                })?;
                let after = if parent == GRID {
                    x > (r.left + r.right) / 2
                } else {
                    y > (r.top + r.bottom) / 2
                };
                (parent, Some((target, after)))
            }
            _ => return None,
        };
        Some(Destination {
            parent,
            relative,
            valid: self.arc_can_move(source, parent),
        })
    }

    fn arc_drop(&mut self, key: ArcKey, x: i32, y: i32) {
        let Some((r, Hit::Arc(to))) = self
            .hits
            .iter()
            .rev()
            .find(|(r, b)| matches!(b, Hit::Arc(Node(_) | Header(_))) && hit(r, x, y))
            .copied()
        else {
            return;
        };
        if let Some(d) = self.arc_destination(key, r, to, x, y).filter(|d| d.valid) {
            self.arc_move(key, d.parent, d.relative);
        }
    }

    fn arc_indicator(&self, c: &Canvas, start: usize, top: i32) {
        let Some(Hit::Arc(Node(source))) = self.pressed.filter(|_| self.arc.dragging) else {
            return;
        };
        let (mx, my) = self.arc.pointer;
        let (x, y) = (
            mx - self.arc_x(self.client_w()) - self.s(6),
            my - self.content.top - top,
        );
        if y < 0 {
            return;
        }
        let Some((r, Hit::Arc(to))) = self.hits[start..]
            .iter()
            .rev()
            .find(|(r, b)| matches!(b, Hit::Arc(Node(_) | Header(_))) && hit(r, x, y))
            .copied()
        else {
            return;
        };
        let Some(d) = self.arc_destination(source, r, to, x, y) else {
            return;
        };
        let glow = self.glow(Hit::Arc(to));
        let color = if d.valid { self.ac() } else { 0xe0263c };
        let pad = self.s(2) + (self.s(5) as f32 * (1. - glow)) as i32;
        if let Some((_, after)) = d.relative.filter(|_| d.valid) {
            let line = if d.parent == GRID {
                rect(
                    if after { r.right } else { r.left } - self.s(1),
                    r.top + pad,
                    self.s(3),
                    r.bottom - r.top - 2 * pad,
                )
            } else {
                rect(
                    r.left + pad,
                    if after { r.bottom } else { r.top } - self.s(1),
                    r.right - r.left - 2 * pad,
                    self.s(3),
                )
            };
            c.round(&line, self.s(1), op(color));
        } else {
            c.round(&r, self.s(9), (((30. + glow * 35.) as u32) << 24) | color);
            c.ring(
                &inset(&r, self.s(1)),
                self.s(9),
                self.s(2),
                op(color),
                op(color),
            );
        }
    }
    pub(in crate::app) fn arc_action(&mut self, a: Action) {
        if !self.set.arc.enabled {
            return;
        }
        match a {
            Toggle => self.arc_toggle(),
            Spaces => self.modals.push(Modal::ProfileMenu),
            ShowDownloads => self.arc_downloads_toggle(),
            GridPage(i) => self.arc.grid_page = i,
            PinsPage(i, _) => self.arc.pins_page = i,
            Background | Resize | Header(_) => {}
            Node(Folder(id)) => {
                if let Some(n) = self.arc.nodes.iter_mut().find(|n| n.key == Folder(id)) {
                    n.collapsed = !n.collapsed;
                }
                self.save_all();
            }
            Node(Leaf(id)) => {
                if let Some(i) = self.index(id) {
                    self.activate(i);
                }
            }
            OpenFolder(id) => self.arc_open_folder(id),
            FolderColors(_) => {}
            ChooseFolder(id) => self.arc_folder_picker(id),
            Move(id, parent) => self.arc_move(Leaf(id), parent, None),
            Create(id) => {
                if id == ROOT {
                    self.arc.naming = Some((id, true));
                    self.open_name(NAME, "");
                } else {
                    #[cfg(windows)]
                    {
                        let Some(next) = (1..GRID).find(|&i| self.arc.get(Folder(i)).is_none())
                        else {
                            return;
                        };
                        self.arc.place(Folder(next), id, None);
                        if let Some(folder) =
                            self.arc.nodes.iter_mut().find(|n| n.key == Folder(next))
                        {
                            folder.name = "Subfolder".to_owned();
                        }
                        self.save_all();
                        self.arc_inline_begin(next, true);
                    }
                    #[cfg(not(windows))]
                    {
                        self.arc.naming = Some((id, true));
                        self.open_name(NAME, "");
                    }
                }
            }
            Rename(id) => {
                #[cfg(windows)]
                self.arc_inline_begin(id, false);
                #[cfg(not(windows))]
                {
                    let text = self
                        .arc
                        .get(Folder(id))
                        .map(|n| n.name.clone())
                        .unwrap_or_default();
                    self.arc.naming = Some((id, false));
                    self.open_name(NAME, &text);
                }
            }
            Delete(id) => {
                self.arc.delete_folder(id);
                self.save_all();
            }
            DeleteWithTabs(id) => self.arc_delete_with_tabs(id),
            Window(i) => match i {
                0 => self.window_action(Hit::Min),
                1 => self.window_action(Hit::Max),
                2 => self.window_action(Hit::Close),
                _ => {}
            },
            BookmarkPage => self.command(Cmd::Star),
            TranslatePage => self.modals.push(Modal::TranslateMenu),
            Sleep(id) => self.arc_sleep(id),
            Remove(id) => {
                if let Some(i) = self.index(id) {
                    if self.tabs[i].pinned
                        && !self.tabs[i].sleeps()
                        && self.tabs[i].page == Page::Web
                    {
                        return;
                    }
                    if self.tabs.len() == 1 {
                        self.open_new(own!("home"));
                    }
                    self.close(i, false);
                    self.save_all();
                }
            }
            Clear => self.arc_clear(),
            Email => {
                #[cfg(windows)]
                self.arc_share();
            }
            CopyLink => self.copied = crate::set_clip(self.hwnd, self.tabs[self.active].address()),
            FindPage => {
                #[cfg(windows)]
                if let (Some(v), Some(env)) = (&self.tabs[self.active].view, &self.env) {
                    v.focus();
                    if v.show_find(env).is_err() {
                        self.modals.push(Modal::Msg(
                            "Find is unavailable in this WebView2 version. Use Ctrl+F on the page."
                                .into(),
                        ));
                    }
                }
                #[cfg(target_os = "linux")]
                self.command(Cmd::Find);
            }
            Ads => self.set_option(TOGGLE, 0),
            Night => self.set_option(TOGGLE, 15),
            Manage => self.command(Cmd::Extensions),
            Shop => self.ext_act(0, ext::SHOP),
            Install => self.ext_act(0, ext::INSTALL),
            Footprint => self.modals.push(Modal::Carbon),
        }
    }

    fn arc_delete_with_tabs(&mut self, id: u64) {
        let descendants = self.arc.descendants(id, true);
        if self.arc.get(Folder(id)).is_none() {
            return;
        }
        let keys: Vec<_> = descendants
            .iter()
            .map(|(key, _)| *key)
            .chain(std::iter::once(Folder(id)))
            .collect();
        let tabs: Vec<_> = descendants
            .iter()
            .filter_map(|(key, _)| match key {
                Leaf(tab) if self.index(*tab).is_some() => Some(*tab),
                _ => None,
            })
            .collect();
        if !tabs.is_empty() && self.tabs.iter().all(|tab| tabs.contains(&tab.id)) {
            self.open_new(own!("home"));
        }
        for tab in tabs {
            if let Some(index) = self.index(tab) {
                self.close(index, true);
            }
        }
        self.arc.nodes.retain(|node| !keys.contains(&node.key));
        self.save_all();
    }
}

impl App {
    fn arc_sleep(&mut self, id: u64) {
        let Some(i) = self.index(id) else { return };
        let t = &self.tabs[i];
        if !t.pinned || t.sleeps() || t.page != Page::Web || t.creating {
            return;
        }
        if t.downloads > 0 || t.pip {
            self.modals.push(Modal::Msg(
                "Finish the download or exit picture-in-picture before putting this tab to sleep."
                    .into(),
            ));
            return;
        }
        if i == self.active {
            if let Some(j) = self
                .tabs
                .iter()
                .enumerate()
                .filter(|(j, t)| *j != i && !t.sleeps())
                .max_by_key(|(_, t)| t.seen)
                .map(|(j, _)| j)
            {
                self.activate(j);
                self.arc_home_no_selection();
            } else {
                self.open_new(own!("home"));
                self.arc_home_no_selection();
            }
        }
        let t = &mut self.tabs[i];
        if let Some(v) = &mut t.view {
            v.suspend();
        }
        if !t.sleeps() {
            t.let_go();
        }
        self.save_all();
    }
    fn arc_clear(&mut self) {
        let ids: Vec<_> = self
            .tabs
            .iter()
            .filter(|t| !t.pinned)
            .map(|t| t.id)
            .collect();
        if ids.is_empty() {
            return;
        }
        if !self.tabs[self.active].pinned {
            if let Some(i) = self.tabs.iter().position(|t| t.pinned && !t.sleeps()) {
                self.activate(i);
            } else {
                self.open_new(own!("home"));
            }
        }
        for id in ids {
            if let Some(i) = self.index(id) {
                if !self.tabs[i].pinned {
                    self.close(i, false);
                }
            }
        }
        self.save_all();
    }
    fn arc_list(&mut self, buf: &Surface, top: i32) {
        self.arc_reconcile();
        let dpi = self.dpi;
        let s = move |n: i32| n * dpi / 96;
        let (w, h) = (buf.w, buf.h - top);
        if h <= 0 {
            return;
        }
        let list = Surface::new(buf.dc, w - s(12), h);
        let c = Canvas::new(&list);
        let k = self.col();
        let bg = lerp(k.bar, k.field, 0.36);
        c.fill(&rect(0, 0, list.w, h), bg);
        let start = self.hits.len();
        let x = s(7);
        let wide = list.w - 2 * x;
        let cols = (wide / s(72)).clamp(2, 5);
        let grid: Vec<_> = self
            .arc
            .nodes
            .iter()
            .filter(|n| n.parent == GRID)
            .map(|n| n.key)
            .collect();
        let active_tab = self.tabs[self.active].id;
        let promoted_active = (self.tabs[self.active].pinned && !self.tabs[self.active].sleeps())
            .then_some(active_tab);
        let rows = promoted_active.map_or_else(|| self.arc.rows(), |id| self.arc.rows_with_active(Some(id)));
        let temp: Vec<_> = self
            .tabs
            .iter()
            .filter(|t| !t.pinned)
            .map(|t| Leaf(t.id))
            .collect();
        // Only temporary tabs have a pixel offset. If a fixed section cannot
        // fit, page its entries explicitly without moving the other sections.
        let step = s(42).min(h / 7).max(1);
        let grid_step = s(52).min(step + ((step - s(32)).max(0)));
        let header = s(32).min(step);
        let clear_h = s(36).min(step);
        let footer_h = s(48).min(step + ((step - s(36)).max(0)));
        let gap = s(22).min((h - 6 * step - grid_step).max(0));
        let budget = (h - footer_h - header - clear_h - 2 * step - gap).max(0);
        let grid_limit = ((budget - if rows.is_empty() { 0 } else { step }) / grid_step).max(1);
        let grid_lines = ((grid.len() as i32 + cols - 1) / cols).min(grid_limit);
        let grid_h = if grid.is_empty() {
            s(20).min(grid_step)
        } else {
            grid_lines * grid_step
        };
        let grid_slots = (grid_limit * cols) as usize;
        let grid_paged = grid.len() > grid_slots;
        let grid_size = grid_slots - grid_paged as usize;
        let pins_size = ((budget - grid_h) / step).max(1) as usize;
        let pages = rows.len().div_ceil(pins_size).max(1);
        let grid_pages = grid.len().div_ceil(grid_size).max(1);
        let active = self.tabs[self.active].id;
        let reveal = self.arc.reveal != Some(active);
        if reveal {
            self.arc.reveal = Some(active);
            if let Some(i) = grid.iter().position(|k| *k == Leaf(active)) {
                self.arc.grid_page = i / grid_size;
            }
            if let Some(i) = rows.iter().position(|(k, _)| *k == Leaf(active)) {
                self.arc.pins_page = i / pins_size;
            }
        }
        self.arc.grid_page = self.arc.grid_page.min(grid_pages - 1);
        self.arc.pins_page = self.arc.pins_page.min(pages - 1);
        let cw = (wide + s(4)) / cols;
        let cell = |n: i32| {
            rect(
                x + n % cols * cw,
                gap / 5 + n / cols * grid_step,
                cw - s(4),
                grid_step - s(5),
            )
        };
        self.hits.push((
            rect(x, 0, wide, grid_h + gap * 2 / 3),
            Hit::Arc(Header(GRID)),
        ));
        for (i, key) in grid
            .into_iter()
            .skip(self.arc.grid_page * grid_size)
            .take(grid_size)
            .enumerate()
        {
            self.arc_row(&c, cell(i as i32), key, 0, true);
        }
        if grid_paged {
            self.button(
                &c,
                cell(grid_size as i32),
                "\u{E76C}",
                Hit::Arc(GridPage((self.arc.grid_page + 1) % grid_pages)),
                true,
                Some(k.dim),
            );
        }
        c.fill(&rect(x, grid_h + gap * 2 / 3, wide, 1), k.hover);
        let mut y = grid_h + gap;
        let head = rect(x, y, wide, header);
        self.hits.push((head, Hit::Arc(Header(ROOT))));
        c.text("Pinned", &inset(&head, s(4)), &self.fonts.ui, k.dim, LEFT);
        if pages > 1 {
            let page = self.arc.pins_page;
            for (offset, glyph, next) in [
                (2, "\u{E76B}", (page + pages - 1) % pages),
                (1, "\u{E76C}", (page + 1) % pages),
            ] {
                self.button(
                    &c,
                    rect(head.right - header * offset, y, header, header),
                    glyph,
                    Hit::Arc(PinsPage(next, offset == 1)),
                    true,
                    Some(k.dim),
                );
            }
        }
        y += header;
        for &(key, level) in rows
            .iter()
            .skip(self.arc.pins_page * pins_size)
            .take(pins_size)
        {
            self.arc_row(&c, rect(x, y, wide, step - s(3)), key, level, false);
            y += step;
        }
        // Keep the divider stationary even on the last partial pins page.
        y = grid_h + gap + header + rows.len().min(pins_size) as i32 * step;
        let clear = rect(x + wide - s(72), y, s(72), clear_h);
        c.fill(
            &rect(x, y + clear_h / 2, clear.left - x, 1),
            k.hover,
        );
        let b = Hit::Arc(Clear);
        if !temp.is_empty() {
            self.hits.push((clear, b));
        }
        let fg = lerp(k.dim, self.ac(), self.glow(b));
        c.text(
            "\u{E74B}",
            &RECT {
                left: clear.left,
                right: clear.left + s(24),
                ..clear
            },
            &self.fonts.tiny,
            fg,
            CENTER,
        );
        c.text(
            "Clear",
            &RECT {
                left: clear.left + s(25),
                ..clear
            },
            &self.fonts.small,
            fg,
            LEFT,
        );
        y += clear_h;
        let r = rect(x, y, wide, step);
        self.hits.push((r, Hit::NewTab));
        if self.glow(Hit::NewTab) > 0.0 {
            c.round(&r, s(10), op(k.hover));
        }
        c.text(
            "\u{E710}",
            &rect(x, y, s(34), step),
            &self.fonts.icon,
            k.dim,
            CENTER,
        );
        c.text(
            "New Tab",
            &RECT {
                left: x + s(36),
                ..r
            },
            &self.fonts.ui,
            k.dim,
            LEFT,
        );
        let bottom = h - footer_h;
        let viewport = (bottom - y - step).max(0);
        let max = (temp.len() as i32 * step - viewport).max(0);
        if reveal {
            if let Some(i) = temp.iter().position(|k| *k == Leaf(active)) {
                let at = i as i32 * step;
                self.arc.scroll = self.arc.scroll.min(at).max(at + step - viewport);
            }
        }
        self.arc.scroll = self.arc.scroll.clamp(0, max);
        if viewport > 0 {
            // The surface bounds clip partial rows. Clamp their hit areas to
            // the same viewport so they never intercept New Tab or the footer.
            let pane = Surface::new(list.dc, list.w, viewport);
            let pc = Canvas::new(&pane);
            pc.fill(&rect(0, 0, list.w, viewport), bg);
            let first = self.hits.len();
            let mut at = -(self.arc.scroll % step);
            for key in temp.into_iter().skip((self.arc.scroll / step) as usize) {
                if at >= viewport {
                    break;
                }
                self.arc_row(&pc, rect(x, at, wide, step - s(3)), key, 0, false);
                at += step;
            }
            for (r, _) in &mut self.hits[first..] {
                r.top = y + step + r.top.max(0);
                r.bottom = y + step + r.bottom.min(viewport);
            }
            pane.place(&list, 0, y + step);
        }
        self.arc_footer(&c, rect(x, bottom, wide, footer_h));
        self.arc_indicator(&c, start, top);
        for (r, _) in &mut self.hits[start..] {
            r.left += s(6);
            r.right += s(6);
            r.top = top + r.top.max(0);
            r.bottom = top + r.bottom.min(h);
        }
        list.place(buf, s(6), top);
    }
    fn arc_footer(&mut self, c: &Canvas, r: RECT) {
        let k = self.col();
        let dpi = self.dpi;
        let s = move |v: i32| v * dpi / 96;
        c.fill(&rect(r.left, r.top, r.right - r.left, 1), k.hover);
        let height = (r.bottom - r.top - s(6)).min(s(36)).max(1);
        let y = r.top + (r.bottom - r.top - height) / 2;
        let downloads = rect(r.right - s(40), y, s(40), height);
        let spaces = rect(r.left, y, downloads.left - r.left - s(4), height);
        let b = Hit::Arc(Spaces);
        self.hits.push((spaces, b));
        let hot = self.glow(b);
        if hot > 0.0 || self.pressed == Some(b) {
            c.round(&spaces, s(9), op(lerp(k.field, k.hover, hot)));
        }
        let profile = self.current_profile();
        let name = if profile == "default" {
            tr("Utama")
        } else {
            &profile
        };
        let icon = rect(spaces.left, y, s(34), height);
        c.text(
            "\u{E77B}",
            &icon,
            &self.fonts.icon,
            lerp(k.dim, self.ac(), hot),
            CENTER,
        );
        c.text(
            name,
            &RECT {
                left: icon.right,
                right: spaces.right - s(24),
                ..spaces
            },
            &self.fonts.ui,
            k.text,
            LEFT,
        );
        c.text(
            "\u{E70E}",
            &RECT {
                left: spaces.right - s(24),
                ..spaces
            },
            &self.fonts.tiny,
            k.dim,
            CENTER,
        );
        let active = self.downloads_sidebar || self.tabs[self.active].page == Page::Downloads;
        self.button(
            c,
            downloads,
            "\u{E896}",
            Hit::Arc(ShowDownloads),
            true,
            Some(if active { self.ac() } else { k.dim }),
        );
        if self.dl_running() {
            let part = self.dl_label().1.clamp(0.0, 1.0);
            let diameter = (downloads.right - downloads.left)
                .min(downloads.bottom - downloads.top)
                - s(8);
            let center_x = (downloads.left + downloads.right) / 2;
            let center_y = (downloads.top + downloads.bottom) / 2;
            let ring = rect(
                center_x - diameter / 2,
                center_y - diameter / 2,
                diameter,
                diameter,
            );
            c.arc(&ring, s(2), op(lerp(k.field, k.dim, 0.55)), -90.0, 360.0);
            if part > 0.0 {
                c.arc(&ring, s(2), op(self.ac()), -90.0, part * 360.0);
            }
        }
    }

    pub(in crate::app) fn arc_wheel(&mut self, delta: i32) {
        let units = self.arc.wheel_remainder + delta * self.s(74);
        self.arc.wheel_remainder = units % 120;
        self.arc.scroll = (self.arc.scroll - units / 120).max(0);
    }

    fn arc_row(&mut self, c: &Canvas, r: RECT, key: ArcKey, level: i32, grid: bool) {
        let dpi = self.dpi;
        let s = move |n: i32| n * dpi / 96;
        let k = self.col();
        let b = Hit::Arc(Node(key));
        let g = self.glow(b);
        let selected = self.pressed == Some(b);
        let active = key == Leaf(self.tabs[self.active].id);
        let mut bg = if active {
            lerp(k.hover, self.ac(), 0.22)
        } else if grid {
            k.field
        } else {
            lerp(k.bar, k.field, 0.36)
        };
        bg = lerp(bg, k.hover, g * 0.65);
        if selected {
            bg = lerp(bg, self.ac(), 0.24);
        }
        c.round(&r, s(10), op(bg));
        self.hits.push((r, b));
        let cy = (r.top + r.bottom) / 2;
        let x = r.left + s(9) + (s(15) * level.min(6)).min((r.right - r.left - s(155)).max(0));
        match key {
            Folder(id) => {
                let Some(n) = self.arc.get(key) else { return };
                let icon_color = if n.color == 0 { k.dim } else { FOLDER_COLORS[(n.color - 1) as usize] };
                c.text(
                    if n.collapsed { "\u{E8B7}" } else { "\u{ED25}" },
                    &rect(x, cy - s(12), s(20), s(24)),
                    &self.fonts.icon,
                    icon_color,
                    CENTER,
                );
                #[cfg(windows)]
                let editing = self
                    .arc
                    .inline_rename
                    .is_some_and(|(editing, _)| editing == id);
                #[cfg(not(windows))]
                let editing = false;
                if !editing {
                    c.text(
                        &n.name,
                        &RECT {
                            left: x + s(29),
                            right: r.right - s(30),
                            ..r
                        },
                        &self.fonts.semi,
                        k.text,
                        LEFT,
                    );
                }
                c.text(
                    if n.collapsed { "\u{E76C}" } else { "\u{E70D}" },
                    &RECT {
                        left: r.right - s(32),
                        ..r
                    },
                    &self.fonts.tiny,
                    k.dim,
                    CENTER,
                );
            }
            Leaf(id) => {
                let Some(i) = self.index(id) else { return };
                let t = &self.tabs[i];
                let d = if grid { s(22) } else { s(17) };
                let ix = if grid { (r.left + r.right - d) / 2 } else { x };
                self.badge(c, &t.url, t.label(), ix, cy - d / 2, d, t.icon.as_ref());
                if t.sleeps() {
                    c.text(
                        "\u{E708}",
                        &rect(ix + d - s(6), cy, s(16), s(18)),
                        &self.fonts.tiny,
                        k.dim,
                        CENTER,
                    );
                }
                if !grid {
                    let fg = if active {
                        k.text
                    } else if t.sleeps() {
                        k.dim
                    } else {
                        lerp(k.dim, k.text, 0.8)
                    };
                    c.text(
                        t.label(),
                        &RECT {
                            left: x + s(28),
                            right: r.right - s(33),
                            ..r
                        },
                        &self.fonts.ui,
                        fg,
                        LEFT,
                    );
                    let sleep = t.pinned && t.page == Page::Web && !t.sleeps();
                    self.button(
                        c,
                        rect(r.right - s(32), r.top, s(32), r.bottom - r.top),
                        if sleep { "\u{E738}" } else { "\u{E711}" },
                        Hit::Arc(if sleep { Sleep(id) } else { Remove(id) }),
                        !t.creating,
                        Some(k.dim),
                    );
                }
            }
        }
    }
}

pub(super) const FOLDER_COLORS: [u32; 24] = [
    0xffef5350, 0xffe53935, 0xffc62828, 0xffff7043, 0xfff4511e, 0xfffb8c00,
    0xffffa000, 0xfffdd835, 0xffffee58, 0xffc0ca33, 0xff7cb342, 0xff43a047,
    0xff00897b, 0xff26a69a, 0xff00acc1, 0xff29b6f6, 0xff1e88e5, 0xff3949ab,
    0xff5e35b1, 0xff8e24aa, 0xffd81b60, 0xffec407a, 0xff8d6e63, 0xff78909c,
];

fn width(pref: i32, window: i32, dpi: i32) -> i32 {
    let logical = if pref == 0 { 268 } else { pref.clamp(224, 440) };
    (logical * dpi / 96)
        .min((window - 220 * dpi / 96).max(224 * dpi / 96))
        .min(window.max(0))
}
impl App {
    pub(in crate::app) fn arc_trailing(&self) -> bool {
        self.set.arc.enabled && self.set.arc.right != lang::rtl()
    }
    pub(in crate::app) fn arc_width(&self, w: i32) -> i32 {
        if self.bar_hidden() {
            return 0;
        }
        let full = width(self.set.arc.width, w, self.dpi);
        if self.set.arc.hidden {
            self.arc.preview.extent(full)
        } else {
            full
        }
    }
    pub(in crate::app) fn arc_edit_visible(&self) -> bool {
        !self.set.arc.hidden || self.arc.preview.frame == Preview::FRAMES
    }
    fn arc_x(&self, w: i32) -> i32 {
        if self.set.arc.right {
            w - self.arc_width(w)
        } else {
            0
        }
    }
    pub(super) fn arc_address(&self, w: i32) -> RECT {
        let width = width(self.set.arc.width, w, self.dpi);
        let left = if self.set.arc.right {
            w - width
        } else {
            0
        };
        rect(
            left + self.s(12),
            self.chrome_h() + self.s(52),
            (width - self.s(24)).max(0),
            self.s(42),
        )
    }
    pub(in crate::app) fn arc_toggle(&mut self) {
        self.hide_suggest();
        self.arc.preview = Preview::default();
        self.set.arc.hidden = !self.set.arc.hidden;
        self.sync();
        #[cfg(windows)]
        self.arc_overlay_update();
        self.save_settings();
    }
    fn arc_downloads_toggle(&mut self) {
        if self.set.dl_sidebar_default && self.download_panel_max(self.client_w()) >= self.s(280) {
            self.downloads_sidebar = !self.downloads_sidebar;
            if self.downloads_sidebar {
                self.downloads_tab = 2;
                self.downloads_history = false;
            }
            self.sync();
        } else {
            self.toggle_page(Page::Downloads);
        }
    }
    pub(in crate::app) fn arc_resizing(&self) -> bool {
        let h = Some(Hit::Arc(Action::Resize));
        self.pressed == h || self.hover == h
    }
    pub(in crate::app) fn arc_resize(&mut self, x: i32) -> bool {
        let w = self.client_w();
        let px = if self.set.arc.right {
            w - x
        } else {
            x
        };
        let next = (px * 96 / self.dpi.max(1)).clamp(224, 440);
        if next == self.set.arc.width {
            return false;
        }
        self.set.arc.width = next;
        self.sync();
        true
    }
    pub(in crate::app) fn arc_release(&mut self, a: Action, x: i32, y: i32) {
        if std::mem::take(&mut self.arc.dragging) {
            if let Node(key) = a {
                self.arc_drop(key, x, y);
            }
            return;
        }
        if a == Action::Resize {
            self.save_settings();
            return;
        }
        if self.find(x, y) != Some(Hit::Arc(a)) {
            return;
        }
        self.arc_action(a);
    }

    pub(super) fn paint_arc(&mut self, dc: HDC, r: RECT, top: i32) {
        let (visible, h) = (self.arc_width(r.right), r.bottom - top);
        if visible <= 0 || h <= 0 {
            return;
        }
        // Keep the full sidebar anchored at its edge; the overlay window clips its reveal.
        let w = width(self.set.arc.width, r.right, self.dpi);
        let x = if self.set.arc.right {
            self.arc_x(r.right) - if self.set.arc.hidden { w - visible } else { 0 }
        } else if self.set.arc.hidden {
            0
        } else {
            visible - w
        };
        let start = self.hits.len();
        self.hits.push((rect(0, 0, w, h), Hit::Arc(Background)));
        let buf = Surface::new(dc, w, h);
        let c = Canvas::new(&buf);
        let dpi = self.dpi;
        let s = move |n: i32| n * dpi / 96;
        let k = self.col();
        c.fill(&rect(0, 0, w, h), k.bar);
        c.round(
            &rect(s(5), s(4), w - s(10), h - s(9)),
            s(16),
            op(lerp(k.bar, k.field, 0.36)),
        );
        let t = &self.tabs[self.active];
        let (back, fwd, loading) = (
            t.page != Page::Home,
            if t.page == Page::Web {
                t.fwd
            } else {
                !t.url.is_empty()
            },
            t.loading,
        );
        let end = self.arc_trailing();
        let (logo, toggle) = if end {
            (w - s(38), s(12))
        } else {
            (s(16), w - s(46))
        };
        let menu = rect(logo - s(6), s(11), s(34), s(34));
        self.hits.push((menu, Hit::Menu));
        let glow = self.glow(Hit::Menu);
        if glow > 0.0 {
            c.round(
                &inset(
                    &menu,
                    if self.pressed == Some(Hit::Menu) {
                        s(2)
                    } else {
                        0
                    },
                ),
                s(10),
                ((glow * 255.) as u32) << 24 | k.hover,
            );
        }
        c.logo(logo, s(18), s(21));
        self.button(
            &c,
            rect(toggle, s(11), s(34), s(34)),
            "\u{E90C}",
            Hit::Arc(Action::Toggle),
            true,
            None,
        );
        for (i, (g, b, on)) in [
            ("\u{E72B}", Hit::Back, back),
            ("\u{E72A}", Hit::Forward, fwd),
            (
                if loading { "\u{E711}" } else { "\u{E72C}" },
                Hit::Reload,
                true,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            self.button(
                &c,
                rect(w / 2 - s(51) + s(34) * i as i32, s(11), s(34), s(34)),
                g,
                b,
                on,
                None,
            );
        }
        let o = rect(s(12), s(52), w - s(24), s(42));
        if unsafe { GetFocus() } == self.edit {
            c.round(&inset(&o, -s(2)), s(14), op(self.ac()));
        }
        c.round(&o, s(12), op(k.field));
        self.hits.push((o, Hit::Omni));
        self.button(
            &c,
            rect(o.left, o.top, s(34), s(42)),
            "\u{E9E9}",
            Hit::Lock,
            true,
            None,
        );
        if self.has_media() {
            self.button(
                &c,
                rect(o.right - s(70), o.top, s(34), s(42)),
                "\u{E714}",
                Hit::Media,
                true,
                Some(self.ac()),
            );
        }
        self.button(
            &c,
            rect(o.right - s(36), o.top, s(36), s(42)),
            if self.copied { "\u{E73E}" } else { "\u{E71B}" },
            Hit::Tool(LINK as u8),
            true,
            None,
        );
        self.arc_list(&buf, s(101));
        let edge = if end { 0 } else { w - s(6) };
        self.hits
            .push((rect(edge, 0, s(6), h), Hit::Arc(Action::Resize)));
        if self.arc_resizing() {
            c.fill(&rect(edge + s(2), 0, s(2), h), self.ac());
        }
        for (a, _) in &mut self.hits[start..] {
            a.left += x;
            a.right += x;
            a.top += top;
            a.bottom += top;
        }
        #[cfg(windows)]
        self.arc_inline_position();
        buf.copy_to(dc, side_x(x, w, r.right), top);
    }
}

pub(super) const PANEL: u8 = 72;
impl App {
    pub(in crate::app) fn arc_panel_point(&self, w: i32) -> POINT {
        let whole = self.client_w();
        let width = self.arc_width(whole);
        let x = side_x(self.arc_x(whole), width, whole);
        POINT {
            x: if self.arc_trailing() {
                x - w - self.s(6)
            } else {
                x + width + self.s(6)
            },
            y: self.arc_address(whole).top,
        }
    }
    #[cfg(windows)]
    fn arc_share(&mut self) {
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::ShellExecuteW;
        let url = &self.tabs[self.active].url;
        let mail = HSTRING::from(format!(
            "mailto:?body={}",
            store::encode_query(url).replace('+', "%20")
        ));
        let result = unsafe {
            ShellExecuteW(
                Some(self.hwnd),
                w!("open"),
                &mail,
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            )
        };
        if result.0 as usize <= 32 {
            self.modals
                .push(Modal::Msg("Could not open the default mail app.".into()));
        }
    }
    pub(super) fn arc_panel(&mut self, id: u64, may: &[May]) {
        let t = &self.tabs[self.active];
        if t.id != id || !self.arc_edit_visible() {
            return;
        }
        self.mem = engine::memory_report(self.env.as_ref());
        let web = t.page == Page::Web && t.view.is_some();
        let share = t.url.starts_with("https://") || t.url.starts_with("http://");
        let mut items = vec![];
        let tile = |g, name: &str, a, enabled: bool| {
            let mut item = entry(g, name, a);
            item.look = Look::ArcTile;
            if !enabled {
                item.ev = None;
            }
            item
        };
        #[cfg(windows)]
        items.push(tile("\u{E72D}", "Share by email", Email, share));
        items.push(tile(
            "\u{E71B}",
            "Copy link",
            CopyLink,
            !t.address().is_empty(),
        ));
        items.push(tile("\u{E721}", "Find on page", FindPage, web));
        let marked = !self.private && self.marks.iter().any(|m| m.url == t.url);
        let mut star = tile(
            if marked { "\u{E735}" } else { "\u{E734}" },
            if marked {
                "Remove bookmark"
            } else {
                "Bookmark"
            },
            BookmarkPage,
            t.page == Page::Web && !self.private,
        );
        star.on = marked;
        items.push(star);
        let mut translate = tile("\u{F2B7}", "Translate", TranslatePage, web);
        translate.on = t.translated || t.translating;
        items.push(translate);
        for item in &mut items {
            item.look = Look::ArcQuick;
        }
        let mut manage = entry("\u{EA86}", "Extensions", Manage);
        manage.key = "Manage".into();
        items.push(manage);
        if !self.private {
            items.push(tile("\u{E710}", "Add extension", Shop, true));
        }
        for i in 0..self.exts.len() {
            if let Some((eid, name, on, _)) = self.ext_at(i) {
                let mut ext = tile("\u{EA86}", &name, Manage, true);
                ext.on = on;
                ext.ev = Some(Ev::Ext(ExtEv::Open(eid)));
                items.push(ext);
            }
        }
        if self.ext_offer().is_some() {
            items.push(entry("\u{E896}", "Install from this page", Install));
        }
        let mut control = |glyph, text: &str, status: &str, on: bool, ev| {
            items.push(Item {
                look: Look::ArcControl,
                glyph,
                text: text.into(),
                key: status.into(),
                on,
                ev,
            });
        };
        let state = |v| if v { "On" } else { "Off" };
        control(
            "\u{EA18}",
            "Block Ads & Trackers",
            state(self.set.adblock),
            self.set.adblock,
            Some(Ev::Arc(Ads)),
        );
        let night = self.set.web_dark && self.dark;
        control(
            "\u{E708}",
            "Adaptive Dark Mode",
            if self.set.web_dark && !self.dark {
                "Auto · Light"
            } else {
                state(night)
            },
            night,
            Some(Ev::Arc(Night)),
        );
        let permission = |index: usize| may.get(index).copied();
        let status = |value: Option<May>| match value {
            Some(May::Yes) => "Allowed · Reset",
            Some(May::Live) => "In use · Reset",
            Some(May::No) => "Denied · Reset",
            Some(May::Ask) => "Ask",
            None => "Unavailable",
        };
        for (index, glyph, name) in [
            (0, "\u{E722}", "Camera"),
            (1, "\u{E720}", "Microphone"),
            (2, "\u{E707}", "Location"),
        ] {
            let value = permission(index);
            items.push(Item {
                look: Look::ArcPermission,
                glyph,
                text: name.into(),
                key: status(value).into(),
                on: matches!(value, Some(May::Yes | May::Live)),
                ev: value.filter(|v| *v != May::Ask).map(|_| Ev::Revoke(id, index)),
            });
        }
        let origin = crate::note::origin(&t.url).map(String::from);
        let notifications = origin.as_ref().map(|origin| {
            if self.set.notes.contains(origin) { May::Yes } else { May::Ask }
        });
        items.push(Item {
            look: Look::ArcPermission,
            glyph: "\u{EA8F}",
            text: "Notifications".into(),
            key: status(notifications).into(),
            on: notifications == Some(May::Yes),
            ev: origin.filter(|origin| self.set.notes.contains(origin)).map(Ev::NoteForget),
        });
        let mut memory = entry("\u{ECAD}", &self.memory_label(), Manage);
        memory.ev = Some(Ev::Cmd(Cmd::Memory));
        memory.look = Look::ArcMetric;
        items.push(memory);
        let mut footprint = entry(look::LEAF, &self.carbon_label(), Footprint);
        footprint.look = Look::ArcMetric;
        items.push(footprint);
        self.open_menu(items, 342, PANEL, Some(Hit::Lock));
    }
    pub(super) fn arc_paint_item(&self, c: &Canvas, it: &Item, r: RECT, hot: bool) {
        let s = |v| self.s(v);
        let k = self.col();
        let fg = if hot {
            self.ac()
        } else if it.ev.is_none() {
            k.dim
        } else {
            k.text
        };
        if it.look == Look::ArcMetric {
            c.round(&r, s(9), op(if hot { k.hover } else { k.field }));
            let carbon = matches!(&it.ev, Some(Ev::Arc(Footprint)));
            let icon_col = if carbon {
                if self.dark { 0x3cc98a } else { lerp(0x3cc98a, 0, 0.45) }
            } else {
                self.comet()
            };
            c.text(it.glyph, &rect(r.left + s(7), r.top + s(5), s(24), s(30)), &self.fonts.icon, icon_col, CENTER);
            c.text(&it.text, &rect(r.left + s(34), r.top, r.right - r.left - s(38), r.bottom - r.top), &self.fonts.small, fg, LEFT);
        } else if matches!(it.look, Look::ArcQuick | Look::ArcTile) {
            c.round(
                &r,
                s(9),
                op(if hot {
                    k.hover
                } else {
                    lerp(k.field, k.hover, 0.5)
                }),
            );
            let icon = if let Some(Ev::Ext(ExtEv::Open(id))) = &it.ev {
                self.ext_image(id)
            } else {
                None
            };
            let cx = (r.left + r.right) / 2;
            let cy = (r.top + r.bottom) / 2;
            if let Some(img) = icon {
                c.image_round(img, &rect(cx - s(10), cy - s(10), s(20), s(20)), s(4));
            } else {
                c.text(
                    it.glyph,
                    &r,
                    &self.fonts.icon,
                    if it.on && it.look == Look::ArcQuick {
                        self.ac()
                    } else {
                        fg
                    },
                    CENTER,
                );
            }
            if hot && it.look == Look::ArcTile {
                c.round(&r, s(9), op(k.hover));
                c.text(&it.text, &inset(&r, s(3)), &self.fonts.small, fg, CENTER);
            }
        } else {
            if hot {
                c.round(&r, s(if it.look == Look::ArcPermission { 8 } else { 10 }), op(k.hover));
            }
            let compact = it.look == Look::ArcPermission;
            let icon = rect(r.left + s(4), r.top + s(if compact { 2 } else { 5 }), s(30), s(if compact { 28 } else { 30 }));
            if it.on {
                c.round(&icon, s(15), op(self.ac()));
            }
            c.text(
                it.glyph,
                &icon,
                &self.fonts.icon,
                if it.on { self.on_grad() } else { fg },
                CENTER,
            );
            let kw = c.text_width(&it.key, &self.fonts.small) + s(16);
            c.text(
                &it.text,
                &RECT {
                left: r.left + s(if compact { 42 } else { 44 }),
                    right: r.right - kw,
                    ..r
                },
                &self.fonts.ui,
                fg,
                LEFT,
            );
            c.text(
                &it.key,
                &RECT {
                    right: r.right - s(8),
                    ..r
                },
                &self.fonts.small,
                k.dim,
                RIGHT,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arc_preferences_preserve_legacy_layouts() {
        let fresh: ProfileSettings = serde_json::from_str("{}").unwrap();
        assert!(fresh.0.arc.enabled);
        for b in [true, false] {
            let ProfileSettings(old) =
                serde_json::from_str(&format!(r#"{{"side_tabs":{b}}}"#)).unwrap();
            assert_eq!(old.side_tabs, b);
            assert!(!old.arc.enabled);
        }
        let mut s = Settings::default();
        s.arc = ArcPreferences {
            enabled: true,
            right: true,
            width: 315,
            hidden: true,
        };
        let read: Settings = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
        assert!(read.arc.enabled && read.arc.right && read.arc.hidden);
        assert_eq!(read.arc.width, 315);
    }
    #[test]
    fn arc_tree_cycles_order_collapse_and_delete() {
        let mut state = State::default();
        state.place(Folder(1), ROOT, None);
        state.place(Folder(2), 1, None);
        state.place(Leaf(3), 2, None);
        state.place(Leaf(4), 2, Some((Leaf(3), false)));
        state.place(Folder(1), 2, None);
        state.place(Folder(2), GRID, None);
        assert_eq!(
            state.rows(),
            [(Folder(1), 0), (Folder(2), 1), (Leaf(4), 2), (Leaf(3), 2)]
        );
        state.nodes[0].collapsed = true;
        assert_eq!(state.rows(), [(Folder(1), 0)]);
        state.delete_folder(1);
        assert_eq!(state.rows(), [(Folder(2), 0), (Leaf(4), 1), (Leaf(3), 1)]);
        state.place(Leaf(4), GRID, None);
        state.place(Leaf(3), GRID, Some((Leaf(4), false)));
        assert_eq!(state.rows(), [(Folder(2), 0)]);
        assert_eq!(state.nodes[1].key, Leaf(3));
    }
    #[test]
    fn collapsed_folder_surfaces_only_the_awake_active_tab() {
        let mut state = State::default();
        state.place(Folder(1), ROOT, None);
        state.place(Leaf(10), 1, None);
        state.place(Leaf(11), 1, Some((Leaf(10), false)));
        state.nodes.iter_mut().find(|node| node.key == Folder(1)).unwrap().collapsed = true;
        assert_eq!(state.rows(), [(Folder(1), 0)]);
        assert_eq!(state.rows_with_active(Some(10)), [(Folder(1), 0), (Leaf(10), 1)]);
        assert_eq!(state.rows_with_active(None), [(Folder(1), 0)]);
    }
    #[test]
    fn arc_session_remaps_slots_without_url_matching() {
        let mut state = State::default();
        state.place(Folder(9), ROOT, None);
        state.place(Leaf(46), 9, None);
        state.place(Leaf(21), GRID, None);
        state.place(Leaf(11), GRID, None);
        let mut session:Session=serde_json::from_str(r#"{"tabs":[{"url":"https://example.com","title":"a","pinned":true},{"url":"https://example.com","title":"b","pinned":true}],"active":0}"#).unwrap();
        assert!(session.arc_nodes.is_empty());
        session.arc_nodes = remap(&state.nodes, &HashMap::from([(46, 1), (21, 0)]));
        let restored: Session =
            serde_json::from_slice(&serde_json::to_vec(&session).unwrap()).unwrap();
        state.restore(restored.arc_nodes, &HashMap::from([(0, 70), (1, 71)]));
        assert_eq!(state.rows(), [(Folder(9), 0), (Leaf(71), 1)]);
        assert_eq!(state.get(Leaf(70)).unwrap().parent, GRID);
        assert_eq!(state.nodes.len(), 3);
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "Requires the WebView2 runtime and a Windows message loop"]
    fn arc_native_webview() {
        fn pump(ms: u64) {
            let end = Instant::now() + Duration::from_millis(ms);
            while Instant::now() < end {
                let mut msg = MSG::default();
                unsafe {
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&msg);
                    }
                }
                drain();
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        let dir = std::env::temp_dir().join(format!("gennium-arc-web-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("pengaturan.json"),
            r#"{"welcomed":true,"updates":false,"restore":false,"arc":{"enabled":true}}"#,
        )
        .unwrap();
        let file = dir.join("arc-test.html");
        std::fs::write(
            &file,
            "<title>Arc test</title><p>Offline lifecycle test</p>",
        )
        .unwrap();
        let url = format!("file:///{}", file.display().to_string().replace('\\', "/"));
        let (hwnd, ..) =
            unsafe { crate::open(dir, false, None, &HSTRING::from("gennium-arc-web")).unwrap() };
        APP.with_borrow_mut(|a| a.as_mut().unwrap().open_new(&url));
        for _ in 0..100 {
            pump(120);
            if APP.with_borrow(|a| {
                a.as_ref()
                    .is_some_and(|a| a.tabs[a.active].title == "Arc test")
            }) {
                break;
            }
        }
        let id = APP.with_borrow(|a| {
            let a = a.as_ref().unwrap();
            let t = &a.tabs[a.active];
            assert_eq!(t.title, "Arc test");
            assert!(t.shown);
            t.id
        });
        APP.with_borrow_mut(|a| {
            let a = a.as_mut().unwrap();
            let baseline = a.marks.len();
            a.arc_action(BookmarkPage);
            assert_eq!(a.marks.len(), baseline + 1);
            a.arc_action(BookmarkPage);
            assert_eq!(a.marks.len(), baseline);
            a.arc_action(TranslatePage);
            assert!(matches!(a.modals.pop(), Some(Modal::TranslateMenu)));
            a.set.bookmark_bar = false;
            a.sync();
        });
        dispatch(Ev::Pin(id));
        APP.with_borrow_mut(|slot| {
            let a = slot.as_mut().unwrap();
            let dc = unsafe { GetDC(None) };
            let surface = Surface::new(dc, a.client_w(), a.content.bottom);
            a.paint(surface.dc);
            assert!(a.hits.iter().any(|(_, h)| *h == Hit::Arc(Sleep(id))));
            unsafe {
                ReleaseDC(None, dc);
            }
        });
        dispatch(Ev::Arc(Sleep(id)));
        pump(500);
        APP.with_borrow(|a| {
            let a = a.as_ref().unwrap();
            let t = &a.tabs[a.index(id).unwrap()];
            assert!(t.sleeps() && t.pinned && !t.shown);
            assert!(t.view.as_ref().is_some_and(|v| v.suspended));
        });
        APP.with_borrow_mut(|slot| {
            let a = slot.as_mut().unwrap();
            let dc = unsafe { GetDC(None) };
            let surface = Surface::new(dc, a.client_w(), a.content.bottom);
            a.paint(surface.dc);
            assert!(a.hits.iter().any(|(_, h)| *h == Hit::Arc(Remove(id))));
            unsafe {
                ReleaseDC(None, dc);
            }
        });
        dispatch(Ev::Arc(Node(Leaf(id))));
        pump(500);
        APP.with_borrow(|a| {
            let a = a.as_ref().unwrap();
            let t = &a.tabs[a.active];
            assert_eq!(t.id, id);
            assert!(t.shown && !t.sleeps() && t.pinned);
            t.view
                .as_ref()
                .unwrap()
                .show_find(a.env.as_ref().unwrap())
                .unwrap();
        });
        pump(200);
        dispatch(Ev::Arc(Sleep(id)));
        pump(250);
        dispatch(Ev::Arc(Remove(id)));
        assert!(APP.with_borrow(|a| a.as_ref().unwrap().index(id).is_none()));
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn arc_scaled_bounds() {
        for dpi in [96, 120, 144, 192, 240] {
            for pref in [-1, 0, 224, 300, 440, i32::MAX] {
                let actual = width(pref, 480 * dpi / 96, dpi);
                assert!((224 * dpi / 96..=260 * dpi / 96).contains(&actual));
                assert!(width(pref, 1200 * dpi / 96, dpi) <= 440 * dpi / 96);
            }
        }
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "Win32 rendering with an isolated profile"]
    fn arc_native_layout() {
        let dir = std::env::temp_dir().join(format!("gennium-arc-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("pengaturan.json"),
            r#"{"welcomed":true,"updates":false,"mode":1,"arc":{"enabled":true}}"#,
        )
        .unwrap();
        unsafe {
            let (hwnd, ..) =
                crate::open(dir, false, None, &HSTRING::from("gennium-arc-test")).unwrap();
            let dc = GetDC(None);
            let mut r = RECT::default();
            GetClientRect(hwnd, &mut r).unwrap();
            let buf = Surface::new(dc, r.right, r.bottom);
            APP.with_borrow_mut(|slot| {
                let a = slot.as_mut().unwrap();
                a.arc.place(Folder(1), ROOT, None);
                a.arc.nodes[0].name = "Work".into();
                a.arc.place(Folder(2), 1, None);
                a.arc.nodes[1].name = "Projects".into();
                for i in 0..8 {
                    let idx = a.add_tab("https://example.test/", "Sleeping tab");
                    a.tabs[idx].pinned = true;
                    a.arc
                        .place(Leaf(a.tabs[idx].id), if i < 6 { GRID } else { 2 }, None);
                }
                a.open_new(own!("settings"));
                a.section = TABS;
                let ids: Vec<_> = a.tabs.iter().map(|t| t.id).collect();
                let active = a.tabs[a.active].id;
                for mode in [0, 1, 2] {
                    a.set_option(LAYOUT, mode);
                    a.sync();
                    a.paint(buf.dc);
                    assert_eq!(a.tabs[a.active].id, active);
                    assert_eq!(a.tabs.iter().map(|t| t.id).collect::<Vec<_>>(), ids);
                    assert_eq!(
                        a.hits.iter().any(|(_, b)| matches!(b, Hit::Arc(_))),
                        mode == 2
                    );
                }
                a.set.bookmark_bar = false;
                for right in [false, true] {
                    a.set.arc.right = right;
                    for pref in [224, 268, 440] {
                        a.set.arc.width = pref;
                        a.sync();
                        a.paint(buf.dc);
                        assert_eq!(a.content.top, 0);
                        assert!(!a.hits.iter().any(|(_, b)| matches!(
                            b,
                            Hit::Star
                                | Hit::Translate
                                | Hit::Meter
                                | Hit::Ext(..)
                                | Hit::Max
                                | Hit::Min
                                | Hit::Close
                                | Hit::Arc(Create(_))
                        )));
                        assert_eq!(a.hits.iter().filter(|(_, b)| *b == Hit::Menu).count(), 1);
                        let o = a.omni_rect(r.right);
                        assert!(if right {
                            o.left > a.content.right
                        } else {
                            o.right < a.content.left
                        });
                        assert!(a.hits.iter().any(|(_, b)| *b == Hit::Arc(Clear)));
                        assert!(a.hits.iter().any(|(_, b)| *b == Hit::NewTab));
                        assert!(a.hits.iter().any(|(_, b)| *b == Hit::Lock));
                    }
                }
                a.set.arc.width = 268;
                a.sync();
                a.paint(buf.dc);
                if let Some(to) = std::env::var_os("ARC_PREVIEW") {
                    let px: Vec<u32> = (0..buf.w * buf.h)
                        .map(|i| GetPixel(buf.dc, i % buf.w, i / buf.w).0.swap_bytes() >> 8)
                        .collect();
                    std::fs::write(to, crate::scene::bmp(&px, buf.w as usize, buf.h as usize))
                        .unwrap();
                }
                a.arc_panel(active, &[]);
                let Some(Pop {
                    kind: Kind::Menu(v),
                    w,
                    ..
                }) = &a.pop
                else {
                    panic!("Missing site controls")
                };
                assert_eq!(v.iter().filter(|it| it.look == Look::ArcQuick).count(), 5);
                let positions = a.menu_rects(v, *w);
                assert!(positions[..5]
                    .windows(2)
                    .all(|pair| pair[0].right < pair[1].left && pair[0].top == pair[1].top));
                let panel = a.menu_picture().unwrap();
                assert!(panel.w > 0 && panel.h > 0);
                let point = a.arc_panel_point(panel.w);
                assert!(point.x + panel.w < a.content.right);
                if let Some(to) = std::env::var_os("ARC_PREVIEW") {
                    let px: Vec<_> = (0..panel.w * panel.h)
                        .map(|i| GetPixel(panel.dc, i % panel.w, i / panel.w).0.swap_bytes() >> 8)
                        .collect();
                    std::fs::write(
                        PathBuf::from(to).with_file_name("arc-panel.bmp"),
                        crate::scene::bmp(&px, panel.w as usize, panel.h as usize),
                    )
                    .unwrap();
                }
                a.close_pop();
                a.arc_action(Rename(2));
                assert_eq!(a.arc.inline_rename, Some((2, false)));
                assert_eq!(GetParent(a.arc_name_edit).unwrap(), a.hwnd);
                assert_ne!(
                    GetWindowLongPtrW(a.arc_name_edit, GWL_STYLE) as u32 & WS_VISIBLE.0,
                    0
                );
                assert_eq!(crate::app::win_text(a.arc_name_edit), "Projects");
                SetWindowTextW(a.arc_name_edit, &HSTRING::from("Docked rename")).unwrap();
                a.arc_inline_finish(true);
                assert_eq!(a.arc.get(Folder(2)).unwrap().name, "Docked rename");
                let center = |a: &App, b| {
                    let r = a.hits.iter().find(|(_, h)| *h == Hit::Arc(b)).unwrap().0;
                    ((r.left + r.right) / 2, (r.top + r.bottom) / 2)
                };
                let logo = a.hits.iter().find(|(_, h)| *h == Hit::Menu).unwrap().0;
                for button in [0, 2] {
                    let (x, y) = ((logo.left + logo.right) / 2, (logo.top + logo.bottom) / 2);
                    a.mouse_down(x, y, button);
                    if button == 0 {
                        a.mouse_up(x, y);
                    }
                    assert!(matches!(a.modals.pop(), Some(Modal::MainMenu)));
                }
                let first = a
                    .tabs
                    .iter()
                    .find(|t| a.arc.get(Leaf(t.id)).is_some_and(|n| n.parent == GRID))
                    .unwrap()
                    .id;
                let (x, y) = center(a, Node(Leaf(first)));
                let (tx, ty) = center(a, Node(Folder(2)));
                a.mouse_down(x, y, 0);
                a.mouse_move(tx, ty, true);
                a.mouse_up(tx, ty);
                assert_eq!(a.arc.get(Leaf(first)).unwrap().parent, 2);
                assert!(!a.arc_can_move(Leaf(first), GRID));
                let new = a.add_tab("https://other.test/", "New site");
                let new_id = a.tabs[new].id;
                a.paint(buf.dc);
                let (x, y) = center(a, Node(Leaf(new_id)));
                let (tx, ty) = center(a, Header(GRID));
                a.mouse_down(x, y, 0);
                a.mouse_move(tx, ty, true);
                a.paint(buf.dc);
                a.mouse_up(tx, ty);
                assert_eq!(a.arc.get(Leaf(new_id)).unwrap().parent, GRID);
                a.paint(buf.dc);
                let (sx, sy) = center(a, Node(Leaf(new_id)));
                let grid_first = a.arc.nodes.iter().find(|n| n.parent == GRID).unwrap().key;
                let (dx, dy) = center(a, Node(grid_first));
                a.mouse_down(sx, sy, 0);
                a.mouse_move(dx - a.s(4), dy, true);
                a.paint(buf.dc);
                a.mouse_up(dx - a.s(4), dy);
                assert_eq!(
                    a.arc.nodes.iter().find(|n| n.parent == GRID).unwrap().key,
                    Leaf(new_id)
                );
                a.arc_action(Move(new_id, ROOT));
                a.handle(Ev::Pin(new_id));
                a.arc_reconcile();
                a.arc.naming = Some((2, true));
                a.arc_name("Nested");
                a.arc.naming = Some((3, false));
                a.arc_name("Renamed");
                a.arc_action(Move(first, 3));
                a.arc_action(Node(Folder(3)));
                let saved: Session = load(&a.dir, "sesi.json").unwrap();
                let mut restored = State::default();
                restored.restore(
                    saved.arc_nodes,
                    &saved
                        .tabs
                        .iter()
                        .enumerate()
                        .map(|(i, _)| (i as u64, a.tabs[i].id))
                        .collect(),
                );
                let child = restored.get(Folder(3)).unwrap();
                assert!(child.collapsed && child.name == "Renamed" && child.parent == 2);
                assert_eq!(restored.get(Leaf(first)).unwrap().parent, 3);
                a.arc_action(Delete(3));
                assert_eq!(a.arc.get(Leaf(first)).unwrap().parent, 2);
                a.paint(buf.dc);
                let (x, y) = center(a, Resize);
                a.mouse_down(x, y, 0);
                a.mouse_move(x - a.s(40), y, true);
                a.mouse_up(x - a.s(40), y);
                assert!(a.set.arc.width > 268);
                let saved = load::<Settings>(&a.dir, "pengaturan.json").unwrap();
                assert!(saved.arc.right && saved.arc.width == a.set.arc.width);
                a.arc_toggle();
                a.sync();
                a.paint(buf.dc);
                assert_eq!(a.content.left, 0);
                assert_eq!(a.content.right, r.right);
                assert!(a.corner_buttons().any(|(_, id)| id == 3));
                let mut hidden_edit = RECT::default();
                GetWindowRect(a.edit, &mut hidden_edit).unwrap();
                let hidden_edit_width = hidden_edit.right - hidden_edit.left;
                assert!(hidden_edit_width > 0);
                let full_content = a.content;
                let overlay_y = a.chrome_h() + a.s(90);
                let edge = if a.arc_trailing() { r.right - 1 } else { 0 };
                for _ in 0..Preview::FRAMES {
                    a.arc_preview_pointer(edge, overlay_y, true, false, Instant::now());
                    assert_eq!(IsWindowVisible(a.edit).as_bool(), a.arc.preview.frame > 0);
                    assert_eq!(
                        a.arc_width(r.right),
                        if a.arc.preview.frame > 0 {
                            width(a.set.arc.width, r.right, a.dpi)
                        } else {
                            0
                        }
                    );
                }
                assert!(a.arc.preview.frame > 0 && a.set.arc.hidden);
                assert_eq!(a.content, full_content);
                assert_eq!(a.side_w(r.right), 0);
                assert!(a
                    .arc
                    .overlay
                    .is_some_and(|win| IsWindowVisible(win).as_bool()));
                a.paint(buf.dc);
                a.arc_action(Rename(2));
                assert_eq!(GetParent(a.arc_name_edit).unwrap(), a.arc.overlay.unwrap());
                assert_eq!(crate::app::win_text(a.arc_name_edit), "Docked rename");
                SetWindowTextW(a.arc_name_edit, &HSTRING::from("Overlay rename")).unwrap();
                a.arc_inline_finish(true);
                assert_eq!(a.arc.get(Folder(2)).unwrap().name, "Overlay rename");
                let away = if a.arc_trailing() { 0 } else { r.right - 1 };
                let leave = Instant::now();
                a.arc_preview_pointer(away, overlay_y, true, false, leave);
                for step in 0..Preview::FRAMES {
                    a.arc_preview_pointer(
                        away,
                        overlay_y,
                        true,
                        false,
                        leave + Duration::from_millis(100 + u64::from(step) * 16),
                    );
                    assert_eq!(IsWindowVisible(a.edit).as_bool(), a.arc.preview.frame > 0);
                }
                assert_eq!(a.arc.preview.frame, 0);
                let reopen = leave + Duration::from_secs(2);
                for step in 0..Preview::FRAMES {
                    a.arc_preview_pointer(
                        edge,
                        overlay_y,
                        true,
                        false,
                        reopen + Duration::from_millis(u64::from(step) * 16),
                    );
                    assert_eq!(IsWindowVisible(a.edit).as_bool(), a.arc.preview.frame > 0);
                }
                let overlay = a.arc.overlay.unwrap();
                assert_eq!(GetParent(a.edit).unwrap(), overlay);
                let mut overlay_edit = RECT::default();
                GetWindowRect(a.edit, &mut overlay_edit).unwrap();
                assert_eq!(overlay_edit.right - overlay_edit.left, hidden_edit_width);
                assert!(GetWindowTextLengthW(a.edit) > 0);
                let edit_dc = GetDC(Some(a.hwnd));
                let edit_brush = EDIT_COLORS.get().2;
                let control_color = SendMessageW(
                    overlay,
                    0x0133,
                    Some(WPARAM(edit_dc.0 as usize)),
                    Some(LPARAM(a.edit.0 as isize)),
                );
                assert_eq!(control_color.0, edit_brush.0 as isize);
                let _ = ReleaseDC(Some(a.hwnd), edit_dc);
                let _ = SetFocus(Some(a.edit));
                let _ = SendMessageW(a.edit, 0x00B1, Some(WPARAM(1)), Some(LPARAM(4)));
                a.arc_toggle();
                assert!(!a.set.arc.hidden && a.side_w(r.right) > 0);
                assert_eq!(GetParent(a.edit).unwrap(), a.hwnd);
                assert_eq!(GetFocus(), a.edit);
                let mut selection = [0u32; 2];
                let _ = SendMessageW(
                    a.edit,
                    0x00B0,
                    Some(WPARAM((&mut selection[0] as *mut u32) as usize)),
                    Some(LPARAM((&mut selection[1] as *mut u32) as isize)),
                );
                assert_eq!(selection, [1, 4]);
                if a.arc_trailing() {
                    assert_eq!(a.content.right, r.right - a.side_w(r.right));
                } else {
                    assert_eq!(a.content.left, a.side_w(r.right));
                }
                a.arc_toggle();
                a.arc_toggle();
                a.arc_clear();
                assert_eq!(a.tabs.iter().filter(|t| t.pinned).count(), 8);
                assert_eq!(a.tabs.iter().filter(|t| !t.pinned).count(), 1);
                assert_eq!(a.arc.snapshot(&a.tabs).len(), 10);
                // Only the temporary viewport responds to both high-resolution and normal wheel input.
                for _ in 0..36 {
                    a.add_tab(own!("home"), "");
                }
                a.sync();
                a.paint(buf.dc);
                let area = |a: &App, target| a.hits.iter().find(|(_, b)| *b == target).unwrap().0;
                let fixed = [
                    Hit::Arc(Header(GRID)),
                    Hit::Arc(Header(ROOT)),
                    Hit::Arc(Node(Folder(1))),
                    Hit::Arc(Clear),
                    Hit::NewTab,
                    Hit::Arc(Spaces),
                    Hit::Arc(ShowDownloads),
                ];
                let before = fixed.map(|b| area(a, b));
                assert_eq!(before[3].bottom, before[4].top);
                let (x, y) = center(a, Header(ROOT));
                for _ in 0..12 {
                    a.handle(Ev::WheelAt(-10, x, y));
                }
                a.paint(buf.dc);
                assert_eq!(a.arc.scroll, a.s(74));
                a.handle(Ev::WheelAt(-120, x, y));
                a.paint(buf.dc);
                assert_eq!(before, fixed.map(|b| area(a, b)));
                for (r, b) in &a.hits {
                    if let Hit::Arc(Node(Leaf(id))) = b {
                        if !a.tabs[a.index(*id).unwrap()].pinned {
                            assert!(r.top >= before[4].bottom && r.bottom <= before[5].top);
                        }
                    }
                }
                a.activate(a.tabs.len() - 1);
                a.paint(buf.dc);
                let last = area(a, Hit::Arc(Node(Leaf(a.tabs[a.active].id))));
                assert!(last.top >= before[4].bottom && last.bottom <= before[5].top);
                assert_eq!(before, fixed.map(|b| area(a, b)));
                a.arc_action(Node(Folder(2)));
                assert!(a.arc.get(Folder(2)).unwrap().collapsed);
                a.arc_action(Node(Folder(2)));
                assert!(!a.arc.get(Folder(2)).unwrap().collapsed);
                a.hits.clear();
                a.paint_arc(
                    buf.dc,
                    RECT {
                        bottom: a.s(340),
                        ..r
                    },
                    0,
                );
                assert!(a
                    .hits
                    .iter()
                    .any(|(_, h)| matches!(h, Hit::Arc(PinsPage(..)))));
                assert!(area(a, Hit::NewTab).bottom < area(a, Hit::Arc(Spaces)).top);
                let old_dpi = a.screen_dpi;
                for dpi in [96, 120, 144, 192] {
                    a.screen_dpi = dpi;
                    a.rescale();
                    for mode in [1, 2] {
                        a.set.mode = mode;
                        a.apply_mode();
                        a.hits.clear();
                        a.paint_arc(
                            buf.dc,
                            RECT {
                                bottom: a.s(328),
                                ..r
                            },
                            0,
                        );
                        let new_tab = area(a, Hit::NewTab);
                        let spaces = area(a, Hit::Arc(Spaces));
                        assert_eq!(area(a, Hit::Arc(Clear)).bottom, new_tab.top);
                        assert!(spaces.top - new_tab.bottom >= a.s(30));
                        assert!(spaces.bottom <= a.s(328));
                        assert_eq!(spaces.top, area(a, Hit::Arc(ShowDownloads)).top);
                        assert!(a
                            .hits
                            .iter()
                            .any(|(_, b)| matches!(b, Hit::Arc(GridPage(_)))));
                        let current_page = a.arc.grid_page;
                        let next = a
                            .hits
                            .iter()
                            .find_map(|(_, b)| match b {
                                Hit::Arc(action @ GridPage(_)) => Some(*action),
                                _ => None,
                            })
                            .unwrap();
                        a.arc_action(next);
                        assert_ne!(current_page, a.arc.grid_page);
                    }
                }
                a.screen_dpi = old_dpi;
                a.rescale();
                a.sync();
                a.paint(buf.dc);
                a.arc_action(Spaces);
                a.flush_modals();
                let Some(Pop {
                    kind: Kind::Menu(v),
                    ..
                }) = &a.pop
                else {
                    panic!("Missing profiles")
                };
                assert!(v
                    .iter()
                    .any(|it| matches!(it.ev, Some(Ev::SwitchProfile(_))) && it.on));
                assert!(v.iter().any(|it| matches!(it.ev, Some(Ev::NewProfile))));
                a.close_pop();
                a.set.dl_sidebar_default = true;
                a.arc_action(ShowDownloads);
                assert!(a.downloads_sidebar && a.downloads_tab == 2);
                a.arc_action(ShowDownloads);
                assert!(!a.downloads_sidebar);
                a.arc_action(ShowDownloads);
                assert!(a.downloads_sidebar && a.downloads_tab == 2);
                a.downloads_sidebar = false;
                a.set.dl_sidebar_default = false;
                a.arc_action(ShowDownloads);
                assert!(a.tabs[a.active].page == Page::Downloads);
                a.arc_action(ShowDownloads);
                assert!(a.tabs[a.active].page != Page::Downloads);
            });
            ReleaseDC(None, dc);
            let _ = DestroyWindow(hwnd);
        }
    }
}

pub(super) const LAYOUT: u8 = 19;
pub(super) const POSITION: u8 = 20;
pub(super) const VISIBLE: u8 = 21;
impl App {
    pub(super) fn arc_settings(&mut self, c: &Canvas, f: &mut Flow) {
        let selected = if self.set.arc.enabled {
            2
        } else {
            self.set.side_tabs as usize
        };
        self.set_pick(
            c,
            f,
            "Tab layout",
            &keys::text(Cmd::SideTabs),
            &["Horizontal Tabs", "Vertical Tabs", "Arc Style"],
            selected,
            LAYOUT,
        );
        if self.set.arc.enabled {
            self.set_pick(
                c,
                f,
                "Sidebar position",
                "Drag the inside edge to resize",
                &["Left", "Right"],
                self.set.arc.right as usize,
                POSITION,
            );
            self.set_pick(
                c,
                f,
                "Sidebar visibility",
                "Use the sidebar button to reopen",
                &["Visible", "Hidden"],
                self.set.arc.hidden as usize,
                VISIBLE,
            );
        }
    }
    pub(super) fn arc_preference(&mut self, key: u8, i: usize) {
        self.arc.preview = Preview::default();
        match key {
            LAYOUT => {
                self.set.arc.enabled = i == 2;
                self.set.side_tabs = i == 1;
                self.side_show(false);
            }
            POSITION => self.set.arc.right = i == 1,
            VISIBLE => self.set.arc.hidden = i == 1,
            _ => {}
        }
    }

    pub(in crate::app) fn enable_arc_style(&mut self) {
        self.arc_preference(LAYOUT, 2);
    }
}
