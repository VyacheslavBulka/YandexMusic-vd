//! Значок в области уведомлений, как у оригинала: клик сворачивает и разворачивает окно,
//! правый клик — меню с управлением плеером.

use crate::sys::wide;
use std::cell::RefCell;
use std::rc::Rc;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const CLASS: &str = "yamusic_rs_tray";
const WM_TRAY: u32 = WM_APP + 1;
/// Второй запуск просит уже работающий экземпляр показать окно.
const WM_WAKE: u32 = WM_APP + 2;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Toggle,
    Show,
    PlayPause,
    Prev,
    Next,
    Updates,
    Terms,
    Recommendations,
    Support,
    Quit,
}

/// Что показать в меню: окно свёрнуто или спрятано, играет ли трек, есть ли соседние.
pub struct MenuState {
    pub minimized: bool,
    pub playing: bool,
    pub can_prev: bool,
    pub can_next: bool,
}

struct Tray {
    hwnd: HWND,
    icon: HICON,
    /// Текст подсказки. Пустая строка ещё не ставилась: при первом `set_tip` уйдёт в значок.
    tip: String,
    taskbar_created: u32,
    on_event: Rc<dyn Fn(Event)>,
    state: Box<dyn Fn() -> MenuState>,
}

/// Подсказка трея не длиннее 127 символов UTF-16: столько влезает в `szTip` без завершающего нуля.
fn clip_tip(text: &str) -> String {
    let mut n = 0;
    let mut end = text.len();
    for (i, c) in text.char_indices() {
        let w = c.len_utf16();
        if n + w > 127 {
            end = i;
            break;
        }
        n += w;
    }
    text[..end].to_string()
}

thread_local! {
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

fn load_icon() -> HICON {
    crate::sys::app_icon(unsafe { GetSystemMetrics(SM_CXSMICON) })
}

fn notify_data(hwnd: HWND, icon: HICON, tip: &str) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY;
    nid.hIcon = icon;
    let tip = wide(tip);
    for (d, s) in nid.szTip.iter_mut().zip(tip.iter().take(127)) {
        *d = *s;
    }
    nid
}

fn add_icon(hwnd: HWND, icon: HICON, tip: &str) {
    let nid = notify_data(hwnd, icon, tip);
    unsafe {
        Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

/// Подсказка значка: название приложения или «трек — исполнители». Повтор той же строки ничего не шлёт.
pub fn set_tip(text: &str) {
    let text = clip_tip(text);
    let Some((hwnd, icon)) = TRAY.with(|t| {
        let mut slot = t.borrow_mut();
        let tray = slot.as_mut()?;
        if tray.tip == text {
            return None;
        }
        tray.tip = text.clone();
        Some((tray.hwnd, tray.icon))
    }) else {
        return;
    };
    let mut nid = notify_data(hwnd, icon, &text);
    nid.uFlags = NIF_TIP;
    unsafe {
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

/// Создаёт значок. События приходят в основной поток через очередь Slint,
/// а не из оконной процедуры: так их обработка не вкладывается в цикл winit.
pub fn install(on_event: impl Fn(Event) + 'static, state: impl Fn() -> MenuState + 'static) {
    unsafe {
        let inst = GetModuleHandleW(null());
        let class = wide(CLASS);
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(wndproc);
        wc.hInstance = inst;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0, 0, 0, 0, 0, null_mut(), null_mut(), inst, null());
        if hwnd.is_null() {
            return;
        }
        let icon = load_icon();
        let msg = wide("TaskbarCreated");
        let taskbar_created = RegisterWindowMessageW(msg.as_ptr());
        let tip = env!("APP_NAME").to_string();
        add_icon(hwnd, icon, &tip);
        TRAY.with(|t| {
            *t.borrow_mut() = Some(Tray {
                hwnd,
                icon,
                tip,
                taskbar_created,
                on_event: Rc::new(on_event),
                state: Box::new(state),
            })
        });
    }
}

pub fn remove() {
    let Some(t) = TRAY.with(|t| t.borrow_mut().take()) else { return };
    let nid = notify_data(t.hwnd, t.icon, &t.tip);
    unsafe {
        Shell_NotifyIconW(NIM_DELETE, &nid);
        DestroyWindow(t.hwnd);
    }
}

/// Для второго запуска: попросить работающий экземпляр показать окно.
pub fn wake_existing() -> bool {
    let class = wide(CLASS);
    unsafe {
        let h = FindWindowW(class.as_ptr(), null());
        if h.is_null() {
            return false;
        }
        PostMessageW(h, WM_WAKE, 0, 0);
        // Иначе Windows не даст чужому окну выйти на передний план.
        windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(u32::MAX);
        true
    }
}

fn emit(e: Event) {
    let _ = slint::invoke_from_event_loop(move || {
        let f = TRAY.with(|t| t.borrow().as_ref().map(|t| t.on_event.clone()));
        if let Some(f) = f {
            f(e);
        }
    });
}

fn show_menu(hwnd: HWND) {
    let Some(s) = TRAY.with(|t| t.borrow().as_ref().map(|t| (t.state)())) else { return };
    let tr = crate::i18n::tr;
    unsafe {
        let menu = CreatePopupMenu();
        let about = CreatePopupMenu();
        let add = |m: HMENU, id: usize, text: &str, enabled: bool| {
            let w = wide(text);
            AppendMenuW(m, MF_STRING | if enabled { MF_ENABLED } else { MF_GRAYED }, id, w.as_ptr());
        };
        let sep = |m: HMENU| {
            AppendMenuW(m, MF_SEPARATOR, 0, null());
        };
        add(menu, 1, &tr(if s.minimized { "Развернуть" } else { "Свернуть" }), true);
        add(menu, 2, &tr("Проверить обновления"), true);
        sep(menu);
        add(menu, 3, &tr(if s.playing { "Пауза" } else { "Воспроизведение" }), true);
        add(menu, 4, &tr("Предыдущая песня"), s.can_prev);
        add(menu, 5, &tr("Следующая песня"), s.can_next);
        sep(menu);
        add(about, 6, &tr("Пользовательское соглашение"), true);
        add(about, 7, &tr("Правила рекомендаций"), true);
        add(about, 8, &tr("Чат с поддержкой"), true);
        let w = wide(&tr("О приложении"));
        AppendMenuW(menu, MF_POPUP, about as usize, w.as_ptr());
        sep(menu);
        add(menu, 9, &tr("Закрыть приложение"), true);

        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        // Без этого меню не закрывается кликом мимо.
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        let e = match cmd {
            1 => Event::Toggle,
            2 => Event::Updates,
            3 => Event::PlayPause,
            4 => Event::Prev,
            5 => Event::Next,
            6 => Event::Terms,
            7 => Event::Recommendations,
            8 => Event::Support,
            9 => Event::Quit,
            _ => return,
        };
        emit(e);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TRAY => {
            match lp as u32 {
                WM_LBUTTONUP => emit(Event::Toggle),
                WM_RBUTTONUP | WM_CONTEXTMENU => show_menu(hwnd),
                _ => {}
            }
            0
        }
        WM_WAKE => {
            emit(Event::Show);
            0
        }
        _ => {
            let recreate = TRAY.with(|t| {
                t.borrow().as_ref().filter(|t| t.taskbar_created == msg && msg != 0).map(|t| (t.icon, t.tip.clone()))
            });
            if let Some((icon, tip)) = recreate {
                add_icon(hwnd, icon, &tip);
                return 0;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::clip_tip;

    #[test]
    fn tip_fits_sz_tip() {
        assert_eq!(clip_tip("коротко"), "коротко");
        assert_eq!(clip_tip(&"я".repeat(127)).chars().count(), 127);
        assert_eq!(clip_tip(&"я".repeat(200)).chars().count(), 127);
        // Эмодзи занимает два кода UTF-16: в подсказку не должен попасть обрезанный суррогат.
        let s = format!("{}😀", "а".repeat(126));
        let clipped = clip_tip(&s);
        assert_eq!(clipped.chars().count(), 126);
        assert!(!clipped.contains('😀'));
    }
}
