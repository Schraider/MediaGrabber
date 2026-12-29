//! Media Grabber: downloads new photos and videos of the followed X, Instagram and
//! TikTok accounts and copies a ready-to-share text and the files with one click.
//!
//! Options (mostly for testing):
//!   --data <folder>   keep settings and downloads there instead of next to the exe
//!   --no-window       only run the local server and print its address
//!   --no-fetch        no automatic check at the start
//!   --at <x,y>        open the window there, without taking the focus

#![windows_subsystem = "windows"]

mod accounts_book;
mod config;
mod engine;
mod fansite;
mod i18n;
mod net;
mod posts;
mod server;
mod win;

use config::{app_dir, load_json, save_json, server_file};
use engine::Engine;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Duration;
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, Theme, WindowBuilder};
use wry::raw_window_handle::{HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle, Win32WindowHandle};
use wry::{NewWindowResponse, WebContext, WebViewBuilder};

enum UserEvent {
    Title(String),
    Show,
}

/// The app window as the owner of the folder dialog, so the dialog opens in front of it.
struct Owner(isize);

impl HasWindowHandle for Owner {
    fn window_handle(&self) -> Result<wry::raw_window_handle::WindowHandle<'_>, HandleError> {
        let handle = std::num::NonZeroIsize::new(self.0).ok_or(HandleError::Unavailable)?;
        // SAFETY: the window lives until the process ends.
        Ok(unsafe {
            wry::raw_window_handle::WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(handle)))
        })
    }
}

impl HasDisplayHandle for Owner {
    fn display_handle(&self) -> Result<wry::raw_window_handle::DisplayHandle<'_>, HandleError> {
        Ok(wry::raw_window_handle::DisplayHandle::windows())
    }
}

static WINDOW: AtomicIsize = AtomicIsize::new(0);

fn has_arg(name: &str) -> bool {
    std::env::args().any(|a| a == name)
}

fn arg_value(name: &str) -> Option<String> {
    std::env::args().skip_while(|a| a != name).nth(1)
}

/// The secret that every request to the local server must carry.
fn new_token() -> Result<String, getrandom::Error> {
    let mut bytes = [0u8; 24];
    getrandom::fill(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn pick_folder(initial: &str) -> Option<String> {
    let dialog = rfd::FileDialog::new().set_directory(initial).set_parent(&Owner(WINDOW.load(Ordering::SeqCst)));
    dialog.pick_folder().map(|p| p.display().to_string())
}

/// If the app is already running, brings its window to the front.
fn show_running_app() -> bool {
    let Some(info) = load_json(&server_file()) else { return false };
    let (Some(port), Some(token)) = (info["port"].as_u64(), info["token"].as_str()) else { return false };
    if let Some(pid) = info["pid"].as_u64() {
        win::allow_foreground(pid as u32);
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(3)))
        .http_status_as_error(false)
        .build()
        .into();
    let ask = |path: &str| -> Option<Value> {
        let url = format!("http://127.0.0.1:{port}{path}");
        let mut answer = agent.post(url).header("X-Token", token).send("{}").ok()?;
        answer.body_mut().read_json().ok()
    };
    if ask("/api/show").is_some_and(|a| a["ok"] == true) {
        return true;
    }
    // an app without a window of its own (the Python version, or --no-window)
    let running = ask("/api/ping").is_some_and(|a| a["ok"] == true);
    if running {
        win::open(&format!("http://127.0.0.1:{port}/?t={token}"));
    }
    running
}

fn error_box(text: &str) {
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Media Grabber")
        .set_description(text)
        .show();
}

fn main() {
    if show_running_app() {
        return;
    }
    let (http, port) = match server::listen() {
        Ok(found) => found,
        Err(e) => return error_box(&e),
    };
    let token = match new_token() {
        Ok(token) => token,
        Err(e) => return error_box(&e.to_string()),
    };
    let engine = Engine::new();
    let url = format!("http://127.0.0.1:{port}/?t={token}");
    save_json(&server_file(), &json!({"port": port, "token": token, "pid": std::process::id()}));

    let with_window = !has_arg("--no-window");
    let events = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = std::sync::Mutex::new(events.create_proxy());
    let app = Arc::new(server::App {
        engine: engine.clone(),
        token,
        show: Box::new(move || with_window && config::lock(&proxy).send_event(UserEvent::Show).is_ok()),
        pick_folder,
    });
    server::serve(http, app);

    let started = engine.clone();
    std::thread::spawn(move || {
        started.open_book(); // read (or create) accounts.xlsx and keep watching it
        started.rescan();
        started.run_timer();
        let fetch = {
            let inner = started.lock();
            inner.cfg.fetch_on_start && !inner.cfg.accounts.is_empty()
        };
        if fetch && !has_arg("--no-fetch") {
            started.start(None);
        }
    });

    if !with_window {
        println!("Media Grabber running: {url}");
        loop {
            std::thread::park();
        }
    }

    let place = arg_value("--at").and_then(|v| {
        let (x, y) = v.split_once(',')?;
        Some(PhysicalPosition::new(x.parse::<i32>().ok()?, y.parse::<i32>().ok()?))
    });
    let mut window = WindowBuilder::new()
        .with_title("Media Grabber")
        .with_inner_size(LogicalSize::new(1320.0, 880.0))
        .with_min_inner_size(LogicalSize::new(420.0, 400.0))
        .with_window_icon(app_icon())
        .with_focused(place.is_none());
    if let Some(place) = place {
        window = window.with_position(place);
    }
    let window = match window.build(&events) {
        Ok(window) => window,
        Err(e) => return error_box(&e.to_string()),
    };
    WINDOW.store(window.hwnd(), Ordering::SeqCst);

    let mut context = WebContext::new(Some(app_dir().join(".pencere")));
    let home = format!("http://127.0.0.1:{port}/");
    let title = events.create_proxy();
    let background = if window.theme() == Theme::Dark { (14, 16, 21, 255) } else { (244, 245, 249, 255) };
    let view = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(&url)
        .with_background_color(background)
        .with_clipboard(true)
        .with_focused(place.is_none())
        .with_navigation_handler(move |target| {
            let own = target.starts_with(&home);
            if !own && target.starts_with("http") {
                win::open(&target); // links to other sites open in the normal browser
            }
            own
        })
        .with_new_window_req_handler(|target, _| {
            if target.starts_with("http") {
                win::open(&target);
            }
            NewWindowResponse::Deny
        })
        .with_document_title_changed_handler(move |text| {
            let _ = title.send_event(UserEvent::Title(text));
        })
        .build(&window);
    let view = match view {
        Ok(view) => view,
        Err(e) => {
            error_box(&format!(
                "The window could not be opened. Is the Microsoft Edge WebView2 Runtime installed?\n\n{e}"
            ));
            let _ = std::fs::remove_file(server_file());
            return;
        }
    };

    events.run(move |event, _, flow| {
        let _ = &view; // the page lives as long as the window
        *flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::Title(text)) => window.set_title(&text),
            Event::UserEvent(UserEvent::Show) => {
                window.set_minimized(false);
                window.set_focus();
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                engine.stop();
                let _ = std::fs::remove_file(server_file());
                *flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}

/// The icon that is built into the exe.
fn app_icon() -> Option<Icon> {
    use tao::platform::windows::IconExtWindows;
    Icon::from_resource(1, None).ok()
}
