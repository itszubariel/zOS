use crate::gfx::{self, icons, Canvas};
use crate::gui::app::App;
use crate::gui::col;
use alloc::string::String;

pub struct About;

impl About {
    pub fn new() -> About {
        About
    }
}

impl App for About {
    fn title(&self) -> String {
        String::from("About zOS")
    }
    fn min_size(&self) -> (i32, i32) {
        (380, 340)
    }
    fn draw(&mut self, c: &Canvas, _focused: bool) {
        c.fill(col::win());
        let cx = c.w / 2;
        icons::draw(c, icons::Icon::About, cx - 40, 34, 80, col::accent(), col::win());
        let name = "zOS";
        let w = gfx::text_width_sz(name, 34, true);
        c.text_sz(cx - w / 2, 134, name, col::fg(), 34, true);
        let v = alloc::format!("Version {}", crate::VERSION);
        c.text(cx - gfx::text_width(&v) / 2, 182, &v, col::dim());
        c.hspan(cx - 60, 214, 120, col::fg(), 36);
        let fb = &gfx::screen().fb;
        let lines = [
            String::from("A hobby operating system written in Rust."),
            alloc::format!("{}x{} display, {} MiB RAM", fb.width, fb.height, crate::ram_bytes() / (1024 * 1024)),
            String::from("Fonts: Liberation (SIL OFL)"),
        ];
        for (i, l) in lines.iter().enumerate() {
            c.text(cx - gfx::text_width(l) / 2, 232 + i as i32 * 24, l, if i == 0 { col::fg() } else { col::dim() });
        }
    }
}
