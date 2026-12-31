//! yt-dlp resolution and downloads for the independent LB section of the download sidebar.
use crate::media::{self, Job};
use crate::store;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug)]
pub struct Format {
    pub title: String,
    pub format_id: String,
    pub extension: String,
    pub category: media::Kind,
    pub specs: String,
    pub size: i64,
    pub direct_url: Option<String>,
    pub thumbnail: String,
}

const YTDLP_GITHUB_API_LATEST: &str = "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
fn ytdlp_asset_name() -> &'static str {
    if cfg!(windows) { "yt-dlp.exe" }
    else if cfg!(target_os = "macos") { "yt-dlp_macos" }
    else if cfg!(target_arch = "aarch64") { "yt-dlp_linux_aarch64" }
    else { "yt-dlp_linux" }
}

fn ytdlp_release_url() -> String {
    format!("https://github.com/yt-dlp/yt-dlp/releases/latest/download/{}", ytdlp_asset_name())
}
const FFMPEG_RELEASE_URL: &str = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";

pub const NOT_INSTALLED: &str = "yt-dlp is not installed. Click Fetch to install it.";

pub fn bin_dir() -> PathBuf {
    let bin = store::data_dir_for(None).join("bin");
    let _ = std::fs::create_dir_all(&bin);
    bin
}

fn ytdlp_path() -> PathBuf {
    bin_dir().join(if cfg!(windows) { "yt-dlp.exe" } else { "yt-dlp" })
}

fn ffmpeg_path() -> PathBuf {
    bin_dir().join(if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" })
}

fn find_on_path(name: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default();
    paths.into_iter().map(|dir| dir.join(name)).find(|p| p.is_file())
}

pub fn find_ytdlp() -> Option<PathBuf> {
    let local = ytdlp_path();
    if std::fs::metadata(&local).is_ok_and(|m| m.len() > 1_000_000) {
        return Some(local);
    }
    let name = if cfg!(windows) { "yt-dlp.exe" } else { "yt-dlp" };
    find_on_path(name).filter(|p| std::fs::metadata(p).is_ok_and(|m| m.len() > 1_000_000))
}

pub fn find_ffmpeg() -> Option<PathBuf> {
    let local = ffmpeg_path();
    if std::fs::metadata(&local).is_ok_and(|m| m.len() > 1_000_000) {
        return Some(local);
    }
    let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    find_on_path(name)
}

pub fn is_ytdlp_installed() -> bool {
    find_ytdlp().is_some()
}

pub fn is_ffmpeg_installed() -> bool {
    find_ffmpeg().is_some()
}

pub fn missing_tools_message() -> String {
    let has_yt = is_ytdlp_installed();
    let has_ff = is_ffmpeg_installed();
    let dir = bin_dir().display().to_string();
    let what = match (has_yt, has_ff) {
        (false, false) => "yt-dlp and FFmpeg are",
        (false, true) => "yt-dlp is",
        (true, false) => "FFmpeg is",
        (true, true) => return String::new(),
    };
    format!(
        "{what} not installed.\n\nLB media downloads (YouTube and other social sites) require yt-dlp and FFmpeg.\n\nYou can install them automatically now, or place yt-dlp and ffmpeg manually in:\n{dir}\n\nInstall them now?"
    )
}

fn read_ytdlp_version(path: &Path) -> Option<String> {
    let out = command(path).arg("--version").stdout(Stdio::piped()).stderr(Stdio::null()).output().ok()?;
    if !out.status.success() { return None; }
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!v.is_empty()).then_some(v)
}

fn read_ffmpeg_version(path: &Path) -> Option<String> {
    let out = command(path).arg("-version").stdout(Stdio::piped()).stderr(Stdio::null()).output().ok()?;
    if !out.status.success() { return None; }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().next()?;
    let v = line.split_whitespace().nth(2)?.trim().to_string();
    (!v.is_empty()).then_some(v)
}

fn is_newer_version(current: &str, latest: &str) -> bool {
    let parse = |s: &str| -> Vec<u32> {
        s.trim().trim_start_matches('v').split(['.', '-', '_']).filter_map(|p| p.parse::<u32>().ok()).collect()
    };
    let (c, l) = (parse(current), parse(latest));
    !c.is_empty() && !l.is_empty() && l > c
}

fn fetch_latest_ytdlp_release() -> Result<(String, String), String> {
    let api = crate::web::http("GET", YTDLP_GITHUB_API_LATEST, "Accept: application/vnd.github+json\r\n", &[])?;
    let release: serde_json::Value = serde_json::from_slice(&api).map_err(|e| format!("yt-dlp release data: {e}"))?;
    let tag = release["tag_name"].as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_default();
    let wanted = ytdlp_asset_name();
    let download = release["assets"].as_array()
        .and_then(|assets| assets.iter().find(|a| a["name"].as_str() == Some(wanted)))
        .and_then(|a| a["browser_download_url"].as_str())
        .map(str::to_string)
        .unwrap_or_else(ytdlp_release_url);
    Ok((tag, download))
}

fn install_ytdlp(url: &str) -> Result<PathBuf, String> {
    let local = ytdlp_path();
    let bytes = crate::web::http_max("GET", url, "Accept: application/octet-stream\r\n", &[], 80_000_000)?;
    if bytes.len() < 1_000_000 { return Err("yt-dlp download was incomplete".into()); }
    let temp = local.with_extension("download");
    std::fs::write(&temp, bytes).map_err(|e| format!("Save yt-dlp: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&temp).map_err(|e| format!("Read yt-dlp permissions: {e}"))?.permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&temp, permissions).map_err(|e| format!("Make yt-dlp executable: {e}"))?;
    }
    if local.exists() { let _ = std::fs::remove_file(&local); }
    std::fs::rename(&temp, &local).map_err(|e| format!("Install yt-dlp: {e}"))?;
    Ok(local)
}

#[cfg(windows)]
fn install_ffmpeg() -> Result<PathBuf, String> {
    let dir = bin_dir();
    let tmp_zip = dir.join("ffmpeg-temp.zip");
    let tmp_dir = dir.join("ffmpeg-extracted");
    let _ = std::fs::remove_file(&tmp_zip);
    let _ = std::fs::remove_dir_all(&tmp_dir);
    let bytes = crate::web::http_max("GET", FFMPEG_RELEASE_URL, "Accept: application/octet-stream\r\n", &[], 220_000_000)?;
    if bytes.len() < 1_000_000 { return Err("FFmpeg download was incomplete".into()); }
    std::fs::write(&tmp_zip, bytes).map_err(|e| format!("Save FFmpeg archive: {e}"))?;
    let ps_script = format!(
        r"$ProgressPreference = 'SilentlyContinue'
$zipPath = '{}'
$extractPath = '{}'
$targetPath = '{}'
if (Test-Path $extractPath) {{ Remove-Item -Recurse -Force $extractPath }}
Expand-Archive -Path $zipPath -DestinationPath $extractPath -Force
$ffmpeg = Get-ChildItem -Path $extractPath -Filter 'ffmpeg.exe' -Recurse | Select-Object -First 1
$ffprobe = Get-ChildItem -Path $extractPath -Filter 'ffprobe.exe' -Recurse | Select-Object -First 1
if (-not $ffmpeg) {{ throw 'ffmpeg.exe not found in archive.' }}
Copy-Item -Path $ffmpeg.FullName -Destination $targetPath -Force
if ($ffprobe) {{ Copy-Item -Path $ffprobe.FullName -Destination $targetPath -Force }}
Remove-Item -Path $zipPath -Force
Remove-Item -Recurse -Force $extractPath",
        tmp_zip.to_string_lossy().replace("'", "''"),
        tmp_dir.to_string_lossy().replace("'", "''"),
        dir.to_string_lossy().replace("'", "''")
    );
    let ps_path = dir.join("ffmpeg_setup.ps1");
    std::fs::write(&ps_path, ps_script).map_err(|e| format!("Write FFmpeg setup script: {e}"))?;
    let status = command(Path::new("powershell.exe"))
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&ps_path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("Extract FFmpeg: {e}"))?;
    let _ = std::fs::remove_file(&ps_path);
    if !status.success() { return Err("Failed to extract FFmpeg archive".into()); }
    find_ffmpeg().ok_or_else(|| "FFmpeg executable missing after install".into())
}

#[cfg(not(windows))]
fn install_ffmpeg() -> Result<PathBuf, String> {
    find_ffmpeg().ok_or_else(|| "Please install ffmpeg using your system package manager".into())
}

pub fn install_missing_tools_progress(on_progress: impl Fn(f32, String)) -> Result<String, String> {
    let need_yt = !is_ytdlp_installed();
    let need_ff = !is_ffmpeg_installed();
    let total_steps = (need_yt as u32 + need_ff as u32).max(1) as f32;
    let mut step = 0.0f32;
    let mut done = Vec::new();
    if need_yt {
        on_progress(step / total_steps + 0.05 / total_steps, "Downloading yt-dlp binary…".into());
        let (_, url) = fetch_latest_ytdlp_release().unwrap_or_else(|_| (String::new(), ytdlp_release_url()));
        let path = install_ytdlp(&url)?;
        step += 1.0;
        let ver = read_ytdlp_version(&path).unwrap_or_else(|| "latest".into());
        on_progress(step / total_steps, format!("yt-dlp {ver} installed"));
        done.push(format!("yt-dlp {ver}"));
    }
    if need_ff {
        on_progress(step / total_steps + 0.1 / total_steps, "Downloading FFmpeg archive…".into());
        let path = install_ffmpeg()?;
        step += 1.0;
        let ver = read_ffmpeg_version(&path).unwrap_or_else(|| "latest".into());
        on_progress(step / total_steps, format!("FFmpeg {ver} installed"));
        done.push(format!("FFmpeg {ver}"));
    }
    if done.is_empty() {
        Ok("yt-dlp and FFmpeg are already installed.".into())
    } else {
        Ok(format!("Installed {}", done.join(" & ")))
    }
}

/// Checks installed yt-dlp and FFmpeg in the background, updates silently,
/// and returns a notification message ONLY when an update actually happened.
pub fn check_and_auto_update() -> Option<String> {
    let mut updated = Vec::new();
    if let Some(path) = find_ytdlp() {
        if let Some(current) = read_ytdlp_version(&path) {
            if let Ok((latest, url)) = fetch_latest_ytdlp_release() {
                if !latest.is_empty() && is_newer_version(&current, &latest) {
                    if install_ytdlp(&url).is_ok() {
                        updated.push(format!("yt-dlp updated to {latest}"));
                    }
                }
            }
        }
    }
    if let Some(path) = find_ffmpeg() {
        let local = ffmpeg_path();
        if path == local {
            if let Some(before) = read_ffmpeg_version(&path) {
                let status = command(Path::new("powershell.exe"))
                    .args(["-NoProfile", "-Command", "try { (Invoke-RestMethod -Uri 'https://www.gyan.dev/ffmpeg/builds/release-version').Trim() } catch { '' }"])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .output();
                if let Ok(out) = status {
                    let latest = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !latest.is_empty() && is_newer_version(&before, &latest) {
                        if install_ffmpeg().is_ok() {
                            updated.push(format!("FFmpeg updated to {latest}"));
                        }
                    }
                }
            }
        }
    }
    if updated.is_empty() { None } else { Some(updated.join(" · ")) }
}

fn executable() -> Result<PathBuf, String> {
    find_ytdlp().ok_or_else(|| NOT_INSTALLED.to_string())
}

fn command(path: &Path) -> Command {
    let mut cmd = Command::new(path);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub fn resolve(url: &str) -> Result<Vec<Format>, String> {
    let url = url.trim();
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Open a web page before fetching media formats".into());
    }
    let exe = executable()?;
    let output = command(&exe).args(["--dump-single-json", "--no-warnings", "--no-playlist", "--skip-download", "--socket-timeout", "15", url])
        .stdout(Stdio::piped()).stderr(Stdio::piped()).output().map_err(|e| format!("Start yt-dlp: {e}"))?;
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).map_err(|_| {
        let error = String::from_utf8_lossy(&output.stderr);
        error.lines().rev().find(|line| !line.trim().is_empty()).unwrap_or("No media formats found").to_string()
    })?;
    let title = value["title"].as_str().unwrap_or("Media").to_string();
    let is_gdi_thumb = |u: &str| {
        let path = u.split(['?', '#']).next().unwrap_or(u).to_ascii_lowercase();
        path.ends_with(".jpg") || path.ends_with(".jpeg") || path.ends_with(".png") || path.ends_with(".bmp")
    };
    let yt_jpg = value["id"].as_str().filter(|id| {
        let ext_key = value["extractor_key"].as_str().unwrap_or("").to_ascii_lowercase();
        let ext_name = value["extractor"].as_str().unwrap_or("").to_ascii_lowercase();
        !id.is_empty() && (ext_key.contains("youtube") || ext_name.contains("youtube") || url.contains("youtube.com") || url.contains("youtu.be"))
    }).map(|id| format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"));
    let page_thumb = yt_jpg
        .or_else(|| value["thumbnails"].as_array().and_then(|a| a.iter().rev().filter_map(|t| t["url"].as_str()).find(|u| is_gdi_thumb(u)).map(str::to_string)))
        .or_else(|| value["thumbnail"].as_str().filter(|u| is_gdi_thumb(u)).map(str::to_string))
        .or_else(|| value["thumbnail"].as_str().map(str::to_string))
        .or_else(|| value["thumbnails"].as_array().and_then(|a| a.last()).and_then(|t| t["url"].as_str()).map(str::to_string))
        .unwrap_or_default();
    let duration = value["duration"].as_f64().unwrap_or(0.0);
    let mut formats = Vec::new();
    if let Some(rows) = value["formats"].as_array() {
        for row in rows {
            let id = row["format_id"].as_str().unwrap_or_default();
            let ext = row["ext"].as_str().unwrap_or("mp4");
            if id.is_empty() || ext == "mhtml" || row["url"].as_str().unwrap_or_default().is_empty() { continue; }
            let video = row["vcodec"].as_str().is_some_and(|v| !v.is_empty() && v != "none");
            let audio = row["acodec"].as_str().is_some_and(|v| !v.is_empty() && v != "none");
            let direct = row["url"].as_str().unwrap_or_default();
            let guessed = media::classify_request(direct, true, "", "", "");
            let category = if video { media::Kind::Video } else if audio { media::Kind::Audio }
                else if let Some(item) = guessed.as_ref().filter(|item| matches!(item.kind, media::Kind::Image | media::Kind::File)) { item.kind }
                else { continue };
            let height = row["height"].as_u64().unwrap_or(0);
            let fps = row["fps"].as_u64().unwrap_or(0);
            let note = row["format_note"].as_str().unwrap_or("");
            let mut size = row["filesize"].as_i64().or_else(|| row["filesize_approx"].as_i64()).unwrap_or(0);
            if size <= 0 { size = (row["tbr"].as_f64().unwrap_or(0.0) * 1024.0 / 8.0 * duration) as i64; }
            let specs = if category == media::Kind::Video {
                format!("{}p{}{}", height, if fps > 30 { format!(" {fps}fps") } else { String::new() }, if audio { " · audio" } else { "" })
            } else if row["abr"].as_f64().unwrap_or(0.0) > 0.0 {
                format!("Audio · {} kbps", row["abr"].as_f64().unwrap_or(0.0).round() as u32)
            } else if note.is_empty() { "Audio".into() } else { note.into() };
            let direct_url = matches!(category, media::Kind::Image | media::Kind::File).then(|| direct.to_string());
            let thumbnail = if category == media::Kind::Image { direct.to_string() } else { page_thumb.clone() };
            formats.push(Format { title: title.clone(), format_id: id.into(), extension: ext.into(), category, specs, size, direct_url, thumbnail });
        }
    }
    if formats.is_empty() {
      if let Some(url) = value["url"].as_str() {
        if let Some(item) = media::classify_request(url, true, "", "", "") {
            let thumbnail = if item.kind == media::Kind::Image { url.to_string() } else { page_thumb.clone() };
            formats.push(Format { title: title.clone(), format_id: "direct".into(), extension: item.ext, category: item.kind, specs: "Direct download".into(), size: value["filesize"].as_i64().unwrap_or(0), direct_url: Some(url.into()), thumbnail });
        }
      }
    }
    if let Some(thumbnails) = value["thumbnails"].as_array() {
        for (index, thumb) in thumbnails.iter().enumerate() {
            let Some(url) = thumb["url"].as_str() else { continue };
            let Some(item) = media::classify_request(url, true, "", "", "") else { continue };
            if item.kind != media::Kind::Image { continue; }
            formats.push(Format { title: format!("{} (image {})", title, index + 1), format_id: format!("image-{index}"), extension: item.ext, category: media::Kind::Image, specs: "Thumbnail".into(), size: 0, direct_url: Some(url.into()), thumbnail: url.to_string() });
        }
    }
    let spec_rank = |f: &Format| -> (u32, u32, i64) {
        let low = f.specs.to_ascii_lowercase();
        if low.contains("8k") { return (4320, 60, f.size); }
        if low.contains("4k") { return (2160, 60, f.size); }
        if low.contains("2k") { return (1440, 60, f.size); }
        let mut nums = low.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse::<u32>().ok());
        let first = nums.next().unwrap_or(0);
        let second = if low.contains("fps") { nums.next().unwrap_or(0) } else { 0 };
        (first, second, f.size)
    };
    formats.sort_by(|a, b| match (a.category, b.category) {
        (media::Kind::Video, media::Kind::Video) | (media::Kind::Audio, media::Kind::Audio) => spec_rank(b).cmp(&spec_rank(a)),
        (media::Kind::Video, _) => std::cmp::Ordering::Less,
        (_, media::Kind::Video) => std::cmp::Ordering::Greater,
        (media::Kind::Audio, _) => std::cmp::Ordering::Less,
        (_, media::Kind::Audio) => std::cmp::Ordering::Greater,
        _ => b.size.cmp(&a.size),
    });
    formats.dedup_by(|a, b| a.format_id == b.format_id);
    if formats.is_empty() { Err("No downloadable media formats found".into()) } else { Ok(formats) }
}

fn unique_path(dir: &Path, title: &str, ext: &str) -> PathBuf {
    let stem = media::sanitize_filename(title);
    let stem = if stem.is_empty() { "media" } else { &stem };
    let ext = ext.trim_start_matches('.');
    for n in 0u32.. {
        let name = if n == 0 { format!("{stem}.{ext}") } else { format!("{stem} ({n}).{ext}") };
        let path = dir.join(name);
        if !path.exists() && !PathBuf::from(format!("{}.part", path.display())).exists() { return path; }
    }
    unreachable!()
}

pub fn start(format: Format, url: String, dir: PathBuf) -> Arc<Job> {
    if let Some(direct) = format.direct_url.as_deref() {
        if let Some(item) = media::classify_request(direct, true, &url, "", "") {
            return media::start_download(item, String::new(), &dir.display().to_string());
        }
    }
    let _ = std::fs::create_dir_all(&dir);
    let path = unique_path(&dir, &format.title, &format.extension);
    let template = path.with_extension("%(ext)s");
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let job = Job::external(path.clone(), store::host_of(&url).to_string(), format.size);
    let live = job.clone();
    std::thread::spawn(move || {
        let exe = match executable() {
            Ok(exe) => exe,
            Err(_) => { live.finish_external(Some("yt-dlp is not installed")); return; }
        };
        let find_output = || -> Option<PathBuf> {
            if path.is_file() && std::fs::metadata(&path).is_ok_and(|m| m.len() > 0) {
                return Some(path.clone());
            }
            for ext in ["mp4", "mkv", "webm", "m4a", "mp3", "opus", "ogg", "wav", "flac", "mov"] {
                let c = path.with_extension(ext);
                if c.is_file() && std::fs::metadata(&c).is_ok_and(|m| m.len() > 0) {
                    return Some(c);
                }
            }
            std::fs::read_dir(&dir).ok()?.flatten().map(|e| e.path()).find(|p| {
                p.is_file()
                    && !p.extension().is_some_and(|e| e == "part" || e == "ytdl")
                    && p.file_stem().is_some_and(|s| s.to_string_lossy().starts_with(&stem))
                    && std::fs::metadata(p).is_ok_and(|m| m.len() > 0)
            })
        };
        let part = PathBuf::from(format!("{}.part", path.display()));
        loop {
            if live.canceled.load(Relaxed) {
                let _ = std::fs::remove_file(&part);
                live.finish_external(Some("Canceled"));
                return;
            }
            if live.paused.load(Relaxed) {
                live.state.store(media::PAUSED, Relaxed);
                std::thread::sleep(Duration::from_millis(120));
                continue;
            }
            live.state.store(media::RUN, Relaxed);
            let selector = if format.category == media::Kind::Video { format!("{}+bestaudio/best", format.format_id) } else { format.format_id.clone() };
            let mut cmd = command(&exe);
            if let Some(ff) = find_ffmpeg().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
                cmd.arg("--ffmpeg-location").arg(ff);
            }
            cmd.args(["--newline", "--no-playlist", "--continue", "--windows-filenames", "--retries", "10", "--socket-timeout", "20"]);
            if format.category == media::Kind::Video {
                cmd.args(["--merge-output-format", "mp4"]);
            }
            let mut child = match cmd.args(["-f", &selector, "-o"]).arg(&template).arg(&url)
                .stdout(Stdio::null()).stderr(Stdio::null()).spawn() {
                    Ok(child) => child,
                    Err(_) => { live.finish_external(Some("yt-dlp failed to start")); return; }
                };
            loop {
                if live.canceled.load(Relaxed) {
                    let _ = child.kill(); let _ = child.wait();
                    let _ = std::fs::remove_file(&part);
                    live.finish_external(Some("Canceled")); return;
                }
                if live.paused.load(Relaxed) {
                    let _ = child.kill(); let _ = child.wait();
                    live.state.store(media::PAUSED, Relaxed);
                    break;
                }
                let bytes = find_output().and_then(|p| std::fs::metadata(&p).ok()).map(|m| m.len() as i64)
                    .or_else(|| std::fs::metadata(&part).ok().map(|m| m.len() as i64))
                    .unwrap_or(0);
                if bytes > 0 {
                    live.got.store(bytes, Relaxed);
                }
                if let Ok(Some(status)) = child.try_wait() {
                    if status.success() {
                        if let Some(real) = find_output() {
                            let sz = std::fs::metadata(&real).map_or(bytes, |m| m.len() as i64);
                            live.set_path(real);
                            live.got.store(sz, Relaxed);
                            live.total.store(sz, Relaxed);
                            live.finish_external(None);
                        } else {
                            live.finish_external(Some("Downloaded file not found"));
                        }
                    } else {
                        live.finish_external(Some("yt-dlp download failed"));
                    }
                    return;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    });
    job
}
