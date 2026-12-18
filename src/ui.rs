//! What's on screen and what a press on it does.

use std::time::{Duration, Instant};

use crate::draw::{Canvas, Color, Rect};
use crate::clicks::{Drags, LENGTHS, State, Timed};

const BG: Color = 0x14161b;
const PANEL: Color = 0x1d2027;
const LINE: Color = 0x2c313b;
const TEXT: Color = 0xe7e9ee;
const MUTED: Color = 0x8a91a0;
const ACCENT: Color = 0x5b8cff;
const GOOD: Color = 0x3ecf8e;

const MARGIN: f32 = 10.0;
const BAR_H: f32 = 28.0;
const ROW_H: f32 = 25.0;
const MODE_BTN: Rect = Rect::new(MARGIN, MARGIN, 88.0, BAR_H);
const DRAG_BTN: Rect = Rect::new(MARGIN + 94.0, MARGIN, 74.0, BAR_H);
const CLICK_W: f32 = 86.0;
const BARS: usize = 12;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button {
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    /// The time menu, or the way back to the CPS test from the drag test.
    Mode,
    Drag,
    Click,
    Length(usize),
    Pad,
    /// The line under the pad that restarts into a new version.
    Update,
}

pub struct Ui {
    pub timed: Timed,
    pub drags: Drags,
    pub dragging: bool,
    pub button: Button,
    pub menu: bool,
    pub hover: Option<Target>,
    pub update_ready: bool,
}

fn secs(s: f32) -> String {
    format!("{s}s")
}

fn plural(n: u32, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

fn menu_rect() -> Rect {
    Rect::new(MARGIN, MARGIN + BAR_H + 4.0, MODE_BTN.w, ROW_H * LENGTHS.len() as f32 + 8.0)
}

fn row_rect(i: usize) -> Rect {
    let m = menu_rect();
    Rect::new(m.x + 4.0, m.y + 4.0 + ROW_H * i as f32, m.w - 8.0, ROW_H)
}

fn click_rect(w: f32) -> Rect {
    Rect::new(w - MARGIN - CLICK_W, MARGIN, CLICK_W, BAR_H)
}

fn update_rect(w: f32, h: f32) -> Rect {
    Rect::new(MARGIN, h - 30.0, w - 2.0 * MARGIN, 24.0)
}

impl Ui {
    pub fn new() -> Self {
        Self {
            timed: Timed::new(5.0),
            drags: Drags::default(),
            dragging: false,
            button: Button::Left,
            menu: false,
            hover: None,
            update_ready: false,
        }
    }

    /// Only before a test, so it can't be hit by accident or move the pad during one.
    fn shows_update(&self) -> bool {
        self.update_ready && self.timed.state == State::Idle && self.drags.counts.is_empty()
    }

    fn pad_rect(&self, w: f32, h: f32) -> Rect {
        let top = MARGIN + BAR_H + 8.0;
        let bottom = if self.shows_update() { update_rect(w, h).y - 4.0 } else { h - MARGIN };
        Rect::new(MARGIN, top, w - 2.0 * MARGIN, bottom - top)
    }

    /// What's under the mouse, in a window `w` by `h`.
    pub fn target(&self, at: (f32, f32), w: f32, h: f32) -> Option<Target> {
        if self.menu && menu_rect().contains(at) {
            return (0..LENGTHS.len()).find(|&i| row_rect(i).contains(at)).map(Target::Length);
        }
        if MODE_BTN.contains(at) {
            Some(Target::Mode)
        } else if !self.dragging && DRAG_BTN.contains(at) {
            Some(Target::Drag)
        } else if click_rect(w).contains(at) {
            Some(Target::Click)
        } else if self.pad_rect(w, h).contains(at) {
            Some(Target::Pad)
        } else if self.shows_update() && update_rect(w, h).contains(at) {
            Some(Target::Update)
        } else {
            None
        }
    }

    fn reset(&mut self) {
        self.timed = Timed::new(self.timed.secs);
        self.drags = Drags::default();
    }

    pub fn press(&mut self, target: Option<Target>, button: Button, now: Instant) {
        let menu_was_open = std::mem::take(&mut self.menu);
        if target == Some(Target::Pad) {
            // with the menu open, a click outside only closes it
            if button == self.button && !menu_was_open {
                if self.dragging { self.drags.click(now) } else { self.timed.click(now) }
            }
            return;
        }
        if button != Button::Left {
            return;
        }
        match target {
            Some(Target::Mode) if self.dragging => {
                self.dragging = false;
                self.reset();
            }
            Some(Target::Mode) => {
                self.reset();
                self.menu = !menu_was_open;
            }
            Some(Target::Drag) => {
                self.dragging = true;
                self.reset();
            }
            Some(Target::Click) => {
                self.button = if self.button == Button::Left { Button::Right } else { Button::Left };
                self.reset();
            }
            Some(Target::Length(i)) => {
                self.timed.secs = LENGTHS[i];
                self.reset();
            }
            Some(Target::Pad | Target::Update) | None => {}
        }
    }

    /// When to redraw next if nothing's clicked.
    pub fn wake_at(&self, now: Instant) -> Option<Instant> {
        match self.timed.state {
            State::Running { start } => {
                let end = start + Duration::from_secs_f32(self.timed.secs);
                Some((now + Duration::from_millis(33)).min(end))
            }
            State::Done { .. } => self.timed.restart_at().filter(|&t| t > now),
            State::Idle => None,
        }
    }

    pub fn draw(&self, c: &mut Canvas, now: Instant) {
        c.pixels.fill(BG);
        let (w, h) = (c.width as f32 / c.scale, c.height as f32 / c.scale);

        let pad = self.pad_rect(w, h);
        let active = if self.dragging { !self.drags.counts.is_empty() } else { self.timed.state != State::Idle };
        let border = match self.timed.state {
            State::Done { .. } => GOOD,
            _ if active => ACCENT,
            _ => LINE,
        };
        c.boxed(pad, 10.0, PANEL, border);
        if self.dragging { self.draw_drags(c, pad) } else { self.draw_timed(c, pad, now) }

        if self.dragging {
            self.draw_button(c, MODE_BTN, "CPS test", Target::Mode);
        } else {
            self.draw_button(c, MODE_BTN, "", Target::Mode);
            let y = MODE_BTN.y + BAR_H / 2.0;
            c.text(&format!("Time: {}", secs(self.timed.secs)), MODE_BTN.x + 37.0, y, 12.5, false, TEXT);
            c.arrow(MODE_BTN.x + MODE_BTN.w - 12.0, y, MUTED);
            self.draw_button(c, DRAG_BTN, "Drag test", Target::Drag);
        }
        let click = if self.button == Button::Left { "Left click" } else { "Right click" };
        self.draw_button(c, click_rect(w), click, Target::Click);

        if self.shows_update() {
            let r = update_rect(w, h);
            let color = if self.hover == Some(Target::Update) { TEXT } else { GOOD };
            c.text("Update ready, click to restart", r.x + r.w / 2.0, r.y + r.h / 2.0, 12.5, false, color);
        }

        if self.menu {
            c.boxed(menu_rect(), 8.0, PANEL, MUTED);
            for (i, &len) in LENGTHS.iter().enumerate() {
                let r = row_rect(i);
                if len == self.timed.secs {
                    c.fill(r, 5.0, ACCENT);
                } else if self.hover == Some(Target::Length(i)) {
                    c.fill(r, 5.0, LINE);
                }
                c.text(&secs(len), r.x + r.w / 2.0, r.y + r.h / 2.0, 12.5, false, TEXT);
            }
        }
    }

    fn draw_button(&self, c: &mut Canvas, r: Rect, label: &str, target: Target) {
        c.boxed(r, 7.0, PANEL, if self.hover == Some(target) { MUTED } else { LINE });
        c.text(label, r.x + r.w / 2.0, r.y + r.h / 2.0, 12.5, false, TEXT);
    }

    fn which(&self) -> &'static str {
        if self.button == Button::Left { "Left" } else { "Right" }
    }

    fn draw_timed(&self, c: &mut Canvas, pad: Rect, now: Instant) {
        let (x, y) = (pad.x + pad.w / 2.0, pad.y + pad.h / 2.0);
        let t = &self.timed;
        match t.state {
            State::Idle => c.text(&format!("{} click to start", self.which()), x, y, 16.0, false, MUTED),
            State::Running { start } => {
                let left = (t.secs - now.saturating_duration_since(start).as_secs_f32()).max(0.0);
                c.text(&t.clicks.to_string(), x, y - 12.0, 52.0, true, TEXT);
                c.text(&format!("{left:.1}s left"), x, y + 32.0, 14.0, false, MUTED);
            }
            State::Done { .. } => {
                c.text(&format!("{:.1} CPS", t.cps()), x, y - 26.0, 38.0, true, TEXT);
                c.text(&format!("{} in {}", plural(t.clicks, "click"), secs(t.secs)), x, y + 12.0, 14.0, false, MUTED);
                if t.can_restart(now) {
                    c.text("Click again to start again", x, y + 42.0, 14.0, false, GOOD);
                }
            }
        }
    }

    fn draw_drags(&self, c: &mut Canvas, pad: Rect) {
        let x = pad.x + pad.w / 2.0;
        let d = &self.drags;
        let Some(&last) = d.counts.last() else {
            let y = pad.y + pad.h / 2.0;
            c.text(&format!("{} drag click here", self.which()), x, y - 11.0, 16.0, false, MUTED);
            c.text("Shows the clicks in each drag", x, y + 13.0, 12.5, false, MUTED);
            return;
        };

        // one bar per drag along the bottom, newest on the right
        let best = d.best();
        let bars_h = (pad.h * 0.22).min(90.0);
        let top = pad.h - bars_h - 34.0;
        c.text(&last.to_string(), x, pad.y + top * 0.40, 56.0, true, TEXT);
        c.text(if last == 1 { "click" } else { "clicks" }, x, pad.y + top * 0.40 + 37.0, 13.0, false, MUTED);
        let stats = format!("avg {:.1}  ·  best {best}  ·  {}", d.average(), plural(d.counts.len() as u32, "drag"));
        c.text(&stats, x, pad.y + top - 2.0, 13.0, false, TEXT);

        let slot = (pad.w - 20.0) / BARS as f32;
        let shown = &d.counts[d.counts.len().saturating_sub(BARS)..];
        let bottom = pad.y + pad.h - 10.0;
        for (i, &n) in shown.iter().enumerate() {
            let bar_h = (bars_h * n as f32 / best as f32).max(2.0);
            let left = pad.x + 10.0 + slot * i as f32;
            let color = if n == best { GOOD } else { ACCENT };
            c.fill(Rect::new(left + 2.0, bottom - bar_h, slot - 4.0, bar_h), 2.0, color);
            c.text(&n.to_string(), left + slot / 2.0, bottom - bar_h - 8.0, 10.0, false, MUTED);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::Fonts;

    fn at(x: f32, y: f32, ui: &Ui) -> Option<Target> {
        ui.target((x, y), 300.0, 300.0)
    }

    #[test]
    fn menu_picks_a_length_without_clicking_the_pad() {
        let now = Instant::now();
        let mut ui = Ui::new();
        ui.press(at(20.0, 20.0, &ui), Button::Left, now);
        assert!(ui.menu);
        ui.press(at(200.0, 200.0, &ui), Button::Left, now);
        assert!(!ui.menu);
        assert_eq!(ui.timed.state, State::Idle);
        for (i, len) in LENGTHS.into_iter().enumerate() {
            ui.press(Some(Target::Mode), Button::Left, now);
            let r = row_rect(i);
            ui.press(at(r.x + 5.0, r.y + 5.0, &ui), Button::Left, now);
            assert_eq!((ui.timed.secs, ui.menu), (len, false));
        }
    }

    #[test]
    fn only_the_chosen_button_counts() {
        let now = Instant::now();
        let mut ui = Ui::new();
        ui.press(Some(Target::Drag), Button::Left, now);
        ui.press(Some(Target::Click), Button::Left, now);
        ui.press(Some(Target::Pad), Button::Left, now);
        assert!(ui.drags.counts.is_empty());
        ui.press(Some(Target::Pad), Button::Right, now);
        assert_eq!(ui.drags.counts, [1]);
        ui.press(Some(Target::Mode), Button::Left, now);
        assert!(!ui.dragging && !ui.menu);
    }

    #[test]
    fn update_line_only_shows_before_a_test() {
        let now = Instant::now();
        let mut ui = Ui::new();
        assert_eq!(at(150.0, 280.0, &ui), Some(Target::Pad));
        ui.update_ready = true;
        assert_eq!(at(150.0, 280.0, &ui), Some(Target::Update));
        ui.press(Some(Target::Pad), Button::Left, now);
        assert_eq!(at(150.0, 280.0, &ui), Some(Target::Pad));
        ui.press(Some(Target::Drag), Button::Left, now);
        assert_eq!(at(150.0, 280.0, &ui), Some(Target::Update));
        ui.press(Some(Target::Pad), Button::Left, now);
        assert_eq!(at(150.0, 280.0, &ui), Some(Target::Pad));
    }

    #[test]
    fn buttons_dont_overlap_at_the_smallest_size() {
        assert!(DRAG_BTN.x + DRAG_BTN.w < click_rect(crate::MIN_SIZE.0).x);
        assert!(menu_rect().y + menu_rect().h < crate::MIN_SIZE.1);
    }

    /// Saves every screen as a picture: SHOTS=folder cargo test screens -- --ignored
    #[test]
    #[ignore]
    fn screens() {
        let dir = std::path::PathBuf::from(std::env::var("SHOTS").expect("SHOTS=folder"));
        let fonts = Fonts::load();
        let t = Instant::now();
        let ms = Duration::from_millis;
        let mut run = Ui::new();
        (0..62).for_each(|i| run.press(Some(Target::Pad), Button::Left, t + ms(i * 80)));
        let mut done = Ui::new();
        (0..62).for_each(|i| done.press(Some(Target::Pad), Button::Left, t + ms(i * 80)));
        done.timed.tick(t + ms(5000));
        let mut menu = Ui::new();
        menu.press(Some(Target::Mode), Button::Left, t);
        menu.hover = Some(Target::Length(1));
        let mut empty = Ui::new();
        empty.press(Some(Target::Drag), Button::Left, t);
        let mut drags = Ui::new();
        drags.press(Some(Target::Drag), Button::Left, t);
        drags.press(Some(Target::Click), Button::Left, t);
        for (d, n) in [4u64, 7, 9, 6, 12, 8, 10, 3, 11, 14, 9, 10, 13, 8].into_iter().enumerate() {
            (0..n).for_each(|i| drags.press(Some(Target::Pad), Button::Right, t + ms(d as u64 * 500 + i * 10)));
        }
        let mut update = Ui::new();
        update.update_ready = true;
        let all = [("idle", Ui::new(), 0), ("update", update, 0), ("menu", menu, 0), ("running", run, 4950), ("done", done, 6000), ("drag-empty", empty, 0), ("drag", drags, 7000)];
        for (name, ui, when) in &all {
            for (size, scale) in [((300, 300), 1.0), ((280, 240), 1.0), ((600, 600), 2.0)] {
                let mut pixels = vec![0; size.0 * size.1];
                let mut c = Canvas { pixels: &mut pixels, width: size.0, height: size.1, scale, fonts: &fonts };
                ui.draw(&mut c, t + ms(*when));
                let mut ppm = format!("P6 {} {} 255\n", size.0, size.1).into_bytes();
                pixels.iter().for_each(|p| ppm.extend([(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
                std::fs::write(dir.join(format!("{name}-{}.ppm", size.1)), ppm).unwrap();
            }
        }
    }
}
