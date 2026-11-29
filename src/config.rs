//! Настройки (config.json), папка данных приложения и лог.

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;

/// Длина кроссфейда, когда его включают в настройках.
pub const CROSSFADE_SECS: u32 = 6;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    /// Токен OAuth в памяти. На диске лежит только зашифрованным (`token_sealed`).
    #[serde(skip)]
    pub token: Option<String>,
    #[serde(skip)]
    pub refresh_token: Option<String>,
    /// Токены под DPAPI или в связке ключей Linux (src/secret.rs).
    #[serde(skip_serializing_if = "Option::is_none")]
    token_sealed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_sealed: Option<String>,
    /// Токен открытым текстом: старый формат или Linux без связки ключей. Как только спрятать есть
    /// куда, при запуске переносится туда.
    #[serde(rename = "token", skip_serializing_if = "Option::is_none")]
    token_plain: Option<String>,
    /// Unix-время, когда токен истечёт.
    pub token_expires: Option<u64>,
    pub volume: f32,
    pub discord_enabled: bool,
    pub discord_app_id: String,
    /// Версия RS, в которой спрятали карточку доната: в следующей она снова видна.
    pub donate_hidden: String,
    /// system / light / dark
    pub theme: String,
    /// 0 превосходное, 1 оптимальное, 2 экономичное
    pub quality: u8,
    pub eq_on: bool,
    pub eq_preset: usize,
    pub eq_preamp: f32,
    pub eq_gains: [f32; 10],
    /// Язык интерфейса Яндекса: ru, en, uz, kk — уходит в Accept-Language.
    pub lang: String,
    pub navbar_collapsed: bool,
    /// smooth — все анимации, lite — без анимаций и с урезанными кэшами.
    pub mode: String,
    /// Куда скачивать треки. Пусто — Музыка\Яндекс Музыка.
    pub download_dir: String,
    /// Скачивать FLAC, если он есть у трека.
    pub download_flac: bool,
    /// Громкость в децибелах, а не квадратом положения ползунка.
    pub log_volume: bool,
    /// Блоки главной и «Книг и подкастов», которые скрыл пользователь.
    pub hidden_blocks: Vec<HiddenBlock>,
    /// Раз в полчаса спрашивать GitHub о новой версии.
    pub check_updates: bool,
    /// «Треки 18+» в меню профиля.
    pub allow_explicit: bool,
    /// Добавлять треки в конец плейлиста, а не в начало.
    pub add_to_end: bool,
    /// Пятно «Моей волны» движется. Выключено: анимация всё время тратит процессор.
    pub wave_motion: bool,
    /// Сколько секунд треки перетекают друг в друга; ноль — без кроссфейда.
    pub crossfade_secs: u32,
    /// Обычное окно при выходе, в пикселях экрана. На Wayland места окна не узнать.
    pub window_pos: Option<[i32; 2]>,
    pub window_size: Option<[u32; 2]>,
    pub window_maximized: bool,
    /// Место мини-плеера при выходе.
    pub mini_pos: Option<[i32; 2]>,
    /// Горячие клавиши, которые поменял пользователь: действие → клавиши по ячейкам, "" — пусто.
    pub hotkeys: std::collections::BTreeMap<String, Vec<String>>,
    /// Город концертов: пусто — как у аккаунта, иначе id города Яндекса («213» — Москва).
    pub concert_city: String,
    /// Устройство вывода. Пусто — как в системе.
    pub output_device: String,
    /// Последние запросы поиска, новые в начале.
    pub search_history: Vec<String>,
    /// Картинка или GIF на заднем плане. Пусто — обычный фон.
    pub wallpaper: String,
    /// Размер текста песни в полноэкранном плеере, доля от обычного (1 — как сейчас).
    pub lyrics_scale: f32,
    /// Показывать значок 18+ рядом с названием. На состав очереди не влияет.
    pub show_explicit: bool,
    /// Версия, для которой уже показали «Что нового». Пусто — ещё не показывали.
    pub notes_seen: String,
    /// Цвет акцента: yellow / blue / coral / mint.
    pub color_accent: String,
    /// Закругление углов: sharp / normal / round.
    pub radius_mode: String,
    /// Показывать кнопку клипа, если у трека есть видео.
    pub show_clips: bool,
    /// Новый дизайн страницы поиска (по умолчанию включен).
    pub search_modern: bool,
    /// Видимость пунктов в левой панели.
    pub nav_show_search: bool,
    pub nav_show_wave: bool,
    pub nav_show_trends: bool,
    pub nav_show_concerts: bool,
    pub nav_show_nonmusic: bool,
    pub nav_show_collection: bool,
}

/// Блок запоминается по id из скелета: он постоянный («recommended_playlists»), а заголовок
/// меняется («Летняя» → «Осенняя»). Заголовок — только чтобы показать список в настройках.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct HiddenBlock {
    pub id: String,
    pub title: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            token: None,
            refresh_token: None,
            token_sealed: None,
            refresh_sealed: None,
            token_plain: None,
            token_expires: None,
            volume: 0.6,
            discord_enabled: true,
            discord_app_id: String::new(),
            donate_hidden: String::new(),
            theme: "system".into(),
            quality: 0,
            eq_on: false,
            eq_preset: 1,
            eq_preamp: 1.0,
            eq_gains: [0.0; 10],
            lang: "ru".into(),
            navbar_collapsed: false,
            mode: "smooth".into(),
            download_dir: String::new(),
            download_flac: false,
            log_volume: false,
            hidden_blocks: Vec::new(),
            check_updates: true,
            allow_explicit: true,
            add_to_end: false,
            wave_motion: false,
            crossfade_secs: 0,
            window_pos: None,
            window_size: None,
            window_maximized: false,
            mini_pos: None,
            hotkeys: Default::default(),
            concert_city: String::new(),
            output_device: String::new(),
            search_history: Vec::new(),
            wallpaper: String::new(),
            lyrics_scale: 1.0,
            show_explicit: true,
            notes_seen: String::new(),
            color_accent: "yellow".into(),
            radius_mode: "normal".into(),
            show_clips: true,
            search_modern: true,
            nav_show_search: true,
            nav_show_wave: true,
            nav_show_trends: true,
            nav_show_concerts: true,
            nav_show_nonmusic: true,
            nav_show_collection: true,
        }
    }
}

/// %APPDATA%\yamusic-rs или ~/.config/yamusic-rs. Папка прежнего названия (yamusic-lite, ещё раньше yawave) переносится
/// молча, вместе с токеном и настройками. Если её держит запущенная старая версия, этот запуск
/// работает со старой папкой, а перенос повторится в следующий раз.
pub fn dir() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let base = crate::sys::config_base();
        let dir = base.join("yamusic-rs");
        if !dir.exists() {
            if let Some(old) = ["yamusic-lite", "yawave"].iter().map(|n| base.join(n)).find(|p| p.exists()) {
                if std::fs::rename(&old, &dir).is_err() {
                    return old;
                }
            }
        }
        dir
    })
    .clone()
}

/// Долговечный файл настроек VD вне AppData приложения: переживает удаление exe.
/// `%USERPROFILE%\Documents\YandexMusic VD\prefs.json`
pub fn durable_prefs_path() -> PathBuf {
    crate::sys::documents_dir().join("YandexMusic VD").join("prefs.json")
}

/// Поля VD, которые дублируем в Documents (без токенов).
#[derive(Serialize, Deserialize, Clone, Default)]
struct DurablePrefs {
    color_accent: String,
    radius_mode: String,
    show_clips: bool,
    search_modern: bool,
    nav_show_search: bool,
    nav_show_wave: bool,
    nav_show_trends: bool,
    nav_show_concerts: bool,
    nav_show_nonmusic: bool,
    nav_show_collection: bool,
    notes_seen: String,
    donate_hidden: String,
    theme: String,
    mode: String,
    wallpaper: String,
    download_dir: String,
    download_flac: bool,
    show_explicit: bool,
}

/// Скачанные шрифты и значки. На Windows лежат рядом с настройками, на Linux — в ~/.cache.
pub fn cache_dir() -> PathBuf {
    #[cfg(windows)]
    return dir();
    #[cfg(not(windows))]
    return crate::sys::cache_base().join("yamusic-rs");
}

impl Config {
    /// Длина кроссфейда.
    pub fn crossfade(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.crossfade_secs.into())
    }

    pub fn load() -> Self {
        let path = dir().join("config.json");
        let from_disk = std::fs::read_to_string(&path).ok();
        let mut c = match &from_disk {
            Some(s) => Self::parse(s).unwrap_or_else(|| {
                // Испорченный файл не затираем молча: копия остаётся рядом.
                let _ = std::fs::copy(&path, dir().join("config.json.bad"));
                let (c, bad) = Self::parse_by_field(s);
                log(format!("config.json не читается целиком, сброшены: {}; копия в config.json.bad", bad.join(", ")));
                c
            }),
            None => Config::default(),
        };
        // Свежая установка (нет AppData) — восстановить VD-настройки из Documents.
        if from_disk.is_none() {
            c.merge_durable();
        }
        c.token = c.token_sealed.as_deref().and_then(crate::secret::open);
        c.refresh_token = c.refresh_sealed.as_deref().and_then(crate::secret::open);
        if c.token.is_none() && c.token_sealed.is_some() {
            log("сохранённый токен не прочитался (другая учётная запись, связка ключей заперта или в ней нет записи?) — нужно войти заново");
        }
        if let Some(plain) = c.token_plain.clone().filter(|t| !t.trim().is_empty()) {
            if c.token.is_none() {
                c.token = Some(plain.trim().to_string());
            }
            // Открытый токен с диска убираем сразу.
            c.save();
        }
        c
    }

    fn parse(s: &str) -> Option<Self> {
        serde_json::from_str(s).ok()
    }

    /// Настройки по одной: одно нечитаемое значение (например, `null` вместо числа после NaN)
    /// сбрасывает только себя, а не весь файл вместе со входом. Второе — имена сброшенных.
    fn parse_by_field(s: &str) -> (Self, Vec<String>) {
        let Ok(serde_json::Value::Object(file)) = serde_json::from_str(s) else { return (Config::default(), vec!["всё".into()]) };
        let Ok(mut merged) = serde_json::to_value(Config::default()) else { return (Config::default(), vec!["всё".into()]) };
        let mut c = Config::default();
        let mut bad = Vec::new();
        for (key, value) in file {
            let mut probe = merged.clone();
            probe[key.as_str()] = value;
            if let Ok(parsed) = serde_json::from_value::<Config>(probe.clone()) {
                merged = probe;
                c = parsed;
            } else {
                bad.push(key);
            }
        }
        (c, bad)
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(dir());
        let mut disk = self.clone();
        // Токен не прочитался (связка ключей заперта) — запись о нём не трогаем, иначе после
        // разблокировки входить придётся заново. Стирают её только forget_token и forget_refresh.
        if let Some(t) = &self.token {
            disk.token_sealed = crate::secret::seal("token", t);
        }
        if let Some(t) = &self.refresh_token {
            disk.refresh_sealed = crate::secret::seal("refresh", t);
        }
        // Спрятать некуда (Linux без связки ключей) — открытым текстом, в файле только для владельца.
        disk.token_plain = if disk.token_sealed.is_none() { self.token.clone() } else { None };
        if let Ok(s) = serde_json::to_string_pretty(&disk) {
            let path = dir().join("config.json");
            let tmp = dir().join("config.json.tmp");
            if write_private(&tmp, s.as_bytes()).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
        self.save_durable();
    }

    fn merge_durable(&mut self) {
        let Ok(s) = std::fs::read_to_string(durable_prefs_path()) else { return };
        let Ok(p) = serde_json::from_str::<DurablePrefs>(&s) else { return };
        if !p.color_accent.is_empty() {
            self.color_accent = p.color_accent;
        }
        if !p.radius_mode.is_empty() {
            self.radius_mode = p.radius_mode;
        }
        self.show_clips = p.show_clips;
        self.search_modern = p.search_modern;
        self.nav_show_search = p.nav_show_search;
        self.nav_show_wave = p.nav_show_wave;
        self.nav_show_trends = p.nav_show_trends;
        self.nav_show_concerts = p.nav_show_concerts;
        self.nav_show_nonmusic = p.nav_show_nonmusic;
        self.nav_show_collection = p.nav_show_collection;
        if !p.notes_seen.is_empty() {
            self.notes_seen = p.notes_seen;
        }
        if !p.donate_hidden.is_empty() {
            self.donate_hidden = p.donate_hidden;
        }
        if !p.theme.is_empty() {
            self.theme = p.theme;
        }
        if !p.mode.is_empty() {
            self.mode = p.mode;
        }
        if !p.wallpaper.is_empty() {
            self.wallpaper = p.wallpaper;
        }
        if !p.download_dir.is_empty() {
            self.download_dir = p.download_dir;
        }
        self.download_flac = p.download_flac;
        self.show_explicit = p.show_explicit;
    }

    fn save_durable(&self) {
        let prefs = DurablePrefs {
            color_accent: self.color_accent.clone(),
            radius_mode: self.radius_mode.clone(),
            show_clips: self.show_clips,
            search_modern: self.search_modern,
            nav_show_search: self.nav_show_search,
            nav_show_wave: self.nav_show_wave,
            nav_show_trends: self.nav_show_trends,
            nav_show_concerts: self.nav_show_concerts,
            nav_show_nonmusic: self.nav_show_nonmusic,
            nav_show_collection: self.nav_show_collection,
            notes_seen: self.notes_seen.clone(),
            donate_hidden: self.donate_hidden.clone(),
            theme: self.theme.clone(),
            mode: self.mode.clone(),
            wallpaper: self.wallpaper.clone(),
            download_dir: self.download_dir.clone(),
            download_flac: self.download_flac,
            show_explicit: self.show_explicit,
        };
        let path = durable_prefs_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(s) = serde_json::to_string_pretty(&prefs) {
            let _ = write_private(&path, s.as_bytes());
        }
    }

    /// Выход или токен отозван: убрать и из памяти, и с диска.
    pub fn forget_token(&mut self) {
        self.token = None;
        self.token_sealed = None;
        crate::secret::forget("token");
    }

    pub fn forget_refresh(&mut self) {
        self.refresh_token = None;
        self.refresh_sealed = None;
        crate::secret::forget("refresh");
    }
}

/// На Linux без связки ключей токен лежит открытым текстом, поэтому файл сразу создаётся
/// только для владельца, а не получает права после записи.
fn write_private(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
        // Права задаются только новому файлу, у оставшегося старого .tmp они бы не поменялись.
        let _ = std::fs::remove_file(path);
    }
    o.open(path)?.write_all(data)
}

/// Ошибка вместе с причинами. reqwest сам пишет только «error sending request», а что
/// случилось на самом деле (DNS, TLS, прокси, таймаут), лежит в source().
pub fn chain(e: &dyn std::error::Error) -> String {
    let mut s = e.to_string();
    let mut src = e.source();
    while let Some(x) = src {
        s.push_str(": ");
        s.push_str(&x.to_string());
        src = x.source();
    }
    s
}

/// Лог в log.txt папки настроек.
pub fn log(msg: impl AsRef<str>) {
    let msg = msg.as_ref();
    #[cfg(debug_assertions)]
    eprintln!("{msg}");
    // Тесты нарочно вызывают ошибки («Лайк не сохранился: offline»): настоящему журналу они не нужны.
    if cfg!(test) {
        return;
    }
    let _ = std::fs::create_dir_all(dir());
    let path = dir().join("log.txt");
    if std::fs::metadata(&path).map(|m| m.len() > 512 * 1024).unwrap_or(false) {
        let _ = std::fs::remove_file(&path);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(f, "[{t}] {msg}");
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}


#[cfg(test)]
#[test]
fn bad_value_resets_only_itself() {
    let s = r#"{"volume": null, "theme": "dark", "crossfade_secs": 6, "eq_gains": [1.0]}"#;
    assert!(Config::parse(s).is_none());
    let (c, mut bad) = Config::parse_by_field(s);
    bad.sort();
    assert_eq!(bad, ["eq_gains", "volume"]);
    assert_eq!(c.theme, "dark");
    assert_eq!(c.crossfade_secs, 6);
    assert_eq!(c.volume, Config::default().volume);
    assert_eq!(c.eq_gains, Config::default().eq_gains);
}
