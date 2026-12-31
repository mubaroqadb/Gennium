//! Drawing with Cairo and Pango. The same functions as `src/gfx.rs`, which does this with GDI+ on Windows: everything
//! counts in pixels from the top left, and the layout is mirrored for right-to-left languages.
use crate::lang::rtl;
use crate::logo::Small;
use gtk4::cairo::{self, Context, FillRule, Filter, Format, ImageSurface, LineCap, LineJoin, LinearGradient, Operator};
use gtk4::pango;
use gtk4::prelude::*;
use pangocairo::functions as text;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::OnceLock;
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{HDC, HFONT};

pub fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT { left: x, top: y, right: x + w, bottom: y + h }
}

pub fn hit(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

/// 0xRRGGBB to COLORREF (0xBBGGRR).
pub fn cr(rgb: u32) -> COLORREF {
    COLORREF((rgb & 0xff) << 16 | rgb & 0xff00 | rgb >> 16 & 0xff)
}

fn parts(argb: u32) -> [f64; 4] {
    [16, 8, 0, 24].map(|s| (argb >> s & 255) as f64 / 255.0)
}

/// The context behind a handle. None while only measuring.
fn context(dc: HDC) -> Option<Context> {
    // SAFETY: a handle is always the context of a live `Surface`, or of the widget being drawn right now.
    (!dc.0.is_null()).then(|| unsafe { cairo::glib::translate::from_glib_none(dc.0 as *mut cairo::ffi::cairo_t) })
}

fn canvas(w: i32, h: i32, kind: Format) -> ImageSurface {
    ImageSurface::create(kind, w.max(1), h.max(1)).expect("bitmap")
}

/// The pixels of a surface, for as long as `f` runs. Rows of four bytes per pixel have no padding.
fn pixels<T>(s: &ImageSurface, f: impl FnOnce(&mut [u32]) -> T) -> Option<T> {
    s.flush();
    let n = (s.width() * s.height()) as usize;
    // SAFETY: the memory belongs to the surface, which outlives this call, and nothing else draws on it meanwhile.
    let p = unsafe { cairo::ffi::cairo_image_surface_get_data(s.to_raw_none()) } as *mut u32;
    if p.is_null() || s.stride() != s.width() * 4 {
        return None;
    }
    let r = f(unsafe { std::slice::from_raw_parts_mut(p, n) });
    s.mark_dirty();
    Some(r)
}

/// Draw a picture into `r`.
fn put(c: &Context, img: &ImageSurface, r: &RECT, how: Filter) {
    let (w, h) = ((r.right - r.left) as f64, (r.bottom - r.top) as f64);
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let _ = c.save();
    c.translate(r.left as f64, r.top as f64);
    c.rectangle(0.0, 0.0, w, h);
    c.clip();
    c.scale(w / img.width() as f64, h / img.height() as f64);
    let _ = c.set_source_surface(img, 0.0, 0.0);
    c.source().set_filter(how);
    c.source().set_extend(cairo::Extend::Pad);
    let _ = c.paint();
    let _ = c.restore();
}

/// `1`: the image is nearly black, so it disappears on a dark background.
pub struct Image(ImageSurface, bool);

/// A picture as rows of red, green, blue, and opacity. Written in Rust like the rest, so a damaged file is just no picture.
fn decode(raw: &[u8]) -> Option<image::RgbaImage> {
    let mut r = image::ImageReader::new(std::io::Cursor::new(raw)).with_guessed_format().ok()?;
    let mut most = image::Limits::default();
    (most.max_image_width, most.max_image_height, most.max_alloc) = (Some(16_384), Some(16_384), Some(512 << 20));
    r.limits(most);
    Some(r.decode().ok()?.into_rgba8())
}

/// Blue, green, red, and opacity, with the colors already weakened by it, as Cairo wants them.
fn weaken(p: &[u8]) -> u32 {
    let a = p[3] as u32;
    let f = |v: u8| (v as u32 * a + 127) / 255;
    a << 24 | f(p[0]) << 16 | f(p[1]) << 8 | f(p[2])
}

fn picture(i: &image::RgbaImage) -> Option<ImageSurface> {
    let s = canvas(i.width() as i32, i.height() as i32, Format::ARgb32);
    pixels(&s, |to| to.iter_mut().zip(i.as_raw().chunks_exact(4)).for_each(|(t, p)| *t = weaken(p)))?;
    Some(s)
}

impl Image {
    pub fn from_bytes(raw: &[u8]) -> Option<Self> {
        let i = picture(&decode(raw)?)?;
        let dark = black(&i);
        Some(Self(i, dark))
    }
    pub fn is_black(&self) -> bool {
        self.1
    }
    pub fn from_file(path: &std::path::Path) -> Option<Self> {
        Some(Self(picture(&decode(&std::fs::read(path).ok()?)?)?, false))
    }
    pub fn size(&self) -> (i32, i32) {
        (self.0.width().max(1), self.0.height().max(1))
    }
}

/// Only for small icons: the visible part is almost entirely dark.
fn black(i: &ImageSurface) -> bool {
    if i.width() > 256 || i.height() > 256 {
        return false;
    }
    let (mut seen, mut dark) = (0, 0);
    pixels(i, |px| {
        for c in px.iter().filter(|c| **c >> 24 > 128) {
            seen += 1;
            dark += ((c >> 16 & 255).max(c >> 8 & 255).max(c & 255) < 72) as i32;
        }
    });
    seen > 0 && dark * 10 > seen * 9
}

/// An image as at most `side` pixels each way. Only for the locked process of `logo.rs`.
pub fn shrink(raw: &[u8], side: u32) -> Option<Small> {
    let i = decode(raw)?;
    let big = i.width().max(i.height());
    if big == 0 || big > 4096 {
        return None;
    }
    let (w, h) = if big > side { ((i.width() * side / big).max(1), (i.height() * side / big).max(1)) } else { (i.width(), i.height()) };
    let i = if big > side { image::imageops::thumbnail(&i, w, h) } else { i };
    Some(Small { w, h, px: i.as_raw().chunks_exact(4).flat_map(|p| weaken(p).to_le_bytes()).collect() })
}

/// The file for a small picture.
pub fn png(s: &Small) -> Option<Vec<u8>> {
    if s.px.len() != (s.w * s.h * 4) as usize {
        return None;
    }
    // Back to full colors.
    let strong = |p: &[u8]| {
        let f = |v: u8| if p[3] == 0 { 0 } else { (v as u32 * 255 / p[3] as u32).min(255) as u8 };
        [f(p[2]), f(p[1]), f(p[0]), p[3]]
    };
    let i = image::RgbaImage::from_raw(s.w, s.h, s.px.chunks_exact(4).flat_map(strong).collect())?;
    let mut out = std::io::Cursor::new(Vec::new());
    i.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// A bitmap in memory, used for double buffering and the wallpaper cache.
pub struct Surface {
    pub dc: HDC,
    c: Context,
    s: ImageSurface,
    pub w: i32,
    pub h: i32,
}

impl Surface {
    pub fn new(_reference: HDC, w: i32, h: i32) -> Self {
        let s = canvas(w, h, Format::Rgb24);
        let c = Context::new(&s).expect("context");
        Self { dc: HDC(c.to_raw_none() as *mut c_void), c, s, w, h }
    }
    pub fn from_pixels(reference: HDC, px: &[u32], w: i32, h: i32) -> Self {
        let s = Self::new(reference, w, h);
        if w > 0 && h > 0 && px.len() == (w * h) as usize {
            pixels(&s.s, |to| to.copy_from_slice(px));
        }
        s
    }
    /// Show it stretched to another size (used briefly while the window is being resized).
    pub fn stretch_to(&self, dc: HDC, x: i32, y: i32, w: i32, h: i32) {
        if let Some(c) = context(dc) {
            put(&c, &self.s, &rect(x, y, w, h), Filter::Good);
        }
    }
    /// Place it on the canvas `to` at layout position `x`, which counts from the right when the layout is mirrored.
    pub fn place(&self, to: &Surface, x: i32, y: i32) {
        self.copy_to(to.dc, side_x(x, self.w, to.w), y);
    }
    pub fn copy_to(&self, dc: HDC, x: i32, y: i32) {
        let Some(c) = context(dc) else { return };
        let _ = c.save();
        c.set_operator(Operator::Source);
        c.rectangle(x as f64, y as f64, self.w as f64, self.h as f64);
        let _ = c.set_source_surface(&self.s, x as f64, y as f64);
        c.source().set_filter(Filter::Nearest);
        let _ = c.fill();
        let _ = c.restore();
    }
}

/// `0` is a description for Pango, with a size in pixels. `1`: draws icons.
pub struct Font(pub HFONT, bool);

/// The font of the desktop.
fn family() -> &'static str {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| {
        let own = gtk4::is_initialized_main_thread().then(|| gtk4::Settings::default()?.gtk_font_name()).flatten();
        own.and_then(|n| Some(pango::FontDescription::from_string(&n).family()?.to_string())).unwrap_or("sans-serif".into())
    })
}

impl Font {
    pub fn new(px: i32, weight: i32, icon: bool) -> Self {
        let mut d = pango::FontDescription::new();
        d.set_family(family());
        d.set_weight(match weight {
            ..=300 => pango::Weight::Light,
            301..=399 => pango::Weight::Semilight,
            400..=500 => pango::Weight::Normal,
            _ => pango::Weight::Semibold,
        });
        d.set_absolute_size((px.max(1) * pango::SCALE) as f64);
        Self(HFONT(Box::into_raw(Box::new(d)) as *mut c_void), icon)
    }
    fn font(&self) -> &pango::FontDescription {
        // SAFETY: made in `new` and released in `drop`.
        unsafe { &*(self.0 .0 as *const pango::FontDescription) }
    }
    fn px(&self) -> f64 {
        self.font().size() as f64 / pango::SCALE as f64
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        // SAFETY: gives back what `new` made.
        drop(unsafe { Box::from_raw(self.0 .0 as *mut pango::FontDescription) });
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Align(u8);
pub const LEFT: Align = Align(0);
pub const CENTER: Align = Align(1);
pub const RIGHT: Align = Align(2);

/// The layout is computed from the left. For right-to-left languages everything is mirrored here: the real left
/// edge of something `w` wide placed at `x`, on a surface `whole` wide.
pub fn side_x(x: i32, w: i32, whole: i32) -> i32 {
    if rtl() { whole - x - w } else { x }
}

/// Forward and back arrows swap directions when the layout is mirrored.
fn turned(s: &str) -> &str {
    match s {
        "\u{E72B}" => "\u{E72A}",
        "\u{E72A}" => "\u{E72B}",
        "\u{E76B}" => "\u{E76C}",
        "\u{E76C}" => "\u{E76B}",
        _ => s,
    }
}

/// Arabic, Hebrew, and related letters.
fn right_letter(c: char) -> bool {
    c.is_alphabetic() && matches!(c, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}')
}

/// This text is written from right to left: decided by its first letter, as on web pages.
pub fn starts_right(s: &str) -> bool {
    s.chars().find(|c| c.is_alphabetic()).is_some_and(right_letter)
}

/// Whether a text is laid out from right to left, including its digits and punctuation. Page titles and bookmarks can
/// be Arabic even when Gennium uses another language.
fn reading(s: &str) -> bool {
    starts_right(s) || rtl() && s.chars().any(right_letter)
}

const UNIT: f64 = pango::SCALE as f64;

fn layout(s: &str, font: &Font, right: bool) -> pango::Layout {
    thread_local!(static CONTEXT: pango::Context = {
        let c = pangocairo::FontMap::default().create_context();
        let mut o = cairo::FontOptions::new().expect("font options");
        o.set_antialias(cairo::Antialias::Gray);
        o.set_hint_style(cairo::HintStyle::Slight);
        o.set_hint_metrics(cairo::HintMetrics::Off);
        text::context_set_font_options(&c, Some(&o));
        c.set_round_glyph_positions(false);
        c
    });
    CONTEXT.with(|c| {
        c.set_base_dir(if right { pango::Direction::Rtl } else { pango::Direction::Ltr });
        let l = pango::Layout::new(c);
        l.set_auto_dir(false);
        l.set_font_description(Some(font.font()));
        l.set_text(s);
        l
    })
}

/// The lines of a paragraph that is `w` wide, and the distance between them.
fn lines(s: &str, w: i32, font: &Font) -> (pango::Layout, i32) {
    let l = layout(s, font, reading(s));
    l.set_width(w.max(1) * pango::SCALE);
    l.set_wrap(pango::WrapMode::WordChar);
    (l, (font.px() * 1.33).round() as i32)
}

pub struct Canvas {
    c: Option<Context>,
    /// Width of the surface when drawing is mirrored (right-to-left languages), otherwise zero.
    flip: i32,
}

impl Canvas {
    /// The real position of `r`.
    fn at(&self, r: &RECT) -> RECT {
        if self.flip == 0 { *r } else { RECT { left: self.flip - r.right, right: self.flip - r.left, ..*r } }
    }

    pub fn new(to: &Surface) -> Self {
        Self { c: Some(to.c.clone()), flip: if rtl() { to.w } else { 0 } }
    }

    /// Only for measuring text.
    pub fn measure(dc: HDC) -> Self {
        Self { c: context(dc), flip: 0 }
    }

    /// High quality canvas for images that are cached once (wallpaper, thumbnails).
    pub fn hq(dc: HDC) -> Self {
        Self::measure(dc)
    }

    fn ink(c: &Context, argb: u32) {
        let [r, g, b, a] = parts(argb);
        c.set_source_rgba(r, g, b, a);
    }

    pub fn fill(&self, r: &RECT, rgb: u32) {
        self.shade(r, 0xff00_0000 | rgb);
    }

    /// A translucent layer of color over an area.
    pub fn shade(&self, r: &RECT, argb: u32) {
        let r = self.at(r);
        let Some(c) = self.c.as_ref().filter(|_| r.right > r.left && r.bottom > r.top) else { return };
        Self::ink(c, argb);
        c.rectangle(r.left as f64, r.top as f64, (r.right - r.left) as f64, (r.bottom - r.top) as f64);
        let _ = c.fill();
    }

    /// Rounded rectangle; color 0xAARRGGBB.
    pub fn round(&self, r: &RECT, radius: i32, argb: u32) {
        self.round2(r, radius, argb, argb);
    }

    /// Rounded rectangle with a color gradient from left to right.
    pub fn round2(&self, r: &RECT, radius: i32, argb: u32, argb2: u32) {
        let r = &self.at(r);
        self.shape(r, argb, argb2, |c| Self::add_round(c, r, radius));
    }

    /// Outlines in pixels, in one color.
    pub fn outline(&self, all: &[Vec<(f32, f32)>], argb: u32) {
        let Some(c) = &self.c else { return };
        Self::ink(c, argb);
        c.set_fill_rule(FillRule::Winding);
        for one in all {
            c.new_path();
            for (i, p) in one.iter().enumerate() {
                let x = if self.flip == 0 { p.0 as f64 } else { self.flip as f64 - p.0 as f64 };
                if i == 0 { c.move_to(x, p.1 as f64) } else { c.line_to(x, p.1 as f64) }
            }
            let _ = c.fill();
        }
    }

    /// Rounded outline `t` thick, drawn inside `r`.
    pub fn ring(&self, r: &RECT, radius: i32, t: i32, argb: u32, argb2: u32) {
        let r = &self.at(r);
        let inner = RECT { left: r.left + t, top: r.top + t, right: r.right - t, bottom: r.bottom - t };
        self.shape(r, argb, argb2, |c| {
            Self::add_round(c, r, radius);
            Self::add_round(c, &inner, radius - t);
        });
    }

    /// Cover the four corners of `r` with the background color, so that the image inside looks rounded.
    pub fn corners(&self, r: &RECT, radius: i32, argb: u32) {
        let r = &self.at(r);
        self.shape(r, argb, argb, |c| {
            c.rectangle(r.left as f64 - 1.0, r.top as f64 - 1.0, (r.right - r.left) as f64 + 2.0, (r.bottom - r.top) as f64 + 2.0);
            Self::add_round(c, r, radius);
        });
    }

    fn add_round(c: &Context, r: &RECT, radius: i32) {
        use std::f64::consts::PI;
        let (l, t, w, h) = (r.left as f64, r.top as f64, (r.right - r.left) as f64, (r.bottom - r.top) as f64);
        let d = (radius as f64).min(w / 2.0).min(h / 2.0);
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        if d <= 0.0 {
            return c.rectangle(l, t, w, h);
        }
        c.new_sub_path();
        c.arc(l + w - d, t + d, d, -PI / 2.0, 0.0);
        c.arc(l + w - d, t + h - d, d, 0.0, PI / 2.0);
        c.arc(l + d, t + h - d, d, PI / 2.0, PI);
        c.arc(l + d, t + d, d, PI, PI * 1.5);
        c.close_path();
    }

    /// Fill what `build` adds to the path; parts that overlap cancel out. `r` is already the real position; only the
    /// gradient direction is still mirrored here.
    fn shape(&self, r: &RECT, argb: u32, argb2: u32, build: impl Fn(&Context)) {
        let Some(c) = self.c.as_ref().filter(|_| r.right > r.left && r.bottom > r.top) else { return };
        if argb == argb2 {
            Self::ink(c, argb);
        } else {
            let (a, b) = if self.flip == 0 { (argb, argb2) } else { (argb2, argb) };
            Self::blend(c, &[(a, 0.0), (b, 1.0)], (r.left as f64, 0.0), (r.right as f64, 0.0));
        }
        c.new_path();
        c.set_fill_rule(FillRule::EvenOdd);
        build(c);
        let _ = c.fill();
    }

    fn blend(c: &Context, stops: &[(u32, f64)], from: (f64, f64), to: (f64, f64)) {
        let g = LinearGradient::new(from.0, from.1, to.0, to.1);
        for (argb, at) in stops {
            let [r, gr, b, a] = parts(*argb);
            g.add_color_stop_rgba(*at, r, gr, b, a);
        }
        let _ = c.set_source(&g);
    }

    /// An arc `t` thick inside `r`; angles in degrees, 0 = right.
    pub fn arc(&self, r: &RECT, t: i32, argb: u32, start: f32, sweep: f32) {
        let Some(c) = &self.c else { return };
        let (r, t) = (self.at(r), t.max(1) as f64);
        let (w, h) = ((r.right - r.left) as f64, (r.bottom - r.top) as f64);
        Self::ink(c, argb);
        c.set_line_width(t);
        c.set_line_cap(if sweep < 360.0 { LineCap::Round } else { LineCap::Butt });
        c.new_path();
        c.arc(r.left as f64 + w / 2.0, r.top as f64 + h / 2.0, ((w.min(h) - t) / 2.0).max(0.0), (start as f64).to_radians(), (start as f64 + sweep as f64).to_radians());
        let _ = c.stroke();
    }

    /// The Gennium logo: a letter G that runs like an orbit, with a moon where it opens. It is light on dark ground
    /// and dark on light ground.
    pub fn logo(&self, x: i32, y: i32, size: i32) {
        let Some(c) = &self.c else { return };
        let r = self.at(&rect(x, y, size, size));
        let dark = Self::dark_at(c, r.left + size / 2, r.top + size / 2);
        let (a, b, moon) = if dark { (0xffcf_d6d6, 0xff5f_938f, 0xffff_ffff) } else { (0xff4b_7273, 0xff04_2631, 0xff4b_7273) };
        const R: f64 = 36.0;
        let (x, y, k) = (r.left as f64, r.top as f64, size as f64 / 100.0);
        // from the upper right over the left to the right, then the bar into the middle
        c.new_path();
        c.arc_negative(x + 50.0 * k, y + 50.0 * k, R * k, (-73.0f64).to_radians(), (-360.0f64).to_radians());
        c.line_to(x + 59.0 * k, y + 50.0 * k);
        c.set_line_width(14.0 * k);
        c.set_line_cap(LineCap::Round);
        c.set_line_join(LineJoin::Round);
        Self::blend(c, &[(a, 0.0), (b, 1.0)], (x + 22.0 * k, y + 10.0 * k), (x + 66.0 * k, y + 94.0 * k));
        let _ = c.stroke();
        // The moon is on the same orbit.
        let turn = (-38.0f64).to_radians();
        Self::ink(c, moon);
        c.new_path();
        c.arc(x + (50.0 + R * turn.cos()) * k, y + (50.0 + R * turn.sin()) * k, 8.6 * k, 0.0, std::f64::consts::TAU);
        let _ = c.fill();
    }

    /// Whether what is painted here so far is dark. The window itself cannot be asked; nothing draws the logo there.
    fn dark_at(c: &Context, x: i32, y: i32) -> bool {
        let Ok(s) = ImageSurface::try_from(c.target()) else { return true };
        let (w, h) = (s.width(), s.height());
        let v = pixels(&s, |p| p[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize]);
        v.is_none_or(|v| (v >> 16 & 255) * 3 + (v >> 8 & 255) * 6 + (v & 255) < 1300)
    }

    /// A comet: the tab that burns out by itself, and the memory in use.
    fn comet(c: &Context, r: &RECT, px: f64, rgb: u32) {
        let (x, y) = ((r.left + r.right) as f64 / 2.0 - px / 2.0, (r.top + r.bottom) as f64 / 2.0 - px / 2.0);
        Self::ink(c, 0xff00_0000 | rgb);
        c.set_line_width((px * 0.092).max(1.0));
        c.set_line_cap(LineCap::Round);
        c.new_path();
        for (a, b, d, e) in [(0.52, 0.50, 0.96, 0.06), (0.33, 0.40, 0.62, 0.11), (0.62, 0.69, 0.91, 0.40)] {
            c.move_to(x + a * px, y + b * px);
            c.line_to(x + d * px, y + e * px);
        }
        let d = px * 0.20;
        c.new_sub_path();
        c.arc(x + px * 0.09 + d, y + px * 0.52 + d, d, 0.0, std::f64::consts::TAU);
        let _ = c.stroke();
    }

    pub fn image(&self, img: &Image, r: &RECT) {
        if let Some(c) = &self.c {
            put(c, &img.0, &self.at(r), Filter::Good);
        }
    }

    /// An image cut to rounded corners.
    pub fn image_round(&self, img: &Image, r: &RECT, radius: i32) {
        let Some(c) = &self.c else { return };
        let _ = c.save();
        c.new_path();
        Self::add_round(c, &self.at(r), radius);
        c.clip();
        self.image(img, r);
        let _ = c.restore();
    }

    /// Fit an image inside the rectangle without stretching it, then clip it to rounded corners.
    pub fn image_fit_round(&self, img: &Image, r: &RECT, radius: i32) {
        let (iw, ih) = img.size();
        let rw = (r.right - r.left).max(1);
        let rh = (r.bottom - r.top).max(1);
        let k = (rw as f64 / iw.max(1) as f64).min(rh as f64 / ih.max(1) as f64);
        let (dw, dh) = ((iw as f64 * k).round() as i32, (ih as f64 * k).round() as i32);
        let fitted = rect(r.left + (rw - dw) / 2, r.top + (rh - dh) / 2, dw.max(1), dh.max(1));
        self.image_round(img, &fitted, radius);
    }

    /// The image fills the area without changing its aspect ratio (like "cover").
    pub fn cover(&self, img: &Image, w: i32, h: i32) {
        let (iw, ih) = img.size();
        let k = (w as f64 / iw as f64).max(h as f64 / ih as f64);
        let (dw, dh) = ((iw as f64 * k).ceil() as i32, (ih as f64 * k).ceil() as i32);
        if let Some(c) = &self.c {
            put(c, &img.0, &self.at(&rect((w - dw) / 2, (h - dh) / 2, dw, dh)), Filter::Best);
        }
    }

    pub fn text(&self, s: &str, r: &RECT, font: &Font, rgb: u32, align: Align) {
        let s = if self.flip == 0 { s } else { turned(s) };
        let Some(c) = self.c.as_ref().filter(|_| !s.is_empty()) else { return };
        let r = self.at(r);
        if let (true, Some(g)) = (font.1, s.chars().next().filter(|c| ('\u{e000}'..='\u{f8ff}').contains(c))) {
            return Self::symbol(c, g, &r, font, rgb);
        }
        let right = reading(s);
        let marked = if right { crate::lang::hold_units(s) } else { String::new() };
        let s: String = if marked.is_empty() { s } else { &marked }.chars().map(|c| if c == '\n' || c == '\0' { ' ' } else { c }).take(400).collect();
        let room = (r.right - r.left) as f64;
        let l = layout(&s, font, right);
        l.set_single_paragraph_mode(true);
        let wide = |l: &pango::Layout| l.extents().1.width() as f64 / UNIT;
        if wide(&l) > room + 0.5 {
            l.set_ellipsize(pango::EllipsizeMode::End);
            l.set_width((room.max(0.0) * UNIT) as i32);
            if wide(&l) > room + 1.0 {
                return; // not even the dots fit
            }
        }
        let align = match align {
            LEFT if self.flip != 0 => RIGHT,
            RIGHT if self.flip != 0 => LEFT,
            a => a,
        };
        let (_, all) = l.extents();
        let w = all.width() as f64 / UNIT;
        let x = match align {
            CENTER => r.left as f64 + (room - w) / 2.0,
            RIGHT => r.right as f64 - w,
            _ => r.left as f64,
        };
        // Letters of another font in the same line must not move it.
        let line = l.baseline() as f64 / UNIT;
        let (up, down) = Self::reach(&l, font);
        let y = r.top as f64 + ((r.bottom - r.top) as f64 - up - down) / 2.0 + up;
        Self::ink(c, 0xff00_0000 | rgb);
        c.move_to((x - all.x() as f64 / UNIT).round(), y.round() - line);
        text::show_layout(c, &l);
    }

    /// How far the letters of this font reach above and below their line.
    fn reach(l: &pango::Layout, font: &Font) -> (f64, f64) {
        thread_local!(static KNOWN: std::cell::RefCell<HashMap<(i32, i32), (f64, f64)>> = std::cell::RefCell::default());
        let d = font.font();
        let key = (d.size(), cairo::glib::translate::IntoGlib::into_glib(d.weight()));
        KNOWN.with_borrow_mut(|k| {
            *k.entry(key).or_insert_with(|| {
                let m = l.context().metrics(Some(d), None);
                (m.ascent() as f64 / UNIT, m.descent() as f64 / UNIT)
            })
        })
    }

    /// Text on several lines.
    pub fn para(&self, s: &str, r: &RECT, font: &Font, rgb: u32) {
        let Some(c) = &self.c else { return };
        let r = self.at(r);
        let s: String = s.chars().take(1000).collect();
        let (all, step) = lines(&s, r.right - r.left, font);
        let (up, down) = Self::reach(&all, font);
        // Arabic paragraphs are right-aligned, because that is where their lines begin.
        let right = reading(&s) || self.flip != 0;
        Self::ink(c, 0xff00_0000 | rgb);
        for (i, l) in all.lines_readonly().iter().enumerate() {
            let top = r.top + step * i as i32;
            if top + step > r.bottom + step / 2 {
                break;
            }
            let w = l.extents().1.width() as f64 / UNIT;
            let x = if right { r.right as f64 - w } else { r.left as f64 };
            c.move_to(x.round(), (top as f64 + (step as f64 - up - down) / 2.0 + up).round());
            text::show_layout_line(c, l);
        }
    }

    pub fn para_height(&self, s: &str, w: i32, font: &Font) -> i32 {
        let s: String = s.chars().take(1000).collect();
        let (all, step) = lines(&s, w, font);
        all.line_count() * step
    }

    pub fn text_width(&self, s: &str, font: &Font) -> i32 {
        let s: String = s.chars().take(200).collect();
        if s.is_empty() { 0 } else { (layout(&s, font, reading(&s)).extents().1.width() as f64 / UNIT).ceil() as i32 }
    }

    /// One icon in the middle of `r`.
    fn symbol(c: &Context, g: char, r: &RECT, font: &Font, rgb: u32) {
        let px = font.px();
        if g == '\u{ECAD}' {
            return Self::comet(c, r, px, rgb);
        }
        let Some(path) = icons().get(&g) else { return };
        // The drawings leave a margin of a tenth on every side, unlike the letters of the font on Windows.
        let k = px * 1.2 / 20.0;
        let _ = c.save();
        c.translate(((r.left + r.right) as f64 / 2.0 - 10.0 * k).round(), ((r.top + r.bottom) as f64 / 2.0 - 10.0 * k).round());
        c.scale(k, k);
        c.new_path();
        c.set_fill_rule(FillRule::EvenOdd);
        for step in path {
            match *step {
                Step::Move(x, y) => c.move_to(x, y),
                Step::Line(x, y) => c.line_to(x, y),
                Step::Curve([a, b, d, e, x, y]) => c.curve_to(a, b, d, e, x, y),
                Step::Close => c.close_path(),
            }
        }
        Self::ink(c, 0xff00_0000 | rgb);
        let _ = c.fill();
        let _ = c.restore();
    }
}

enum Step {
    Move(f64, f64),
    Line(f64, f64),
    Curve([f64; 6]),
    Close,
}

/// The outlines of the icons, by their number in the font "Segoe Fluent Icons" of Windows; see `tools/fluent.py`.
fn icons() -> &'static HashMap<char, Vec<Step>> {
    static ALL: OnceLock<HashMap<char, Vec<Step>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let lines = include_str!("../icons.txt").lines().filter(|l| !l.starts_with('#'));
        lines
            .filter_map(|l| {
                let (code, path) = l.split_once('|')?;
                let mut out = Vec::new();
                for part in path.split_inclusive(|c: char| c.is_ascii_alphabetic()).collect::<Vec<_>>().windows(2) {
                    let n: Vec<f64> = part[1].trim_end_matches(|c: char| c.is_ascii_alphabetic()).split(' ').filter_map(|n| n.parse().ok()).collect();
                    out.push(match (part[0].chars().last()?, n.as_slice()) {
                        ('M', &[x, y]) => Step::Move(x, y),
                        ('L', &[x, y]) => Step::Line(x, y),
                        ('C', n) => Step::Curve(n.try_into().ok()?),
                        _ => Step::Close,
                    });
                }
                Some((char::from_u32(u32::from_str_radix(code, 16).ok()?)?, out))
            })
            .collect()
    })
}

#[path = "../../src/mark.rs"]
#[allow(dead_code)] // the shapes that are drawn with curves here
pub mod mark;

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &Surface, x: i32, y: i32) -> u32 {
        pixels(&s.s, |p| p[(y * s.w + x) as usize] & 0xff_ffff).unwrap()
    }

    #[test]
    fn arah_teks() {
        let f = super::starts_right;
        assert!(f("مرحبا!") && f("(12) مرحبا Gennium") && f("שלום"));
        assert!(!f("Gennium مرحبا") && !f("https://ar.wikipedia.org/wiki/مصر") && !f("123 !") && !f(""));
    }

    /// Every icon the shared code draws must have an outline here.
    #[test]
    fn semua_ikon_ada() {
        for src in [include_str!("../../src/app.rs"), include_str!("../../src/ui.rs"), include_str!("../../src/dl.rs"), include_str!("../../src/ext.rs"), include_str!("../../src/intro.rs"), include_str!("../../src/media.rs")] {
            for part in src.split("\\u{").skip(1) {
                let Some(c) = part.split('}').next().and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) else { continue };
                if ('\u{E000}'..='\u{F8FF}').contains(&c) && c != '\u{ECAD}' {
                    assert!(icons().get(&c).is_some_and(|p| p.len() > 3), "{:x}", c as u32);
                }
            }
        }
    }

    /// Positions, gradients, copies, and letters land where they should, the right way up.
    #[test]
    fn melukis() {
        let s = Surface::new(HDC::default(), 100, 60);
        let c = Canvas::new(&s);
        c.fill(&rect(0, 0, 100, 60), 0x102030);
        c.fill(&rect(10, 5, 20, 10), 0xff0000);
        assert_eq!((at(&s, 10, 5), at(&s, 29, 14), at(&s, 30, 14), at(&s, 10, 15)), (0xff0000, 0xff0000, 0x102030, 0x102030));
        c.round2(&rect(0, 20, 100, 10), 0, 0xff00_0000, 0xffff_ffff);
        assert!(at(&s, 5, 25) & 255 < 40 && at(&s, 95, 25) & 255 > 215);
        let t = Surface::new(HDC::default(), 40, 40);
        s.copy_to(t.dc, -10, -5);
        assert_eq!((at(&t, 0, 0), at(&t, 19, 9), at(&t, 20, 9)), (0xff0000, 0xff0000, 0x102030));
        // A letter T: its bar is at the top.
        let c = Canvas::new(&t);
        c.fill(&rect(0, 0, 40, 40), 0);
        c.text("T", &rect(0, 0, 40, 40), &Font::new(30, 400, false), 0xffffff, CENTER);
        let ink = |y: i32| (0..40).filter(|x| at(&t, *x, y) & 255 > 128).count();
        let rows: Vec<usize> = (0..40).map(ink).filter(|n| *n > 0).collect();
        assert!(rows[0] > 10 && *rows.last().unwrap() < 6, "{rows:?}");
        let p = Surface::from_pixels(HDC::default(), &[1, 2, 3, 4, 5, 6], 3, 2);
        assert_eq!((at(&p, 0, 0), at(&p, 2, 0), at(&p, 0, 1)), (1, 3, 4));
    }

    /// An icon leaves ink in its own color, in the middle of its place.
    #[test]
    fn ikon_terlihat() {
        let s = Surface::new(HDC::default(), 40, 40);
        let c = Canvas::new(&s);
        c.fill(&rect(0, 0, 40, 40), 0);
        c.text("\u{E710}", &rect(0, 0, 40, 40), &Font::new(28, 400, true), 0x00ff00, CENTER);
        let ink: Vec<(i32, i32)> = (0..1600).map(|i| (i % 40, i / 40)).filter(|p| at(&s, p.0, p.1) >> 8 & 255 > 128).collect();
        assert!(ink.len() > 40, "{}", ink.len());
        let (x, y) = (ink.iter().map(|p| p.0).sum::<i32>() / ink.len() as i32, ink.iter().map(|p| p.1).sum::<i32>() / ink.len() as i32);
        assert!((x - 20).abs() < 3 && (y - 20).abs() < 3, "{x} {y}");
    }

    #[test]
    fn mengukur() {
        let (c, f) = (Canvas::measure(HDC::default()), Font::new(20, 400, false));
        assert!(c.text_width("Gennium", &f) > c.text_width("Mad", &f) && c.text_width("", &f) == 0);
        let (one, more) = (c.para_height("satu", 400, &f), c.para_height("satu dua tiga empat lima enam", 80, &f));
        assert!(more >= one * 3 && c.para_height("a\nb", 400, &f) == one * 2, "{one} {more}");
    }

    /// The logo turns dark on light ground and light on dark ground, so it can always be seen.
    #[test]
    fn logo_terlihat() {
        for back in [0x041420, 0xcfd6d6] {
            let s = Surface::new(HDC::default(), 64, 64);
            let c = Canvas::new(&s);
            c.fill(&rect(0, 0, 64, 64), back);
            c.logo(0, 0, 64);
            let far = |p: u32| [16, 8, 0].iter().map(|b| (p >> b & 255).abs_diff(back >> b & 255)).sum::<u32>() > 180;
            let n = (0..64 * 64).filter(|i| far(at(&s, i % 64, i / 64))).count();
            assert!(n > 500, "{back:06x} {n}");
        }
    }

    #[test]
    fn gambar_kecil() {
        let small = shrink(include_bytes!("../../assets/gennium.ico"), 64).unwrap();
        let p = png(&small).unwrap();
        assert!((small.w, small.h) == (64, 64) && p.starts_with(b"\x89PNG") && Image::from_bytes(&p).unwrap().size() == (64, 64));
        assert!(shrink(b"<!doctype html><title>404</title>", 64).is_none());
    }
}
