pub fn extract_hwnd(window: &gpui::Window) -> Option<isize> {
    match raw_window_handle::HasWindowHandle::window_handle(window) {
        Ok(handle) => match handle.as_raw() {
            raw_window_handle::RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
            _ => None,
        },
        Err(_) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HotkeyConfig {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub vk: u32,
}

#[cfg(target_os = "windows")]
mod imp {
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex, mpsc};
    use std::thread::{self, JoinHandle};

    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
        CoUninitialize,
    };
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey,
        UnregisterHotKey,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog,
        SIGDN_FILESYSPATH,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetMessageW, GetWindowLongW, HWND_NOTOPMOST, HWND_TOPMOST, IsWindowVisible,
        MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SW_HIDE, SW_SHOW, SWP_FRAMECHANGED,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetForegroundWindow, SetWindowLongW,
        SetWindowPos, ShowWindow, WM_APP, WM_HOTKEY, WM_QUIT, WS_MAXIMIZEBOX, WS_THICKFRAME,
    };
    use windows::core::w;

    use super::HotkeyConfig;

    const HOTKEY_ID: i32 = 1;
    const MSG_UPDATE_HOTKEY: u32 = WM_APP + 1;

    fn hwnd_from_raw(raw: isize) -> HWND {
        HWND(raw as *mut core::ffi::c_void)
    }

    fn build_modifiers(cfg: HotkeyConfig) -> HOT_KEY_MODIFIERS {
        let mut mods = MOD_NOREPEAT;
        if cfg.ctrl {
            mods |= MOD_CONTROL;
        }
        if cfg.shift {
            mods |= MOD_SHIFT;
        }
        if cfg.alt {
            mods |= MOD_ALT;
        }
        mods
    }

    pub fn set_always_on_top(hwnd_raw: isize, topmost: bool) {
        let hwnd = hwnd_from_raw(hwnd_raw);
        let insert_after = if topmost {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(insert_after),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub fn set_window_resizable(hwnd_raw: isize, resizable: bool) {
        let hwnd = hwnd_from_raw(hwnd_raw);
        unsafe {
            let mut style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
            let resize_flags = (WS_THICKFRAME | WS_MAXIMIZEBOX).0;
            if resizable {
                style |= resize_flags;
            } else {
                style &= !resize_flags;
            }
            SetWindowLongW(hwnd, GWL_STYLE, style as i32);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
            );
        }
    }

    pub fn toggle_window_visibility(hwnd_raw: isize) {
        let hwnd = hwnd_from_raw(hwnd_raw);
        unsafe {
            if IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
            }
        }
    }

    pub struct HotkeyService {
        thread_id: u32,
        config: Arc<Mutex<HotkeyConfig>>,
        last_error: Arc<Mutex<Option<String>>>,
        handle: Option<JoinHandle<()>>,
    }

    impl HotkeyService {
        pub fn start(hwnd_raw: isize, initial: HotkeyConfig) -> Self {
            let config = Arc::new(Mutex::new(initial));
            let last_error = Arc::new(Mutex::new(None));
            let (tx, rx) = mpsc::channel::<u32>();

            let config_bg = Arc::clone(&config);
            let last_error_bg = Arc::clone(&last_error);

            let handle = thread::Builder::new()
                .name("yasm-hotkey".to_string())
                .spawn(move || unsafe {
                    let mut init_msg = MSG::default();
                    let _ = PeekMessageW(&mut init_msg, None, 0, 0, PM_NOREMOVE);
                    let tid = GetCurrentThreadId();
                    let _ = tx.send(tid);

                    let register = |cfg: HotkeyConfig| {
                        let mods = build_modifiers(cfg);
                        match RegisterHotKey(None, HOTKEY_ID, mods, cfg.vk) {
                            Ok(()) => {
                                *last_error_bg.lock().unwrap() = None;
                            }
                            Err(err) => {
                                *last_error_bg.lock().unwrap() = Some(format!(
                                    "Failed to register global hotkey: {err}"
                                ));
                            }
                        }
                    };

                    register(*config_bg.lock().unwrap());

                    let mut msg = MSG::default();
                    while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                        match msg.message {
                            WM_HOTKEY if msg.wParam.0 as i32 == HOTKEY_ID => {
                                toggle_window_visibility(hwnd_raw);
                            }
                            MSG_UPDATE_HOTKEY => {
                                let _ = UnregisterHotKey(None, HOTKEY_ID);
                                let next_cfg = *config_bg.lock().unwrap();
                                register(next_cfg);
                            }
                            _ => {}
                        }
                    }

                    let _ = UnregisterHotKey(None, HOTKEY_ID);
                })
                .expect("Failed to spawn hotkey listener thread");

            let thread_id = rx.recv().unwrap_or(0);
            Self {
                thread_id,
                config,
                last_error,
                handle: Some(handle),
            }
        }

        pub fn update(&self, next: HotkeyConfig) {
            *self.config.lock().unwrap() = next;
            if self.thread_id != 0 {
                unsafe {
                    let _ = PostThreadMessageW(
                        self.thread_id,
                        MSG_UPDATE_HOTKEY,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            }
        }

        #[allow(dead_code)]
        pub fn last_error(&self) -> Option<String> {
            self.last_error.lock().unwrap().clone()
        }
    }

    impl Drop for HotkeyService {
        fn drop(&mut self) {
            if self.thread_id != 0 {
                unsafe {
                    let _ = PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
                }
            }
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    struct ComGuard {
        should_uninit: bool,
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.should_uninit {
                unsafe {
                    CoUninitialize();
                }
            }
        }
    }

    pub fn pick_zip_file() -> Option<PathBuf> {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let _guard = ComGuard {
                should_uninit: hr.is_ok(),
            };

            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).ok()?;

            if let Ok(opts) = dialog.GetOptions() {
                let _ = dialog.SetOptions(opts | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM);
            }

            let filters = [
                COMDLG_FILTERSPEC {
                    pszName: w!("ZIP Archives (*.zip)"),
                    pszSpec: w!("*.zip"),
                },
                COMDLG_FILTERSPEC {
                    pszName: w!("All Files (*.*)"),
                    pszSpec: w!("*.*"),
                },
            ];
            let _ = dialog.SetFileTypes(&filters);
            let _ = dialog.SetTitle(w!("Select save archive (.zip)"));

            if dialog.Show(None).is_err() {
                return None;
            }

            let item = dialog.GetResult().ok()?;
            let pwstr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let path_str = pwstr.to_string().ok();
            CoTaskMemFree(Some(pwstr.0 as *const core::ffi::c_void));
            path_str.map(PathBuf::from)
        }
    }

    pub fn pick_folder() -> Option<PathBuf> {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let _guard = ComGuard {
                should_uninit: hr.is_ok(),
            };

            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).ok()?;

            if let Ok(opts) = dialog.GetOptions() {
                let _ = dialog.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM);
            }
            let _ = dialog.SetTitle(w!("Select NieR: Automata save directory"));

            if dialog.Show(None).is_err() {
                return None;
            }

            let item = dialog.GetResult().ok()?;
            let pwstr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let path_str = pwstr.to_string().ok();
            CoTaskMemFree(Some(pwstr.0 as *const core::ffi::c_void));
            path_str.map(PathBuf::from)
        }
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use std::path::PathBuf;
    use std::process::Command;

    use super::HotkeyConfig;

    pub fn set_always_on_top(_hwnd_raw: isize, _topmost: bool) {}
    pub fn set_window_resizable(_hwnd_raw: isize, _resizable: bool) {}

    pub struct HotkeyService;

    impl HotkeyService {
        pub fn start(_hwnd_raw: isize, _initial: HotkeyConfig) -> Self {
            Self
        }
        pub fn update(&self, _next: HotkeyConfig) {}
        #[allow(dead_code)]
        pub fn last_error(&self) -> Option<String> {
            None
        }
    }

    fn run_picker(cmd: &str, args: &[&str]) -> Option<PathBuf> {
        let output = Command::new(cmd).args(args).output().ok()?;
        if !output.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&output.stdout).trim().to_string();
        (!s.is_empty()).then(|| PathBuf::from(s))
    }

    pub fn pick_zip_file() -> Option<PathBuf> {
        run_picker(
            "zenity",
            &[
                "--file-selection",
                "--title=Select save archive (.zip)",
                "--file-filter=ZIP Archives | *.zip",
                "--file-filter=All Files | *",
            ],
        )
        .or_else(|| run_picker("kdialog", &["--getopenfilename", ".", "*.zip|ZIP Archives"]))
    }

    pub fn pick_folder() -> Option<PathBuf> {
        run_picker(
            "zenity",
            &[
                "--file-selection",
                "--directory",
                "--title=Select NieR: Automata save directory",
            ],
        )
        .or_else(|| run_picker("kdialog", &["--getexistingdirectory", "."]))
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod imp {
    use std::path::PathBuf;

    use super::HotkeyConfig;

    pub fn set_always_on_top(_hwnd_raw: isize, _topmost: bool) {}
    pub fn set_window_resizable(_hwnd_raw: isize, _resizable: bool) {}

    pub struct HotkeyService;

    impl HotkeyService {
        pub fn start(_hwnd_raw: isize, _initial: HotkeyConfig) -> Self {
            Self
        }
        pub fn update(&self, _next: HotkeyConfig) {}
        #[allow(dead_code)]
        pub fn last_error(&self) -> Option<String> {
            None
        }
    }

    pub fn pick_zip_file() -> Option<PathBuf> {
        None
    }

    pub fn pick_folder() -> Option<PathBuf> {
        None
    }
}

pub use imp::{HotkeyService, pick_folder, pick_zip_file, set_always_on_top, set_window_resizable};
