use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

use anyhow::Result;
use directories::{ProjectDirs, UserDirs};
use ratatui::style::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Root directory scanned for music. Defaults to ~/Music.
    #[serde(default = "default_music_dir")]
    pub music_dir: PathBuf,
    /// Color theme. Missing/old config files fall back to the defaults.
    #[serde(default)]
    pub theme: ThemeConfig,
    /// Persisted browser column widths.
    #[serde(default)]
    pub layout: LayoutConfig,
    /// Playback options.
    #[serde(default)]
    pub playback: PlaybackConfig,
    /// UI options.
    #[serde(default)]
    pub ui: UiConfig,
    /// Streaming tab (Spotify export + linked playlists).
    #[serde(default)]
    pub spotify: SpotifyConfig,
    /// Browser (music discovery) tab.
    #[serde(default)]
    pub browser: BrowserConfig,
    #[serde(default)]
    pub radio: RadioConfig,
    #[serde(default)]
    pub podcasts: PodcastConfig,
    #[serde(default)]
    pub sync: SyncConfig,
    /// Shortcut overrides: action name → keys (see `keys::ACTIONS`).
    #[serde(default)]
    pub keys: std::collections::HashMap<String, Vec<String>>,
}

/// Browser tab options.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

/// Radio tab options.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadioConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for RadioConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

/// Podcasts tab options.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PodcastConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Playback speed for episodes (pitch is kept).
    #[serde(default = "default_speed")]
    pub speed: f32,
}

fn default_speed() -> f32 {
    1.0
}

impl Default for PodcastConfig {
    fn default() -> Self {
        Self { enabled: true, speed: 1.0 }
    }
}

/// Resume sync through a `music-tui serve` server. Off while `server` is empty.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncConfig {
    /// e.g. "http://192.168.1.50:7700".
    #[serde(default)]
    pub server: String,
    /// From `music-tui serve add-user <name>` on the server.
    #[serde(default)]
    pub key: String,
    /// How this machine is named to the others (default: its hostname).
    #[serde(default)]
    pub device: String,
}

impl SyncConfig {
    pub fn enabled(&self) -> bool {
        !self.server.is_empty() && !self.key.is_empty()
    }
}

/// Spotify tab options. The tab reads a CSV export of the user's Spotify
/// library (no account login) and plays each track via a YouTube lookup.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpotifyConfig {
    /// Show the Spotify tab.
    #[serde(default)]
    pub enabled: bool,
    /// The export to read: one CSV file, or a directory of CSVs (e.g. an
    /// unzipped Exportify "Export All").
    #[serde(default = "default_spotify_csv")]
    pub csv: PathBuf,
    /// Spotify playlist links (e.g. Discover Weekly, Release Radar) re-read
    /// anonymously from their public embed pages on every launch.
    #[serde(default)]
    pub links: Vec<String>,
}

fn default_spotify_csv() -> PathBuf {
    default_music_dir().join("spotify-export")
}

impl Default for SpotifyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            csv: default_spotify_csv(),
            links: Vec::new(),
        }
    }
}

/// UI options.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    /// Render transport icons at 2x using the kitty text-sizing protocol
    /// (kitty ≥0.40). Set false on terminals without it.
    #[serde(default = "default_true")]
    pub big_transport_icons: bool,
    /// Pre-cache cover-art thumbnails for the whole library in the background.
    #[serde(default)]
    pub cache_all_art: bool,
    /// Sort artists that start with "The" by the remainder, e.g. "The Doors"
    /// sorts and displays as "Doors, The".
    #[serde(default = "default_true")]
    pub sort_articles: bool,
    /// Show a small cover thumbnail next to every album in the Albums column.
    #[serde(default = "default_true")]
    pub show_album_thumbnails: bool,
    /// Show the Local Playlists tab.
    #[serde(default = "default_true")]
    pub show_playlists_tab: bool,
    /// One search shared by every tab (otherwise each tab keeps its own).
    #[serde(default)]
    pub shared_search: bool,
    /// Show the queue under the songs (Local, Spotify and Explore tabs).
    #[serde(default = "default_true")]
    pub show_queue: bool,
    /// Vim movement keys (h/j/k/l, J/K) on top of the arrow keys.
    #[serde(default)]
    pub vim_keys: bool,
    /// Keep the row of shortcut hints above the player visible.
    #[serde(default)]
    pub show_hints: bool,
}

fn default_true() -> bool {
    true
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            big_transport_icons: default_true(),
            cache_all_art: false,
            sort_articles: true,
            show_album_thumbnails: default_true(),
            show_playlists_tab: default_true(),
            shared_search: false,
            show_queue: true,
            vim_keys: false,
            show_hints: false,
        }
    }
}

/// Playback options.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaybackConfig {
    /// Gapless playback: crossfade duration in seconds between tracks (0 = off).
    /// Accepts the old `crossfade_secs` name for backwards compatibility.
    #[serde(default = "default_gapless", alias = "crossfade_secs")]
    pub gapless_fade_secs: f64,
    /// When the queue is about to run out, append a song radio built from
    /// the playing track.
    #[serde(default)]
    pub keep_going: bool,
    /// Keep streamed songs on disk after playing them. Off, each is deleted
    /// once it's neither playing nor next.
    #[serde(default = "default_true")]
    pub cache_songs: bool,
}

fn default_gapless() -> f64 {
    3.0
}

impl Default for PlaybackConfig {
    fn default() -> Self {
        Self {
            gapless_fade_secs: default_gapless(),
            keep_going: false,
            cache_songs: true,
        }
    }
}

/// Persisted layout state (remembered across runs).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutConfig {
    /// Width percentages for the three browser columns; should sum to ~100.
    #[serde(default = "default_columns")]
    pub columns: Vec<u16>,
    /// Height percentage of the queue panel within the third column.
    #[serde(default = "default_queue_pct")]
    pub queue_pct: u16,
    /// Width percentage of the list pane in the Spotify tab.
    #[serde(default = "default_spotify_pct")]
    pub spotify_pct: u16,
}

fn default_spotify_pct() -> u16 {
    26
}

fn default_columns() -> Vec<u16> {
    vec![25, 30, 45]
}

fn default_queue_pct() -> u16 {
    28
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            columns: default_columns(),
            queue_pct: default_queue_pct(),
            spotify_pct: default_spotify_pct(),
        }
    }
}

impl Config {
    /// Gapless crossfade duration clamped to a sane range.
    pub fn crossfade_secs(&self) -> f32 {
        self.playback.gapless_fade_secs.clamp(0.0, 12.0) as f32
    }

    /// Column widths as a validated, renormalized `[left, middle, right]` that
    /// always sums to 100 and keeps every column at a usable minimum.
    pub fn validated_columns(&self) -> [u16; 3] {
        let c = &self.layout.columns;
        let mut a = if c.len() == 3 {
            [c[0], c[1], c[2]]
        } else {
            [25, 30, 45]
        };
        for v in &mut a {
            *v = (*v).clamp(10, 80);
        }
        let sum: u32 = a.iter().map(|x| *x as u32).sum();
        for v in &mut a {
            *v = ((*v as u32 * 100) / sum) as u16;
        }
        let s: u16 = a.iter().sum();
        a[2] = a[2].saturating_add(100u16.saturating_sub(s));
        a
    }

    /// Queue panel height percentage, clamped to a usable range.
    pub fn validated_queue_pct(&self) -> u16 {
        self.layout.queue_pct.clamp(10, 60)
    }
}

/// Documented `[theme]` block appended to configs that predate theming, and
/// included when a fresh config file is created.
const THEME_TEMPLATE: &str = "\n[theme]\n\
# Colors accept a name (\"cyan\", \"lightmagenta\"), hex (\"#ff8800\"),\n\
# or a 256-color index (\"39\"). Restart music-tui to apply changes.\n\
accent = \"cyan\"         # highlights, focused borders, progress & volume\n\
selection_fg = \"black\"  # text drawn on the accent background\n\
border = \"darkgray\"     # unfocused panel borders\n\
dim = \"darkgray\"        # years, track numbers, hints\n\
muted = \"gray\"          # artist subtext, status line\n\
\n[playback]\n\
# Gapless playback: crossfade seconds between tracks (0 = hard cut).\n\
gapless_fade_secs = 3.0\n\
# Keep streamed songs on disk after playing them.\n\
cache_songs = true\n\
\n[ui]\n\
# Render transport icons at 2x (needs kitty >= 0.40).\n\
big_transport_icons = true\n\
# Pre-cache all cover-art thumbnails in the background.\n\
cache_all_art = false\n\
# Display \"The Doors\" as \"Doors, The\" and sort accordingly.\n\
sort_articles = true\n\
# Show a small cover thumbnail next to every album in the Albums column.\n\
show_album_thumbnails = true\n";

impl Default for Config {
    fn default() -> Self {
        Self {
            music_dir: default_music_dir(),
            theme: ThemeConfig::default(),
            layout: LayoutConfig::default(),
            playback: PlaybackConfig::default(),
            ui: UiConfig::default(),
            spotify: SpotifyConfig::default(),
            browser: BrowserConfig::default(),
            radio: RadioConfig::default(),
            podcasts: PodcastConfig::default(),
            sync: SyncConfig::default(),
            keys: Default::default(),
        }
    }
}

/// Colors as written in config.toml. Each value accepts a named color
/// ("cyan", "lightmagenta"), a hex string ("#ff8800"), or an indexed color
/// number ("39"). Invalid values fall back to the corresponding default.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    #[serde(default = "d_accent")]
    pub accent: String,
    #[serde(default = "d_selection_fg")]
    pub selection_fg: String,
    #[serde(default = "d_border")]
    pub border: String,
    #[serde(default = "d_dim")]
    pub dim: String,
    #[serde(default = "d_muted")]
    pub muted: String,
    /// The right-click menu's background and highlight.
    #[serde(default = "d_menu_bg")]
    pub menu_bg: String,
    #[serde(default = "d_menu_highlight")]
    pub menu_highlight: String,
}

fn d_menu_bg() -> String {
    "#2e3440".into()
}
fn d_menu_highlight() -> String {
    "#81a1c1".into()
}
fn d_accent() -> String {
    "cyan".into()
}
fn d_selection_fg() -> String {
    "black".into()
}
fn d_border() -> String {
    "darkgray".into()
}
fn d_dim() -> String {
    "darkgray".into()
}
fn d_muted() -> String {
    "gray".into()
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            accent: d_accent(),
            selection_fg: d_selection_fg(),
            border: d_border(),
            dim: d_dim(),
            muted: d_muted(),
            menu_bg: d_menu_bg(),
            menu_highlight: d_menu_highlight(),
        }
    }
}

/// Resolved theme with parsed `ratatui` colors, cheap to copy each frame.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub accent: Color,
    pub selection_fg: Color,
    pub border: Color,
    pub dim: Color,
    pub muted: Color,
    pub menu_bg: Color,
    pub menu_highlight: Color,
}

impl ThemeConfig {
    pub fn resolve(&self) -> Theme {
        Theme {
            accent: parse_color(&self.accent, Color::Cyan),
            selection_fg: parse_color(&self.selection_fg, Color::Black),
            border: parse_color(&self.border, Color::DarkGray),
            dim: parse_color(&self.dim, Color::DarkGray),
            muted: parse_color(&self.muted, Color::Gray),
            menu_bg: parse_color(&self.menu_bg, Color::Rgb(46, 52, 64)),
            menu_highlight: parse_color(&self.menu_highlight, Color::Rgb(129, 161, 193)),
        }
    }
}

fn parse_color(s: &str, fallback: Color) -> Color {
    Color::from_str(s.trim()).unwrap_or(fallback)
}

fn default_music_dir() -> PathBuf {
    UserDirs::new()
        .and_then(|u| u.audio_dir().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| {
            UserDirs::new()
                .map(|u| u.home_dir().join("Music"))
                .unwrap_or_else(|| PathBuf::from("Music"))
        })
}

fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("", "", "music-tui")
}

/// Path to the SQLite library index, e.g. ~/.local/share/music-tui/library.db.
pub fn db_path() -> PathBuf {
    project_dirs()
        .map(|d| d.data_dir().join("library.db"))
        .unwrap_or_else(|| PathBuf::from("music-tui-library.db"))
}

/// The sync server's database, e.g. ~/.local/share/music-tui/sync.db.
pub fn sync_db_path() -> PathBuf {
    project_dirs()
        .map(|d| d.data_dir().join("sync.db"))
        .unwrap_or_else(|| PathBuf::from("music-tui-sync.db"))
}

/// Path to the saved playlists file, e.g. ~/.local/share/music-tui/playlists.toml.
pub fn playlists_path() -> PathBuf {
    project_dirs()
        .map(|d| d.data_dir().join("playlists.toml"))
        .unwrap_or_else(|| PathBuf::from("music-tui-playlists.toml"))
}

/// The Streaming tab's library (imported lists plus likes and additions),
/// e.g. ~/.local/share/music-tui/streaming.toml.
pub fn streaming_store_path() -> PathBuf {
    project_dirs()
        .map(|d| d.data_dir().join("streaming.toml"))
        .unwrap_or_else(|| PathBuf::from("music-tui-streaming.toml"))
}

/// Favorite radio stations, e.g. ~/.local/share/music-tui/radio.toml.
pub fn radio_store_path() -> PathBuf {
    project_dirs()
        .map(|d| d.data_dir().join("radio.toml"))
        .unwrap_or_else(|| PathBuf::from("music-tui-radio.toml"))
}

/// Podcast subscriptions, episode progress and played marks, e.g.
/// ~/.local/share/music-tui/podcasts.toml.
pub fn podcast_store_path() -> PathBuf {
    project_dirs()
        .map(|d| d.data_dir().join("podcasts.toml"))
        .unwrap_or_else(|| PathBuf::from("music-tui-podcasts.toml"))
}

/// Saved playback/UI state for resuming where the last run left off, e.g.
/// ~/.local/share/music-tui/session.toml.
pub fn session_path() -> PathBuf {
    project_dirs()
        .map(|d| d.data_dir().join("session.toml"))
        .unwrap_or_else(|| PathBuf::from("music-tui-session.toml"))
}

/// Which YouTube video each Spotify track was matched to, and which ones the
/// user rejected, e.g. ~/.local/share/music-tui/spotify_matches.toml.
pub fn spotify_matches_path() -> PathBuf {
    project_dirs()
        .map(|d| d.data_dir().join("spotify_matches.toml"))
        .unwrap_or_else(|| PathBuf::from("music-tui-spotify-matches.toml"))
}

/// Directory for cached cover-art thumbnails, e.g. ~/.cache/music-tui/covers.
pub fn art_cache_dir() -> PathBuf {
    project_dirs()
        .map(|d| d.cache_dir().join("covers"))
        .unwrap_or_else(|| PathBuf::from("music-tui-art-cache"))
}

/// Cache root for the Spotify tab (fetched audio and covers), e.g.
/// ~/.cache/music-tui/spotify.
/// Where stderr goes while the TUI is up, e.g. ~/.cache/music-tui/stderr.log.
pub fn stderr_log_path() -> PathBuf {
    project_dirs()
        .map(|d| d.cache_dir().join("stderr.log"))
        .unwrap_or_else(|| PathBuf::from("music-tui-stderr.log"))
}

pub fn spotify_cache_dir() -> PathBuf {
    project_dirs()
        .map(|d| d.cache_dir().join("spotify"))
        .unwrap_or_else(|| PathBuf::from("music-tui-spotify-cache"))
}

/// Pre-0.1.3 per-track PNG thumbnail directory, deleted on startup.
pub fn legacy_art_cache_dir() -> Option<PathBuf> {
    project_dirs().map(|d| d.cache_dir().join("art"))
}

pub fn config_path() -> PathBuf {
    project_dirs()
        .map(|d| d.config_dir().join("config.toml"))
        .unwrap_or_else(|| PathBuf::from("music-tui-config.toml"))
}

impl Config {
    pub fn load() -> Self {
        let path = config_path();
        match fs::read_to_string(&path) {
            Ok(s) => {
                let cfg: Config = toml::from_str(&s).unwrap_or_default();
                // Existing config from before themes: append a documented
                // [theme] section without disturbing the user's content/comments.
                if !s.contains("[theme]") {
                    let mut s = s;
                    if !s.ends_with('\n') {
                        s.push('\n');
                    }
                    s.push_str(THEME_TEMPLATE);
                    let _ = fs::write(&path, s);
                }
                cfg
            }
            Err(_) => {
                // First run: write a documented default config so the user has a
                // [theme] section to edit.
                let cfg = Config::default();
                let escaped = cfg
                    .music_dir
                    .to_string_lossy()
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"");
                let body = format!("music_dir = \"{escaped}\"\n{THEME_TEMPLATE}");
                let _ = ensure_parent(&path);
                let _ = fs::write(&path, body);
                cfg
            }
        }
    }

    /// Write the config back, preserving the user's comments and any keys we
    /// don't manage (via `toml_edit` read-modify-write).
    pub fn save(&self) -> Result<()> {
        let path = config_path();
        ensure_parent(&path)?;
        let existing = fs::read_to_string(&path).unwrap_or_default();
        fs::write(&path, self.render_toml(&existing))?;
        Ok(())
    }

    /// Pure read-modify-write of a config document: updates the keys we manage
    /// while leaving comments and unrelated keys intact. A key is only rewritten
    /// when its value actually changed, so inline comments survive.
    fn render_toml(&self, existing: &str) -> String {
        let mut doc = existing
            .parse::<toml_edit::DocumentMut>()
            .unwrap_or_default();

        set_str(doc.as_table_mut(), "music_dir", &self.music_dir.to_string_lossy());

        if let Some(theme) = doc["theme"].or_insert(toml_edit::table()).as_table_mut() {
            set_str(theme, "accent", &self.theme.accent);
            set_str(theme, "selection_fg", &self.theme.selection_fg);
            set_str(theme, "border", &self.theme.border);
            set_str(theme, "dim", &self.theme.dim);
            set_str(theme, "muted", &self.theme.muted);
        }

        let want: Vec<i64> = self.layout.columns.iter().map(|c| *c as i64).collect();
        if let Some(layout) = doc["layout"].or_insert(toml_edit::table()).as_table_mut() {
            let current: Option<Vec<i64>> = layout
                .get("columns")
                .and_then(|i| i.as_array())
                .map(|a| a.iter().filter_map(|v| v.as_integer()).collect());
            if current.as_deref() != Some(want.as_slice()) {
                let mut arr = toml_edit::Array::new();
                for c in &want {
                    arr.push(*c);
                }
                layout["columns"] = toml_edit::value(arr);
            }
            if layout.get("queue_pct").and_then(|i| i.as_integer())
                != Some(self.layout.queue_pct as i64)
            {
                layout["queue_pct"] = toml_edit::value(self.layout.queue_pct as i64);
            }
            if layout.get("spotify_pct").and_then(|i| i.as_integer())
                != Some(self.layout.spotify_pct as i64)
            {
                layout["spotify_pct"] = toml_edit::value(self.layout.spotify_pct as i64);
            }
        }

        if let Some(playback) = doc["playback"].or_insert(toml_edit::table()).as_table_mut() {
            if playback.get("gapless_fade_secs").and_then(|i| i.as_float())
                != Some(self.playback.gapless_fade_secs)
            {
                playback["gapless_fade_secs"] = toml_edit::value(self.playback.gapless_fade_secs);
            }
            if playback.get("keep_going").and_then(|i| i.as_bool()) != Some(self.playback.keep_going) {
                playback["keep_going"] = toml_edit::value(self.playback.keep_going);
            }
            if playback.get("cache_songs").and_then(|i| i.as_bool()) != Some(self.playback.cache_songs) {
                playback["cache_songs"] = toml_edit::value(self.playback.cache_songs);
            }
            playback.remove("crossfade_secs"); // migrate the old key name
        }

        if let Some(ui) = doc["ui"].or_insert(toml_edit::table()).as_table_mut() {
            if ui.get("big_transport_icons").and_then(|i| i.as_bool())
                != Some(self.ui.big_transport_icons)
            {
                ui["big_transport_icons"] = toml_edit::value(self.ui.big_transport_icons);
            }
            if ui.get("cache_all_art").and_then(|i| i.as_bool()) != Some(self.ui.cache_all_art) {
                ui["cache_all_art"] = toml_edit::value(self.ui.cache_all_art);
            }
            if ui.get("sort_articles").and_then(|i| i.as_bool()) != Some(self.ui.sort_articles) {
                ui["sort_articles"] = toml_edit::value(self.ui.sort_articles);
            }
            if ui.get("show_album_thumbnails").and_then(|i| i.as_bool())
                != Some(self.ui.show_album_thumbnails)
            {
                ui["show_album_thumbnails"] = toml_edit::value(self.ui.show_album_thumbnails);
            }
            if ui.get("show_queue").and_then(|i| i.as_bool()) != Some(self.ui.show_queue) {
                ui["show_queue"] = toml_edit::value(self.ui.show_queue);
            }
            if ui.get("vim_keys").and_then(|i| i.as_bool()) != Some(self.ui.vim_keys) {
                ui["vim_keys"] = toml_edit::value(self.ui.vim_keys);
            }
            if ui.get("show_hints").and_then(|i| i.as_bool()) != Some(self.ui.show_hints) {
                ui["show_hints"] = toml_edit::value(self.ui.show_hints);
            }
            if ui.get("shared_search").and_then(|i| i.as_bool()) != Some(self.ui.shared_search) {
                ui["shared_search"] = toml_edit::value(self.ui.shared_search);
            }
            if ui.get("show_playlists_tab").and_then(|i| i.as_bool()) != Some(self.ui.show_playlists_tab) {
                ui["show_playlists_tab"] = toml_edit::value(self.ui.show_playlists_tab);
            }
        }

        if let Some(sp) = doc["spotify"].or_insert(toml_edit::table()).as_table_mut() {
            if sp.get("enabled").and_then(|i| i.as_bool()) != Some(self.spotify.enabled) {
                sp["enabled"] = toml_edit::value(self.spotify.enabled);
            }
            set_str(sp, "csv", &self.spotify.csv.to_string_lossy());
            let current: Option<Vec<&str>> = sp
                .get("links")
                .and_then(|i| i.as_array())
                .map(|a| a.iter().filter_map(|v| v.as_str()).collect());
            let want: Vec<&str> = self.spotify.links.iter().map(String::as_str).collect();
            if current.as_deref() != Some(want.as_slice()) {
                sp["links"] = toml_edit::value(want.into_iter().collect::<toml_edit::Array>());
            }
        }

        if let Some(br) = doc["browser"].or_insert(toml_edit::table()).as_table_mut()
            && br.get("enabled").and_then(|i| i.as_bool()) != Some(self.browser.enabled)
        {
            br["enabled"] = toml_edit::value(self.browser.enabled);
        }
        if let Some(r) = doc["radio"].or_insert(toml_edit::table()).as_table_mut()
            && r.get("enabled").and_then(|i| i.as_bool()) != Some(self.radio.enabled)
        {
            r["enabled"] = toml_edit::value(self.radio.enabled);
        }
        if let Some(p) = doc["podcasts"].or_insert(toml_edit::table()).as_table_mut() {
            if p.get("enabled").and_then(|i| i.as_bool()) != Some(self.podcasts.enabled) {
                p["enabled"] = toml_edit::value(self.podcasts.enabled);
            }
            let speed = (self.podcasts.speed as f64 * 100.0).round() / 100.0;
            if p.get("speed").and_then(|i| i.as_float()) != Some(speed) {
                p["speed"] = toml_edit::value(speed);
            }
        }

        doc.to_string()
    }
}

/// Set a string key only if it differs, so existing inline comments are kept.
fn set_str(tbl: &mut toml_edit::Table, key: &str, val: &str) {
    if tbl.get(key).and_then(|i| i.as_str()) != Some(val) {
        tbl[key] = toml_edit::value(val);
    }
}

/// Ensure the parent directory of a path exists.
pub fn ensure_parent(path: &std::path::Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_default_file_parses() {
        let body = format!("music_dir = \"/home/u/Music\"\n{THEME_TEMPLATE}");
        let cfg: Config = toml::from_str(&body).expect("default config template must be valid TOML");
        assert_eq!(cfg.music_dir, PathBuf::from("/home/u/Music"));
        assert_eq!(cfg.theme.accent, "cyan");
        // Named, hex, and indexed colors all resolve without panicking.
        assert_eq!(cfg.theme.resolve().accent, Color::Cyan);
    }

    #[test]
    fn old_config_without_theme_uses_defaults() {
        let cfg: Config = toml::from_str("music_dir = \"/x\"").unwrap();
        assert_eq!(cfg.theme.muted, "gray");
    }

    #[test]
    fn hex_and_indexed_colors_parse() {
        assert_eq!(parse_color("#ff8800", Color::Cyan), Color::Rgb(0xff, 0x88, 0x00));
        assert_eq!(parse_color("39", Color::Cyan), Color::Indexed(39));
        assert_eq!(parse_color("not-a-color", Color::Magenta), Color::Magenta);
    }

    #[test]
    fn save_preserves_comments_and_updates_keys() {
        let existing = "\
# my notes
music_dir = \"/old/path\"

[theme]
accent = \"cyan\"  # I like cyan
";
        // Real saves are triggered by dir/layout edits; theme keys are loaded
        // unchanged, so their inline comments must survive a save.
        let mut cfg = Config::default();
        cfg.music_dir = PathBuf::from("/new/path");
        cfg.theme.accent = "cyan".into(); // unchanged
        cfg.layout.columns = vec![20, 30, 50];

        let out = cfg.render_toml(existing);
        assert!(out.contains("# my notes"), "top comment preserved");
        assert!(out.contains("# I like cyan"), "unchanged key keeps its comment");
        assert!(out.contains("/new/path"), "music_dir updated");
        assert!(out.contains("[layout]") && out.contains("20"), "layout written");

        // And it round-trips back into a Config.
        let reparsed: Config = toml::from_str(&out).unwrap();
        assert_eq!(reparsed.validated_columns(), [20, 30, 50]);
    }

    #[test]
    fn validated_columns_renormalizes_garbage() {
        let mut cfg = Config::default();
        cfg.layout.columns = vec![999]; // wrong length -> defaults
        assert_eq!(cfg.validated_columns().iter().sum::<u16>(), 100);
        cfg.layout.columns = vec![50, 50, 50]; // sums >100 -> renormalized
        assert_eq!(cfg.validated_columns().iter().sum::<u16>(), 100);
    }
}
