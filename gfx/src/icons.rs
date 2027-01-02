use super::Canvas;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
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
    Moon,
    Sun,
    Power,
    Restart,
}

fn outline(c: &Canvas, x: i32, y: i32, w: i32, h: i32, r: i32, t: i32, fg: u32, bg: u32) {
    c.fill_round(x, y, w, h, r, fg, 255);
    c.fill_round(x + t, y + t, w - 2 * t, h - 2 * t, (r - t).max(0), bg, 255);
}

pub fn draw(c: &Canvas, icon: Icon, x: i32, y: i32, s: i32, fg: u32, bg: u32) {
    let f = |v: i32| s * v / 100;
    let t = (s / 14).max(1);
    match icon {
        Icon::Terminal => {
            outline(c, x + f(8), y + f(16), f(84), f(68), f(12), t, fg, bg);
            c.thick_line(x + f(26), y + f(38), x + f(40), y + f(50), t.max(1) / 1, fg);
            c.thick_line(x + f(40), y + f(50), x + f(26), y + f(62), t.max(1) / 1, fg);
            c.thick_line(x + f(48), y + f(64), x + f(68), y + f(64), t.max(1) / 1, fg);
        }
        Icon::Files => {
            c.fill_round(x + f(8), y + f(20), f(36), f(18), f(6), fg, 255);
            outline(c, x + f(8), y + f(30), f(84), f(54), f(10), t, fg, bg);
        }
        Icon::Notes => {
            outline(c, x + f(20), y + f(10), f(60), f(80), f(10), t, fg, bg);
            for i in 0..3 {
                c.fill_rect(x + f(32), y + f(32 + i * 16), f(36), t.max(1), fg);
            }
        }
        Icon::Monitor => {
            outline(c, x + f(8), y + f(10), f(84), f(80), f(12), t, fg, bg);
            for (i, h) in [28, 46, 36].iter().enumerate() {
                c.fill_round(x + f(24 + i as i32 * 20), y + f(78 - h), f(12), f(*h), f(3), fg, 255);
            }
        }
        Icon::Snake => {
            let p = [(22, 70), (22, 40), (50, 40), (50, 66), (78, 66)];
            for w in p.windows(2) {
                c.thick_line(x + f(w[0].0), y + f(w[0].1), x + f(w[1].0), y + f(w[1].1), t.max(1) + s / 24, fg);
            }
            c.circle(x + f(78), y + f(28), f(8).max(2), fg, 255);
        }
        Icon::Paint => {
            outline(c, x + f(10), y + f(10), f(80), f(80), f(40), t, fg, bg);
            for (px, py) in [(36, 38), (60, 36), (62, 60), (38, 62)] {
                c.circle(x + f(px), y + f(py), f(7).max(1), fg, 255);
            }
        }
        Icon::About => {
            let g = |v: i32| s * v / 16;
            let r = |gx: i32, gy: i32, gw: i32, gh: i32, col: u32| {
                c.fill_rect(x + g(gx), y + g(gy), g(gx + gw) - g(gx), g(gy + gh) - g(gy), col);
            };
            r(2, 0, 12, 1, fg);
            r(1, 1, 14, 1, fg);
            r(0, 2, 16, 12, fg);
            r(1, 14, 14, 1, fg);
            r(2, 15, 12, 1, fg);
            r(4, 4, 8, 2, bg);
            r(9, 6, 2, 1, bg);
            r(8, 7, 2, 1, bg);
            r(7, 8, 2, 1, bg);
            r(6, 9, 2, 1, bg);
            r(4, 10, 8, 2, bg);
        }
        Icon::Browser => {
            outline(c, x + f(10), y + f(10), f(80), f(80), f(40), t, fg, bg);
            outline(c, x + f(34), y + f(10), f(32), f(80), f(16), t, fg, bg);
            c.thick_line(x + f(10), y + f(50), x + f(90), y + f(50), t.max(1), fg);
        }
        Icon::Calculator => {
            outline(c, x + f(18), y + f(8), f(64), f(84), f(10), t, fg, bg);
            c.fill_round(x + f(26), y + f(18), f(48), f(16), f(4), fg, 255);
            for r in 0..3 {
                for k in 0..3 {
                    c.fill_round(x + f(27 + k * 16), y + f(44 + r * 15), f(10), f(9), f(2), fg, 255);
                }
            }
        }
        Icon::Settings => {
            for (dx, dy) in [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)] {
                let diag = dx != 0 && dy != 0;
                let (r0, r1) = if diag { (26, 36) } else { (30, 42) };
                c.thick_line(x + f(50 + dx * r0), y + f(50 + dy * r0), x + f(50 + dx * r1), y + f(50 + dy * r1), (s / 9).max(2), fg);
            }
            c.circle(x + f(50), y + f(50), f(30), fg, 255);
            c.circle(x + f(50), y + f(50), f(13), bg, 255);
        }
        Icon::Clock => {
            outline(c, x + f(10), y + f(10), f(80), f(80), f(40), t.max(2), fg, bg);
            c.thick_line(x + f(50), y + f(50), x + f(50), y + f(26), t.max(1), fg);
            c.thick_line(x + f(50), y + f(50), x + f(66), y + f(58), t.max(1), fg);
        }
        Icon::Viewer => {
            outline(c, x + f(16), y + f(8), f(56), f(76), f(9), t, fg, bg);
            for i in 0..3 {
                c.fill_rect(x + f(27), y + f(24 + i * 14), f(34), t.max(1), fg);
            }
            c.circle(x + f(68), y + f(70), f(15), fg, 255);
            c.circle(x + f(68), y + f(70), f(9), bg, 255);
            c.thick_line(x + f(78), y + f(80), x + f(90), y + f(92), t.max(2), fg);
        }
        Icon::Player => {
            outline(c, x + f(10), y + f(14), f(80), f(72), f(14), t, fg, bg);
            let (ax, ay, bx, by, cx, cy) = (x + f(40), y + f(32), x + f(40), y + f(68), x + f(68), y + f(50));
            c.thick_line(ax, ay, bx, by, t.max(1), fg);
            c.thick_line(bx, by, cx, cy, t.max(1), fg);
            c.thick_line(cx, cy, ax, ay, t.max(1), fg);
        }
        Icon::Moon => {
            c.circle(x + f(46), y + f(50), f(34), fg, 255);
            c.circle(x + f(62), y + f(38), f(30), bg, 255);
        }
        Icon::Sun => {
            c.circle(x + f(50), y + f(50), f(20), fg, 255);
            for (dx, dy) in [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)] {
                let diag = dx != 0 && dy != 0;
                let (r0, r1) = if diag { (30, 38) } else { (32, 44) };
                c.thick_line(x + f(50 + dx * r0), y + f(50 + dy * r0), x + f(50 + dx * r1), y + f(50 + dy * r1), (s / 28).max(1) / 1, fg);
            }
        }
        Icon::Power => {
            outline(c, x + f(14), y + f(14), f(72), f(72), f(36), t.max(2), fg, bg);
            c.fill_rect(x + f(50) - t / 2, y + f(6), t.max(2), f(44), bg);
            c.thick_line(x + f(50), y + f(10), x + f(50), y + f(46), (t / 2).max(1), fg);
        }
        Icon::Restart => {
            outline(c, x + f(14), y + f(14), f(72), f(72), f(36), t.max(2), fg, bg);
            c.fill_rect(x + f(50), y + f(8), f(40), f(30), bg);
            c.triangle((x + f(54), y + f(8)), (x + f(54), y + f(36)), (x + f(76), y + f(22)), fg);
        }
    }
}

pub fn folder_small(c: &Canvas, x: i32, y: i32, fg: u32) {
    c.fill_round(x, y + 1, 8, 5, 2, fg, 255);
    c.fill_round(x, y + 4, 18, 12, 3, fg, 255);
}
pub fn file_small(c: &Canvas, x: i32, y: i32, fg: u32, bg: u32) {
    c.fill_round(x + 2, y, 14, 17, 3, fg, 255);
    c.fill_round(x + 3, y + 1, 12, 15, 2, bg, 255);
    for i in 0..3 {
        c.fill_rect(x + 5, y + 5 + i * 3, 8, 1, fg);
    }
}
