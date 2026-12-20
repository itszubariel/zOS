use kernel::drivers::keyboard::KeyEvent;
use gfx::{icons::Icon, Canvas};
use kernel::drivers::keyboard as _kb;
use alloc::string::String;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppKind {
    Terminal,
    Files,
    Notes,
    Monitor,
    Snake,
    Paint,
    About,
    Browser,
    Calculator,
    Settings,
    Clock,
    Viewer,
    Player,
}

impl AppKind {
    pub fn all() -> [AppKind; 13] {
        [
            AppKind::Browser,
            AppKind::Terminal,
            AppKind::Files,
            AppKind::Notes,
            AppKind::Viewer,
            AppKind::Player,
            AppKind::Calculator,
            AppKind::Clock,
            AppKind::Monitor,
            AppKind::Settings,
            AppKind::Snake,
            AppKind::Paint,
            AppKind::About,
        ]
    }
    pub fn blurb(self) -> &'static str {
        match self {
            AppKind::Terminal => "Command line",
            AppKind::Files => "Browse files",
            AppKind::Notes => "Text editor",
            AppKind::Monitor => "CPU and memory",
            AppKind::Snake => "Classic game",
            AppKind::Paint => "Draw something",
            AppKind::About => "About this system",
            AppKind::Browser => "Browse the web",
            AppKind::Calculator => "Do some math",
            AppKind::Settings => "Theme and system info",
            AppKind::Clock => "Time and calendar",
            AppKind::Viewer => "Read large files",
            AppKind::Player => "Play WAV sounds",
        }
    }
    pub fn icon(self) -> Icon {
        match self {
            AppKind::Terminal => Icon::Terminal,
            AppKind::Files => Icon::Files,
            AppKind::Notes => Icon::Notes,
            AppKind::Monitor => Icon::Monitor,
            AppKind::Snake => Icon::Snake,
            AppKind::Paint => Icon::Paint,
            AppKind::About => Icon::About,
            AppKind::Browser => Icon::Browser,
            AppKind::Calculator => Icon::Calculator,
            AppKind::Settings => Icon::Settings,
            AppKind::Clock => Icon::Clock,
            AppKind::Viewer => Icon::Viewer,
            AppKind::Player => Icon::Player,
        }
    }
    pub fn color(self) -> u32 {
        use gfx::rgb;
        let _ = rgb;
        return super::col::dim();
        #[allow(unreachable_code)]
        let d = super::dark();
        match self {
            AppKind::Terminal => if d { rgb(90, 214, 130) } else { rgb(24, 150, 84) },
            AppKind::Files => if d { rgb(255, 186, 70) } else { rgb(224, 134, 10) },
            AppKind::Notes => if d { rgb(255, 224, 96) } else { rgb(206, 152, 0) },
            AppKind::Monitor => if d { rgb(80, 160, 255) } else { rgb(10, 105, 230) },
            AppKind::Snake => if d { rgb(130, 226, 100) } else { rgb(60, 164, 44) },
            AppKind::Paint => if d { rgb(210, 130, 255) } else { rgb(150, 64, 220) },
            AppKind::About => if d { rgb(255, 120, 150) } else { rgb(226, 50, 100) },
            AppKind::Browser | AppKind::Calculator | AppKind::Settings | AppKind::Clock | AppKind::Viewer | AppKind::Player => if d { rgb(80, 160, 255) } else { rgb(10, 105, 230) },
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            AppKind::Terminal => "Terminal",
            AppKind::Files => "Files",
            AppKind::Notes => "Notes",
            AppKind::Monitor => "System Monitor",
            AppKind::Snake => "Snake",
            AppKind::Paint => "Paint",
            AppKind::About => "About zOS",
            AppKind::Browser => "Browser",
            AppKind::Calculator => "Calculator",
            AppKind::Settings => "Settings",
            AppKind::Clock => "Clock",
            AppKind::Viewer => "Viewer",
            AppKind::Player => "Player",
        }
    }
    pub fn default_size(self) -> (i32, i32) {
        match self {
            AppKind::Terminal => (660, 420),
            AppKind::Files => (620, 430),
            AppKind::Notes => (580, 430),
            AppKind::Monitor => (560, 400),
            AppKind::Snake => (540, 480),
            AppKind::Paint => (720, 500),
            AppKind::About => (440, 360),
            AppKind::Browser => (960, 660),
            AppKind::Calculator => (300, 440),
            AppKind::Settings => (460, 420),
            AppKind::Clock => (360, 580),
            AppKind::Viewer => (680, 460),
            AppKind::Player => (520, 400),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MouseKind {
    Down(u8),
    Up,
    Move,
    Wheel(i32),
}

#[derive(Clone, Copy, Debug)]
pub struct MouseEv {
    pub x: i32,
    pub y: i32,
    pub kind: MouseKind,
}

pub enum Action {
    Open(AppKind, Option<String>),
    SetDark(bool),
    Reboot,
    Shutdown,
}

pub trait App {
    fn title(&self) -> String;
    fn draw(&mut self, c: &Canvas, focused: bool);
    fn key(&mut self, _e: KeyEvent) {}
    fn mouse(&mut self, _e: MouseEv) {}
    fn tick(&mut self, _now_ms: u64) -> bool {
        false
    }
    fn min_size(&self) -> (i32, i32) {
        (260, 160)
    }
    fn wants_close(&self) -> bool {
        false
    }
}
