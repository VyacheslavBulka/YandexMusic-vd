//! Перевод интерфейса словарями официального приложения (ru, en, uz, kk) из app.asar.
//! Словарь — «русская строка → строка на выбранном языке»: русские строки интерфейса
//! совпадают с русским словарём оригинала, так что ключи не нужны.

use crate::assets::Asar;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;

const CHUNKS: &str = "app/_next/static/chunks";

thread_local! {
    static DICT: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
    static LANG: RefCell<String> = RefCell::new("ru".into());
}

/// Строка на текущем языке; если перевода нет — как есть.
/// Свои строки RS, которых нет в словаре официального приложения, берутся из `own`.
pub fn tr(s: &str) -> String {
    if let Some(t) = DICT.with(|d| d.borrow().get(s).cloned()) {
        return t;
    }
    let lang = LANG.with(|l| l.borrow().clone());
    own(&lang, s).map(str::to_string).unwrap_or_else(|| s.to_string())
}

/// Загружает словарь для `lang`. Для ru словарь пустой.
pub fn set_lang(lang: &str) {
    LANG.with(|l| *l.borrow_mut() = lang.to_string());
    let dict = if lang == "ru" { HashMap::new() } else { load(lang).unwrap_or_default() };
    DICT.with(|d| *d.borrow_mut() = dict);
}

/// Перевод строк, которых нет в официальном приложении: en, uz, kk.
fn own(lang: &str, s: &str) -> Option<&'static str> {
    let i = match lang {
        "en" => 0,
        "uz" => 1,
        "kk" => 2,
        _ => return None,
    };
    let row: &[&str; 3] = match s {
        "Плавный" => &["Smooth", "Ravon", "Тегіс"],
        "Лёгкий" => &["Light", "Yengil", "Жеңіл"],
        "Производительность приложения" => &["App performance", "Ilova unumdorligi", "Бағдарлама өнімділігі"],
        "Оптимизация" => &["Optimization", "Optimallashtirish", "Оңтайландыру"],
        "Все анимации: страницы, карточки, плеер и кнопки" => &[
            "All animations: pages, cards, player and buttons",
            "Barcha animatsiyalar: sahifalar, kartalar, pleyer va tugmalar",
            "Барлық анимация: беттер, карточкалар, плеер және түймелер",
        ],
        "Почти без анимаций, меньше памяти" => &[
            "Almost no animations, less memory",
            "Deyarli animatsiyasiz, kamroq xotira",
            "Анимация дерлік жоқ, аз жад",
        ],
        "Все анимации интерфейса" => &["All interface animations", "Barcha animatsiyalar", "Барлық анимация"],
        "Без анимаций, меньше памяти" => &["No animations, less memory", "Animatsiyasiz, kamroq xotira", "Анимациясыз, аз жад"],
        "Режим работы" => &["Performance", "Ish rejimi", "Жұмыс режимі"],
        "Движение волны" => &["Wave motion", "To‘lqin harakati", "Толқын қозғалысы"],
        "Пятно «Моей волны» откликается на музыку. Нагружает процессор" => &[
            "The My Wave blob reacts to the music. Uses more CPU",
            "«Mening to‘lqinim» dog‘i musiqaga javob beradi. Protsessorni yuklaydi",
            "«Менің толқыным» дағы музыкаға жауап береді. Процессорды жүктейді",
        ],
        "Логарифмическая громкость" => &["Logarithmic volume", "Logarifmik ovoz", "Логарифмдік дыбыс"],
        "Громкость меняется ровнее на слух, тихие уровни настраиваются точнее" => &[
            "Volume steps sound more even, quiet levels are finer",
            "Ovoz tekisroq o‘zgaradi, past darajalar aniqroq",
            "Дыбыс біркелкі өзгереді, тыныш деңгей дәлірек",
        ],
        "Статус в Discord" => &["Discord status", "Discord holati", "Discord күйі"],
        "Показывать в профиле Discord, что вы слушаете" => &[
            "Show what you are listening to on your Discord profile",
            "Discord profilida nima tinglayotganingizni ko‘rsatish",
            "Discord профилінде не тыңдап жатқаныңызды көрсету",
        ],
        "Если статус не видят другие, включите «Делиться активностью» в настройках Discord" => &[
            "If others cannot see the status, turn on Activity Status in Discord settings",
            "Boshqalar holatni ko‘rmasa, Discord sozlamalarida «Faollikni ulashish»ni yoqing",
            "Басқалар күйді көрмесе, Discord баптауында «Белсенділікті бөлісу»ді қосыңыз",
        ],
        "Запускать вместе с Windows" => &["Start with Windows", "Windows bilan ishga tushirish", "Windows-пен бірге қосу"],
        "Запускать вместе с системой" => &["Start with the system", "Tizim bilan ishga tushirish", "Жүйемен бірге қосу"],
        "Приложение откроется в трее, без окна" => &[
            "The app opens in the tray, without a window",
            "Ilova oyna siz, trayda ochiladi",
            "Бағдарлама терезесіз, трейде ашылады",
        ],
        "Приложение откроется при входе в систему" => &[
            "The app opens when you sign in",
            "Tizimga kirganda ilova ochiladi",
            "Жүйеге кіргенде бағдарлама ашылады",
        ],
        "Город для концертов" => &["City for concerts", "Konsertlar shahri", "Концерттер қаласы"],
        "Как у аккаунта" => &["Same as account", "Akkaunt bo‘yicha", "Аккаунт бойынша"],
        "Устройство вывода" => &["Output device", "Chiqish qurilmasi", "Шығару құрылғысы"],
        "Как в системе" => &["System default", "Tizimdagi kabi", "Жүйедегідей"],
        "Таймер сна" => &["Sleep timer", "Uyqu taymeri", "Ұйқы таймері"],
        "Выключен" => &["Off", "O‘chiq", "Өшірулі"],
        "В конце трека" => &["End of track", "Trek oxirida", "Трек соңында"],
        "Фон" => &["Background", "Fon", "Фон"],
        "Картинка или GIF за интерфейсом" => &["A picture or GIF behind the interface", "Interfeys ortidagi rasm yoki GIF", "Интерфейс артындағы сурет немесе GIF"],
        "Убрать фон" => &["Remove background", "Fonni olib tashlash", "Фонды алып тастау"],
        "Не выбран" => &["Not set", "Tanlanmagan", "Таңдалмаған"],
        "Недавние запросы" => &["Recent searches", "So‘nggi so‘rovlar", "Соңғы сұраулар"],
        "Цвет акцента" => &["Accent color", "Accent rangi", "Акцент түсі"],
        "Жёлтый" => &["Yellow", "Sariq", "Сары"],
        "Синий" => &["Blue", "Ko‘k", "Көк"],
        "Коралл" => &["Coral", "Marjon", "Коралл"],
        "Мята" => &["Mint", "Yalpiz", "Жалбыз"],
        "Закругление" => &["Corner radius", "Yumaloqlik", "Дөңгелектеу"],
        "Острые углы" => &["Sharp corners", "O‘tkir burchaklar", "Өткір бұрыштар"],
        "Обычные" => &["Normal", "Odatiy", "Қалыпты"],
        "Мягкие" => &["Soft", "Yumshoq", "Жұмсақ"],
        "Загрузить трек" => &["Upload track", "Trek yuklash", "Трек жүктеу"],
        "Трек загружен в плейлист" => &["Track uploaded to the playlist", "Trek pleylistga yuklandi", "Трек плейлистке жүктелді"],
        "Не удалось загрузить трек" => &["Could not upload the track", "Trekni yuklab bo‘lmadi", "Тректі жүктеу мүмкін болмады"],
        "Ваша история" => &["Your history", "Tarixingiz", "Сіздің тарихыңыз"],
        "Недавние запросы и то, что вы открывали" => &[
            "Recent queries and what you opened",
            "So‘nggi so‘rovlar va ochganlaringiz",
            "Соңғы сұраулар және ашқандарыңыз",
        ],
        "Недавно открывали" => &["Recently opened", "Yaqinda ochilganlar", "Жақында ашылғандар"],
        "Тема, акцент и скругление также в меню профиля → Внешний вид" => &[
            "Theme, accent and corners also in profile menu → Appearance",
            "Mavzu, accent va yumaloqlik profil menyusida → Tashqi ko‘rinish",
            "Тақырып, акцент және дөңгелектеу профиль мәзірінде → Сыртқы түрі",
        ],
        "Акцент: жёлтый" => &["Accent: yellow", "Accent: sariq", "Акцент: сары"],
        "Акцент: синий" => &["Accent: blue", "Accent: ko‘k", "Акцент: көк"],
        "Акцент: коралл" => &["Accent: coral", "Accent: marjon", "Акцент: коралл"],
        "Акцент: мята" => &["Accent: mint", "Accent: yalpiz", "Акцент: жалбыз"],
        "Скругление: обычные" => &["Corners: normal", "Yumaloqlik: odatiy", "Дөңгелектеу: қалыпты"],
        "Оригинал SpolzerMod" => &["SpolzerMod original", "SpolzerMod asl", "SpolzerMod түпнұсқа"],
        "Взято из репозитория SpolzerMod/yamusic-rs; изменил vyachdev." => &[
            "Based on SpolzerMod/yamusic-rs; modified by vyachdev.",
            "SpolzerMod/yamusic-rs omboridan olingan; o‘zgartirgan — vyachdev.",
            "SpolzerMod/yamusic-rs репозиторийінен алынған; өзгерткен — vyachdev.",
        ],
        "Доработал vyachdev" => &["Modified by vyachdev", "vyachdev o‘zgartirdi", "vyachdev өзгертті"],
        "Автор и издатель: vyachdev" => &["Author and publisher: vyachdev", "Muallif va nashriyotchi: vyachdev", "Автор және баспагер: vyachdev"],
        "неофициальный клиент" => &["unofficial client", "norasmiy mijoz", "ресми емес клиент"],
        "Клипы к трекам" => &["Track clips", "Treklar kliplari", "Трек клиптері"],
        "Кнопка клипа у песен, у которых есть видео в Яндекс Музыке" => &[
            "Clip button for songs that have a video on Yandex Music",
            "Yandex Music’da videosi bor qo‘shiqlar uchun klip tugmasi",
            "Yandex Music-те бейнесі бар әндерге клип түймесі",
        ],
        "Клип" => &["Clip", "Klip", "Клип"],
        "Скачанное" => &["Downloads", "Yuklab olinganlar", "Жүктелгендер"],
        "Треки с диска без интернета" => &["Tracks on disk, offline", "Internet siz diskdagi treklar", "Интернетсіз дисктегі тректер"],
        "Похожие в очередь" => &["Similar to queue", "O‘xshashlar navbatga", "Ұқсастар кезекке"],
        _ => return None,
    };
    Some(row[i])
}

/// Есть ли откуда взять словари: без официального клиента остаётся только русский.
pub fn available() -> bool {
    Asar::open().is_some()
}

/// Язык интерфейса при первом запуске, как у оригинала (`getLang` → `selectLang`): первый из
/// языков системы (`navigator.languages`, у каждого берётся код без региона), который есть среди
/// языков бренда «yandex» — ru, en, uz, kk; иначе `defaultLang` — ru. Без словарей (`dicts`)
/// переводить нечем, остаётся русский.
pub fn system_lang(preferred: &[String], dicts: bool) -> &'static str {
    if !dicts {
        return "ru";
    }
    preferred
        .iter()
        .filter_map(|tag| {
            let code = tag.split(['-', '_', '.', '@']).next()?.to_ascii_lowercase();
            ["ru", "en", "uz", "kk"].into_iter().find(|l| *l == code)
        })
        .next()
        .unwrap_or("ru")
}

fn load(lang: &str) -> Option<HashMap<String, String>> {
    let mut asar = Asar::open()?;
    let mut ru = None;
    let mut target = None;
    for name in asar.list(CHUNKS) {
        if !name.ends_with(".js") {
            continue;
        }
        let path = format!("{CHUNKS}/{name}");
        let head = asar.read_prefix(&path, 200)?;
        if !String::from_utf8_lossy(&head).contains("JSON.parse('{\"a11y") {
            continue;
        }
        let Some(dict) = asar.read(&path).and_then(|b| parse(&String::from_utf8_lossy(&b))) else { continue };
        match detect(&dict) {
            "ru" => ru = Some(dict),
            l if l == lang => target = Some(dict),
            _ => {}
        }
    }
    let (ru, target) = (ru?, target?);
    let mut out = HashMap::new();
    for (key, text) in ru {
        if let Some(t) = target.get(&key) {
            out.entry(text).or_insert_with(|| t.clone());
        }
    }
    Some(out)
}

/// Язык словаря по буквам: казахские — kk, латиница с oʻ/gʻ — uz, латиница — en, иначе ru.
fn detect(d: &HashMap<String, String>) -> &'static str {
    let sample: String = ["a11y-regions.player", "entity-names.track", "entity-names.top-artists", "entity-names.text"]
        .iter()
        .filter_map(|k| d.get(*k))
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    let all: String = d.values().take(300).cloned().collect();
    if all.chars().any(|c| "қңүұәөғһі".contains(c)) {
        "kk"
    } else if sample.chars().any(|c| c.is_ascii_alphabetic()) {
        if all.contains('ʻ') || all.contains('‘') { "uz" } else { "en" }
    } else {
        "ru"
    }
}

/// `JSON.parse('…')` webpack-чанка → ключ → текст. Сообщения с выбором (числа, пол) пропускаем,
/// аргументы оставляем как `{name}`.
fn parse(js: &str) -> Option<HashMap<String, String>> {
    let a = js.find("JSON.parse('")? + "JSON.parse('".len();
    let b = js.rfind("')")?;
    let v: Value = serde_json::from_str(&unescape_js(js.get(a..b)?)).ok()?;
    let mut out = HashMap::new();
    for (k, parts) in v.as_object()? {
        let Some(parts) = parts.as_array() else { continue };
        let mut s = String::new();
        let mut ok = true;
        for p in parts {
            let value = p.get("value").and_then(|x| x.as_str()).unwrap_or("");
            match p.get("type").and_then(|x| x.as_u64()) {
                Some(0) => s.push_str(value),
                Some(1) => {
                    s.push('{');
                    s.push_str(value);
                    s.push('}');
                }
                _ => ok = false,
            }
        }
        if ok {
            // Неразрывные пробелы — обычными: так они и рисуются у нас (см. group_digits).
            out.insert(k.clone(), s.replace('\u{a0}', " "));
        }
    }
    Some(out)
}

fn unescape_js(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('x') => {
                let h: String = it.by_ref().take(2).collect();
                out.extend(u32::from_str_radix(&h, 16).ok().and_then(char::from_u32));
            }
            Some('u') => {
                let h: String = it.by_ref().take(4).collect();
                out.extend(u32::from_str_radix(&h, 16).ok().and_then(char::from_u32));
            }
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some(o) => out.push(o),
            None => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::system_lang;

    #[test]
    fn system_language_like_original() {
        let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(system_lang(&v(&["en-US", "ru-RU"]), true), "en");
        assert_eq!(system_lang(&v(&["de-DE", "kk-KZ"]), true), "kk");
        assert_eq!(system_lang(&v(&["uz-Latn-UZ"]), true), "uz");
        assert_eq!(system_lang(&v(&["de-DE", "fr-FR"]), true), "ru");
        assert_eq!(system_lang(&v(&["en_US.UTF-8"]), true), "en");
        assert_eq!(system_lang(&v(&[]), true), "ru");
        // Без словарей официального клиента — только русский.
        assert_eq!(system_lang(&v(&["en-US"]), false), "ru");
    }

    #[test]
    fn own_strings_translate_when_official_dict_has_no_key() {
        super::set_lang("en");
        assert_eq!(super::tr("Плавный"), "Smooth");
        assert_eq!(super::tr("Таймер сна"), "Sleep timer");
        super::set_lang("ru");
        assert_eq!(super::tr("Плавный"), "Плавный");
    }
}
