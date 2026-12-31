//! A thin wrapper around GDI/GDI+ for drawing the interface without HTML.
use crate::lang::rtl;
use std::ptr::null_mut;
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Graphics::GdiPlus::*;
use windows::Win32::System::Com::IStream;
use windows::Win32::UI::Shell::SHCreateMemStream;

#[path = "mark.rs"]
pub mod mark;
use mark::Point;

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

pub fn startup() {
    let mut token = 0usize;
    let input = GdiplusStartupInput { GdiplusVersion: 1, ..Default::default() };
    unsafe { GdiplusStartup(&mut token, &input, null_mut()) };
}

/// `1`: the image is nearly black, so it disappears on a dark background.
pub struct Image(*mut GpBitmap, bool);

impl Image {
    pub fn from_stream(s: &IStream) -> Option<Self> {
        let mut b = null_mut();
        unsafe { GdipCreateBitmapFromStream(s, &mut b) };
        (!b.is_null()).then(|| Self(b, black(b)))
    }
    /// Unlike `from_file`, the source file is not locked while the image is in use.
    pub fn from_bytes(raw: &[u8]) -> Option<Self> {
        Self::from_stream(&unsafe { SHCreateMemStream(Some(raw)) }?)
    }
    pub fn is_black(&self) -> bool {
        self.1
    }
    pub fn from_file(path: &std::path::Path) -> Option<Self> {
        let mut b = null_mut();
        unsafe { GdipCreateBitmapFromFile(&HSTRING::from(path), &mut b) };
        (!b.is_null()).then_some(Self(b, false))
    }
    pub fn size(&self) -> (i32, i32) {
        let (mut w, mut h) = (0, 0);
        unsafe {
            GdipGetImageWidth(self.0 as _, &mut w);
            GdipGetImageHeight(self.0 as _, &mut h);
        }
        (w.max(1) as i32, h.max(1) as i32)
    }
}

/// Only for small icons: the visible part is almost entirely dark.
fn black(b: *mut GpBitmap) -> bool {
    let (mut w, mut h) = (0, 0);
    unsafe {
        GdipGetImageWidth(b as _, &mut w);
        GdipGetImageHeight(b as _, &mut h);
    }
    if w == 0 || h == 0 || w > 256 || h > 256 {
        return false;
    }
    let (mut seen, mut dark) = (0, 0);
    for i in 0..400u32 {
        let mut c = 0u32;
        unsafe { GdipBitmapGetPixel(b, ((i % 20 * 2 + 1) * w / 40) as i32, ((i / 20 * 2 + 1) * h / 40) as i32, &mut c) };
        if c >> 24 > 128 {
            seen += 1;
            dark += ((c >> 16 & 255).max(c >> 8 & 255).max(c & 255) < 72) as i32;
        }
    }
    seen > 0 && dark * 10 > seen * 9
}

impl Drop for Image {
    fn drop(&mut self) {
        unsafe { GdipDisposeImage(self.0 as _) };
    }
}

/// A screen bitmap in memory, used for double buffering and the wallpaper cache.
pub struct Surface {
    pub dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    pub w: i32,
    pub h: i32,
}

impl Surface {
    pub fn new(reference: HDC, w: i32, h: i32) -> Self {
        unsafe {
            let dc = CreateCompatibleDC(Some(reference));
            let bmp = CreateCompatibleBitmap(reference, w.max(1), h.max(1));
            let old = SelectObject(dc, bmp.into());
            Self { dc, bmp, old, w, h }
        }
    }
    pub fn from_pixels(reference: HDC, px: &[u32], w: i32, h: i32) -> Self {
        let s = Self::new(reference, w, h);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        if px.len() == (w * h) as usize {
            unsafe {
                SetDIBitsToDevice(s.dc, 0, 0, w as u32, h as u32, 0, 0, 0, h as u32, px.as_ptr() as *const _, &info, DIB_RGB_COLORS);
            }
        }
        s
    }
    /// Show it stretched to another size (used briefly while the window is being resized).
    pub fn stretch_to(&self, dc: HDC, x: i32, y: i32, w: i32, h: i32) {
        unsafe {
            SetStretchBltMode(dc, HALFTONE);
            let _ = StretchBlt(dc, x, y, w, h, Some(self.dc), 0, 0, self.w, self.h, SRCCOPY);
        }
    }
    /// Place it on the canvas `to` at layout position `x`, which counts from the right when the layout is mirrored.
    pub fn place(&self, to: &Surface, x: i32, y: i32) {
        self.copy_to(to.dc, side_x(x, self.w, to.w), y);
    }
    pub fn copy_to(&self, dc: HDC, x: i32, y: i32) {
        unsafe {
            let _ = BitBlt(dc, x, y, self.w, self.h, Some(self.dc), 0, 0, SRCCOPY);
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bmp.into());
            let _ = DeleteDC(self.dc);
        }
    }
}

pub struct Font(pub HFONT);

impl Font {
    pub fn new(px: i32, weight: i32, icon: bool) -> Self {
        // The Windows 11 icon font when available; its predecessor on Windows 10.
        let has = |f: &str| {
            let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
            std::path::Path::new(&root).join("Fonts").join(f).exists()
        };
        let face = match icon {
            true if has("SegoeIcons.ttf") => w!("Segoe Fluent Icons"),
            true => w!("Segoe MDL2 Assets"),
            _ => w!("Segoe UI"),
        };
        Self(unsafe {
            CreateFontW(
                -px, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS, FONT_QUALITY(CLEARTYPE_NATURAL_QUALITY as u8), 0, face,
            )
        })
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.0.into());
        }
    }
}

fn add_round(path: *mut GpPath, r: &RECT, radius: i32) {
    let d = (radius * 2).min(r.right - r.left).min(r.bottom - r.top);
    if d <= 0 {
        return;
    }
    unsafe {
        GdipStartPathFigure(path);
        GdipAddPathArcI(path, r.left, r.top, d, d, 180.0, 90.0);
        GdipAddPathArcI(path, r.right - d, r.top, d, d, 270.0, 90.0);
        GdipAddPathArcI(path, r.right - d, r.bottom - d, d, d, 0.0, 90.0);
        GdipAddPathArcI(path, r.left, r.bottom - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);
    }
}

pub const LEFT: DRAW_TEXT_FORMAT = DT_LEFT;
pub const CENTER: DRAW_TEXT_FORMAT = DT_CENTER;
pub const RIGHT: DRAW_TEXT_FORMAT = DT_RIGHT;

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

/// Reading order of a text: Arabic and Hebrew run from right to left, including their digits and punctuation. Page
/// titles and bookmarks can be Arabic even when Gennium uses another language.
fn reading(s: &str) -> DRAW_TEXT_FORMAT {
    if starts_right(s) || rtl() && s.chars().any(right_letter) { DT_RTLREADING } else { DT_LEFT }
}

#[cfg(test)]
mod tests {
    #[test]
    fn arah_teks() {
        let f = super::starts_right;
        assert!(f("مرحبا!") && f("(12) مرحبا Gennium") && f("שלום"));
        assert!(!f("Gennium مرحبا") && !f("https://ar.wikipedia.org/wiki/مصر") && !f("123 !") && !f(""));
    }
}

pub struct Canvas {
    dc: HDC,
    g: *mut GpGraphics,
    /// Width of the surface when drawing is mirrored (right-to-left languages), otherwise zero.
    flip: i32,
}

impl Canvas {
    fn with_mode(dc: HDC, mode: InterpolationMode) -> Self {
        let mut g = null_mut();
        unsafe {
            GdipCreateFromHDC(dc, &mut g);
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetInterpolationMode(g, mode);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
        }
        Self { dc, g, flip: 0 }
    }

    /// The real position of `r`.
    fn at(&self, r: &RECT) -> RECT {
        if self.flip == 0 { *r } else { RECT { left: self.flip - r.right, right: self.flip - r.left, ..*r } }
    }

    /// Canvas for live frames: light bilinear interpolation. Used on every frame, so the cheap mode is chosen; for
    /// small icons and tiny photos the difference is invisible.
    pub fn new(to: &Surface) -> Self {
        let mut c = Self::measure(to.dc);
        if rtl() {
            c.flip = to.w;
        }
        c
    }

    /// Only for measuring text.
    pub fn measure(dc: HDC) -> Self {
        Self::with_mode(dc, InterpolationModeBilinear)
    }

    /// High quality canvas for images that are cached once (wallpaper, thumbnails).
    pub fn hq(dc: HDC) -> Self {
        Self::with_mode(dc, InterpolationModeHighQualityBicubic)
    }

    pub fn fill(&self, r: &RECT, rgb: u32) {
        let r = &self.at(r);
        unsafe {
            let b = CreateSolidBrush(cr(rgb));
            FillRect(self.dc, r, b);
            let _ = DeleteObject(b.into());
        }
    }

    /// A translucent layer of color over an area.
    pub fn shade(&self, r: &RECT, argb: u32) {
        let r = &self.at(r);
        unsafe {
            let mut b = null_mut();
            GdipCreateSolidFill(argb, &mut b);
            GdipFillRectangleI(self.g, b as _, r.left, r.top, r.right - r.left, r.bottom - r.top);
            GdipDeleteBrush(b as _);
        }
    }

    /// Rounded rectangle; color 0xAARRGGBB.
    pub fn round(&self, r: &RECT, radius: i32, argb: u32) {
        self.round2(r, radius, argb, argb);
    }

    /// Rounded rectangle with a color gradient from left to right.
    pub fn round2(&self, r: &RECT, radius: i32, argb: u32, argb2: u32) {
        let r = &self.at(r);
        self.shape(r, argb, argb2, |p| add_round(p, r, radius));
    }

    /// Fill outlines from `mark.rs`; `put` turns their grid into pixels.
    fn areas<'a>(&self, all: impl IntoIterator<Item = &'a Vec<Point>>, put: &dyn Fn(Point) -> PointF, brush: *mut GpBrush) {
        for one in all {
            let p: Vec<PointF> = one.iter().map(|p| put(*p)).collect();
            unsafe { GdipFillPolygon(self.g, brush, p.as_ptr(), p.len() as i32, FillModeAlternate) };
        }
    }

    /// The same in one color.
    fn plain<'a>(&self, all: impl IntoIterator<Item = &'a Vec<Point>>, put: &dyn Fn(Point) -> PointF, argb: u32) {
        let mut brush = null_mut();
        unsafe { GdipCreateSolidFill(argb, &mut brush) };
        self.areas(all, put, brush as _);
        unsafe { GdipDeleteBrush(brush as _) };
    }

    /// Outlines in pixels, in one color.
    pub fn outline(&self, all: &[Vec<Point>], argb: u32) {
        self.plain(all, &|p| PointF { X: if self.flip == 0 { p.0 } else { self.flip as f32 - p.0 }, Y: p.1 }, argb);
    }

    /// A comet in the middle of `r`, in place of the flame of the icon font.
    fn comet(&self, r: &RECT, px: i32, rgb: u32) {
        let k = px as f32;
        let (x, y) = ((r.left + r.right) as f32 / 2.0 - k / 2.0, (r.top + r.bottom) as f32 / 2.0 - k / 2.0);
        self.plain(&mark::comet(), &|p| PointF { X: x + p.0 * k, Y: y + p.1 * k }, 0xff00_0000 | rgb);
    }

    fn leaf(&self, r: &RECT, px: i32, rgb: u32) {
        let k = px as f32;
        let (x, y) = ((r.left + r.right) as f32 / 2.0 - k / 2.0, (r.top + r.bottom) as f32 / 2.0 - k / 2.0);
        self.plain(&mark::leaf(), &|p| PointF { X: x + p.0 * k, Y: y + p.1 * k }, 0xff00_0000 | rgb);
    }

    /// Whether what is painted here so far is dark.
    fn dark_at(&self, x: i32, y: i32) -> bool {
        // 0x00BBGGRR; all bits set outside the surface.
        let v = unsafe { GetPixel(self.dc, x, y) }.0;
        v == u32::MAX || (v & 255) * 3 + (v >> 8 & 255) * 6 + (v >> 16 & 255) < 1300
    }

    /// Rounded outline `t` thick, drawn inside `r`.
    pub fn ring(&self, r: &RECT, radius: i32, t: i32, argb: u32, argb2: u32) {
        let r = &self.at(r);
        let inner = RECT { left: r.left + t, top: r.top + t, right: r.right - t, bottom: r.bottom - t };
        self.shape(r, argb, argb2, |p| {
            add_round(p, r, radius);
            add_round(p, &inner, radius - t);
        });
    }

    /// Cover the four corners of `r` with the background color, so that the image inside looks rounded.
    pub fn corners(&self, r: &RECT, radius: i32, argb: u32) {
        let r = &self.at(r);
        self.shape(r, argb, argb, |p| {
            unsafe { GdipAddPathRectangleI(p, r.left - 1, r.top - 1, r.right - r.left + 2, r.bottom - r.top + 2) };
            add_round(p, r, radius);
        });
    }

    /// `r` is already the real position; only the gradient direction is still mirrored here.
    fn shape(&self, r: &RECT, argb: u32, argb2: u32, build: impl FnOnce(*mut GpPath)) {
        let (argb, argb2) = if self.flip == 0 { (argb, argb2) } else { (argb2, argb) };
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w <= 0 || h <= 0 {
            return;
        }
        unsafe {
            let (mut brush, mut path): (*mut GpSolidFill, _) = (null_mut(), null_mut());
            if argb == argb2 {
                GdipCreateSolidFill(argb, &mut brush);
            } else {
                let gr = Rect { X: r.left - 1, Y: r.top - 1, Width: w + 2, Height: h + 2 };
                let mut grad = null_mut();
                GdipCreateLineBrushFromRectI(&gr, argb, argb2, LinearGradientModeHorizontal, WrapModeTileFlipXY, &mut grad);
                brush = grad as _;
            }
            GdipCreatePath(FillModeAlternate, &mut path);
            build(path);
            GdipFillPath(self.g, brush as _, path);
            GdipDeletePath(path);
            GdipDeleteBrush(brush as _);
        }
    }

    /// An arc `t` thick inside `r`; angles in degrees, 0 = right.
    pub fn arc(&self, r: &RECT, t: i32, argb: u32, start: f32, sweep: f32) {
        let r = &self.at(r);
        let i = t / 2;
        unsafe {
            let mut pen = null_mut();
            GdipCreatePen1(argb, t.max(1) as f32, UnitPixel, &mut pen);
            if sweep < 360.0 {
                GdipSetPenStartCap(pen, LineCapRound);
                GdipSetPenEndCap(pen, LineCapRound);
            }
            GdipDrawArcI(self.g, pen, r.left + i, r.top + i, r.right - r.left - t, r.bottom - r.top - t, start, sweep);
            GdipDeletePen(pen);
        }
    }

    /// The Gennium logo: a letter G that runs like an orbit, with a moon where it opens. It is light on dark ground
    /// and dark on light ground.
    pub fn logo(&self, x: i32, y: i32, size: i32) {
        let r = self.at(&rect(x, y, size, size));
        let dark = self.dark_at(r.left + size / 2, r.top + size / 2);
        let (a, b, moon) = if dark { (0xffcf_d6d6, 0xff5f_938f, 0xffff_ffff) } else { (0xff4b_7273, 0xff04_2631, 0xff4b_7273) };
        let k = size as f32 / 100.0;
        let put = |p: Point| PointF { X: r.left as f32 + p.0 * k, Y: r.top as f32 + p.1 * k };
        let (from, to) = (put((22.0, 10.0)), put((66.0, 94.0)));
        let mut brush = null_mut();
        unsafe { GdipCreateLineBrush(&from, &to, a, b, WrapModeTileFlipXY, &mut brush) };
        self.areas(&mark::letter(), &put, brush as _);
        unsafe { GdipDeleteBrush(brush as _) };
        self.plain([&mark::moon()], &put, moon);
    }

    pub fn image(&self, img: &Image, r: &RECT) {
        let r = &self.at(r);
        unsafe {
            GdipDrawImageRectI(self.g, img.0 as _, r.left, r.top, r.right - r.left, r.bottom - r.top);
        }
    }

    /// An image cut to rounded corners.
    pub fn image_round(&self, img: &Image, r: &RECT, radius: i32) {
        unsafe {
            let mut p = null_mut();
            GdipCreatePath(FillModeAlternate, &mut p);
            add_round(p, &self.at(r), radius);
            GdipSetClipPath(self.g, p, CombineModeReplace);
            self.image(img, r);
            GdipResetClip(self.g);
            GdipDeletePath(p);
        }
    }

    /// An image fitted inside `r` without stretching (aspect-preserving "contain"), clipped to rounded corners.
    pub fn image_fit_round(&self, img: &Image, r: &RECT, radius: i32) {
        let (iw, ih) = img.size();
        let rw = (r.right - r.left).max(1);
        let rh = (r.bottom - r.top).max(1);
        let scale = (rw as f64 / iw.max(1) as f64).min(rh as f64 / ih.max(1) as f64);
        let dw = ((iw as f64 * scale).round() as i32).max(1);
        let dh = ((ih as f64 * scale).round() as i32).max(1);
        let dst = rect(r.left + (rw - dw) / 2, r.top + (rh - dh) / 2, dw, dh);
        unsafe {
            let mut p = null_mut();
            GdipCreatePath(FillModeAlternate, &mut p);
            add_round(p, &self.at(r), radius);
            GdipSetClipPath(self.g, p, CombineModeReplace);
            self.image(img, &dst);
            GdipResetClip(self.g);
            GdipDeletePath(p);
        }
    }

    /// The image fills the area without changing its aspect ratio (like "cover").
    pub fn cover(&self, img: &Image, w: i32, h: i32) {
        let (iw, ih) = img.size();
        let k = (w as f64 / iw as f64).max(h as f64 / ih as f64);
        let (dw, dh) = ((iw as f64 * k).ceil() as i32, (ih as f64 * k).ceil() as i32);
        self.image(img, &rect((w - dw) / 2, (h - dh) / 2, dw, dh));
    }

    pub fn text(&self, s: &str, r: &RECT, font: &Font, rgb: u32, align: DRAW_TEXT_FORMAT) {
        if s == "\u{ECAD}" {
            return self.comet(&self.at(r), self.text_width(s, font), rgb);
        }
        if s == "\u{EFFF}" {
            return self.leaf(&self.at(r), self.text_width("\u{ECAD}", font), rgb);
        }
        let s = if self.flip == 0 { s } else { turned(s) };
        let marked = if reading(s) != DT_LEFT { crate::lang::hold_units(s) } else { String::new() };
        let mut buf: Vec<u16> = if marked.is_empty() { s } else { &marked }.encode_utf16().take(400).collect();
        if buf.is_empty() {
            return;
        }
        let mut r = self.at(r);
        let align = match align {
            LEFT if self.flip != 0 => RIGHT,
            RIGHT if self.flip != 0 => LEFT,
            a => a,
        };
        unsafe {
            SelectObject(self.dc, font.0.into());
            SetBkMode(self.dc, TRANSPARENT);
            SetTextColor(self.dc, cr(rgb));
            DrawTextW(self.dc, &mut buf, &mut r, align | reading(s) | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS);
        }
    }

    /// Text on several lines.
    pub fn para(&self, s: &str, r: &RECT, font: &Font, rgb: u32) {
        let mut buf: Vec<u16> = s.encode_utf16().take(1000).collect();
        let mut r = self.at(r);
        unsafe {
            SelectObject(self.dc, font.0.into());
            SetBkMode(self.dc, TRANSPARENT);
            SetTextColor(self.dc, cr(rgb));
            // Arabic paragraphs are right-aligned, because that is where their lines begin.
            let side = if reading(s) != DT_LEFT { DT_RIGHT | DT_RTLREADING } else if self.flip != 0 { DT_RIGHT } else { DT_LEFT };
            DrawTextW(self.dc, &mut buf, &mut r, side | DT_WORDBREAK | DT_NOPREFIX);
        }
    }

    pub fn para_height(&self, s: &str, w: i32, font: &Font) -> i32 {
        let mut buf: Vec<u16> = s.encode_utf16().take(1000).collect();
        let mut r = rect(0, 0, w, 0);
        unsafe {
            SelectObject(self.dc, font.0.into());
            DrawTextW(self.dc, &mut buf, &mut r, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
        }
        r.bottom
    }

    pub fn text_width(&self, s: &str, font: &Font) -> i32 {
        let mut buf: Vec<u16> = s.encode_utf16().take(200).collect();
        if buf.is_empty() {
            return 0;
        }
        let mut r = RECT::default();
        unsafe {
            SelectObject(self.dc, font.0.into());
            DrawTextW(self.dc, &mut buf, &mut r, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
        }
        r.right
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe { GdipDeleteGraphics(self.g) };
    }
}
