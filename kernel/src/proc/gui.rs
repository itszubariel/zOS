use alloc::collections::VecDeque;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

pub const EV_KEY: i32 = 1;
pub const EV_MOUSE: i32 = 2;
pub const EV_RESIZE: i32 = 3;
pub const EV_CLOSE: i32 = 4;
pub const EV_FOCUS: i32 = 5;

pub const MAX_OPS: usize = 256 * 1024;

pub struct Gui {
    pub w: i32,
    pub h: i32,
    pub title: String,
    pub ops: Vec<u8>,
    pub frame: u32,
    pub events: VecDeque<[i32; 5]>,
}

pub type GuiRef = Rc<RefCell<Gui>>;

pub fn new(w: i32, h: i32, title: &str) -> GuiRef {
    Rc::new(RefCell::new(Gui { w, h, title: title.into(), ops: Vec::new(), frame: 0, events: VecDeque::new() }))
}

impl Gui {
    pub fn push(&mut self, ev: [i32; 5]) {
        if self.events.len() >= 256 {
            if ev[0] == EV_MOUSE || ev[0] == EV_FOCUS {
                return;
            }
            self.events.pop_front();
        }
        self.events.push_back(ev);
    }
}

pub type TextWidthFn = fn(&str, u16, u8) -> i32;

static mut TEXT_WIDTH: Option<TextWidthFn> = None;

pub fn set_text_width(f: TextWidthFn) {
    unsafe { TEXT_WIDTH = Some(f) };
}

pub fn text_width(s: &str, size: u16, face: u8) -> i32 {
    match unsafe { TEXT_WIDTH } {
        Some(f) => f(s, size, face),
        None => s.len() as i32 * 8,
    }
}
