//! GT Auto wheel browser. This sheet never emits a purchase outcome.
use super::{GtAuto, Hint, Hit, Outcome, Sheet, State, at};
use crate::{draw::page::Page, layout::Align, list::look::Colors};
use draw::wheels::{HUB_SIZE, Hub};
use input::prompt::{CIRCLE, L1_R1};
use input::{Dir, MenuAction, PointerButton};
type Res<T> = Result<T, String>;
pub const KIND: &str = "wheels";
const TOP: f32 = at::TOP + 122.;
const STEP: f32 = 61.;
const N: usize = 7;
#[derive(Clone, Debug, PartialEq)]
pub struct Wheel {
    pub id: u32,
    pub key: String,
    pub maker: String,
    pub name: String,
    pub sub: String,
    pub state: State,
    pub price: i64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub sel: usize,
    pub(super) top: usize,
    pub ask: Option<u8>,
}
#[derive(Clone, Default)]
pub(super) struct Browser {
    game: usize,
    maker: String,
    query: String,
    typing: bool,
    waiting: bool,
    rows: std::sync::Arc<Vec<Wheel>>,
}
const TABS: [&str; 4] = ["All", "GT2", "GT3", "GT4"];
impl GtAuto {
    pub fn wheels(&self) -> Option<Place> {
        if let Some(Sheet::Wheels(w)) = self.sheet {
            Some(w)
        } else {
            None
        }
    }
    pub fn typing_wheels(&self) -> bool {
        self.wheels().is_some() && self.browser.typing
    }
    pub fn type_wheel(&mut self, c: char) {
        if !self.typing_wheels() {
            return;
        }
        if c == '\u{8}' {
            self.browser.query.pop();
        } else if c.is_ascii_graphic() || c == ' ' {
            if self.browser.query.len() < 25 {
                self.browser.query.push(c)
            }
        } else {
            return;
        }
        self.filter_wheels();
    }
    pub fn poll_wheels(&mut self) {
        if self.browser.waiting && self.wheels().is_some() && draw::rims::ready() {
            self.filter_wheels()
        }
    }
    fn filter_wheels(&mut self) {
        let b = &mut self.browser;
        b.waiting = !draw::rims::ready();
        let mut rows = vec![Wheel {
            id: 0,
            key: String::new(),
            maker: "".into(),
            name: "Original wheels".into(),
            sub: "Factory appearance".into(),
            price: 0,
            state: State::Fitted,
        }];
        let q = b.query.to_ascii_lowercase();
        for (i, e) in draw::rims::background_rows().iter().enumerate() {
            if b.game != 0 && e.title != b.game + 1 || !b.maker.is_empty() && e.maker != b.maker {
                continue;
            }
            if !q.is_empty()
                && !format!("{} {} {} {}", e.label, e.code, e.aliases, e.maker)
                    .to_ascii_lowercase()
                    .contains(&q)
            {
                continue;
            }
            rows.push(Wheel {
                id: draw::rims::FIRST + i as u32,
                key: e.code.clone(),
                maker: format!("GT{}   {}", e.title, e.maker),
                name: e.label.clone(),
                sub: format!("GT{}  /  {}  /  {}{}", e.title, e.kind, e.code, e.aliases),
                price: 0,
                state: State::Fitted,
            });
        }
        let on =
            usize::from(rows.len() > 1 && (b.game != 0 || !q.is_empty() || !b.maker.is_empty()));
        b.rows = std::sync::Arc::new(rows);
        self.sheet = Some(Sheet::Wheels(Place {
            sel: on,
            ..Default::default()
        }));
    }
    pub(super) fn open_wheels(&mut self) {
        self.browser = Browser::default();
        self.filter_wheels()
    }
    pub(super) fn wheel_shown(&self) -> Option<&Wheel> {
        self.browser.rows.get(self.wheels()?.sel)
    }
    pub(super) fn wheel_at(&self, p: (f32, f32)) -> Option<usize> {
        let w = self.wheels()?;
        if p.0 < at::X || p.0 >= at::X + at::ROW_W || p.1 < TOP || p.1 >= TOP + N as f32 * STEP {
            return None;
        }
        let i = w.top + ((p.1 - TOP) / STEP) as usize;
        (i < self.browser.rows.len()).then_some(i)
    }
    pub(super) fn select_wheel(&mut self, i: usize) {
        if let Some(mut w) = self.wheels() {
            w.sel = i.min(self.browser.rows.len().saturating_sub(1));
            w.top = w.top.clamp((w.sel + 1).saturating_sub(N), w.sel);
            self.sheet = Some(Sheet::Wheels(w));
        }
    }
    fn game_tab(&mut self, k: usize) {
        self.browser.game = k % 4;
        self.browser.maker.clear();
        self.browser.typing = false;
        self.filter_wheels()
    }
    fn maker_step(&mut self, reverse: bool) {
        let b = &mut self.browser;
        let mut tags = std::collections::BTreeSet::from([String::new()]);
        for e in draw::rims::background_rows() {
            if b.game == 0 || e.title == b.game + 1 {
                tags.insert(e.maker.clone());
            }
        }
        let tags: Vec<_> = tags.into_iter().collect();
        let n = tags.len();
        let i = tags.iter().position(|v| v == &b.maker).unwrap_or(0);
        b.maker = tags[(i + if reverse { n - 1 } else { 1 }) % n].clone();
        b.typing = false;
        self.filter_wheels()
    }
    pub(super) fn wheels_action(&mut self, w: Place, a: MenuAction, over: Option<Hit>) -> Outcome {
        match a {
            MenuAction::Back if self.browser.typing => self.browser.typing = false,
            MenuAction::Back => {
                self.sheet = None;
                self.browser = Browser::default();
                crate::log("Wheel preview cancelled. No transaction.");
            }
            MenuAction::Move(Dir::Up) => self.select_wheel(w.sel.saturating_sub(1)),
            MenuAction::Move(Dir::Down) => self.select_wheel(w.sel + 1),
            MenuAction::Move(Dir::Left) => self.maker_step(true),
            MenuAction::Move(Dir::Right) => self.maker_step(false),
            MenuAction::PagePrev => self.game_tab(self.browser.game + 3),
            MenuAction::PageNext => self.game_tab(self.browser.game + 1),
            MenuAction::ButtonX => self.browser.typing = !self.browser.typing,
            MenuAction::ButtonY => self.open_wheels(),
            MenuAction::Select | MenuAction::Start => self.browser.typing = false,
            MenuAction::PointerWheel(v) => {
                let d = self.turned(v);
                self.select_wheel(w.sel.saturating_add_signed(-d as isize));
            }
            MenuAction::PointerPress(PointerButton::Primary) => {
                self.browser.typing = false;
                if let Some(Hit::Wheel(i)) = over {
                    self.select_wheel(i)
                } else if let Some((x, y)) = self.pointer {
                    let x = x - at::X;
                    let y = y - at::TOP;
                    if (0.0..at::ROW_W).contains(&x) {
                        if (0.0..54.).contains(&y) {
                            self.game_tab((x * 4. / at::ROW_W) as usize)
                        } else if (58.0..116.).contains(&y) {
                            if x < 240. {
                                self.maker_step(x < 50.)
                            } else if x < 562. {
                                self.browser.typing = true
                            } else {
                                self.open_wheels()
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Outcome::Stay
    }
    pub(super) fn wheels_sheet(
        &self,
        p: &mut Page<'_>,
        c: &Colors,
        w: Place,
        hubs: &[(String, Hub)],
    ) -> Res<()> {
        let b = &self.browser;
        self.heading(p, Some("tires"), "Wheels", "Preview only")?;
        let x = at::X;
        let y = at::TOP;
        for (i, tag) in TABS.iter().enumerate() {
            let tw = at::ROW_W / 4.;
            let left = x + i as f32 * tw;
            p.rect(
                [left, y, tw - 4., 51.],
                if b.game == i { c.amber } else { c.bar },
                None,
                false,
                None,
            )?;
            p.text(
                if b.game == i { "badge" } else { "small-label" },
                tag,
                [
                    left + tw * 0.5,
                    p.mid_line(if b.game == i { "badge" } else { "small-label" }, y, 51.)?,
                ],
                Align::Center,
            )?;
        }
        for (left, width, word) in [
            (
                x,
                236.,
                format!(
                    "< {} >",
                    if b.maker.is_empty() {
                        "All codes"
                    } else {
                        &b.maker
                    }
                ),
            ),
            (
                x + 240.,
                318.,
                if b.typing {
                    format!("{}_", b.query)
                } else if b.query.is_empty() {
                    "Tab   Search".into()
                } else {
                    b.query.clone()
                },
            ),
            (x + 562., 118., "Reset".into()),
        ] {
            p.rect([left, y + 58., width, 52.], c.bar, None, false, None)?;
            if b.typing && left == x + 240. {
                p.frame([left, y + 58., width, 52.], c.amber, 3.);
            }
            p.text(
                "small-label",
                &p.fit("small-label", &word, width - 8.)?,
                [left + width * 0.5, p.mid_line("small-label", y + 58., 52.)?],
                Align::Center,
            )?;
        }
        for (i, row) in b.rows.iter().enumerate().skip(w.top).take(N) {
            let top = TOP + (i - w.top) as f32 * STEP;
            let sel = i == w.sel;
            p.rect(
                [x, top, at::ROW_W, STEP - 4.],
                if sel { c.amber } else { c.bar },
                None,
                false,
                None,
            )?;
            let style = if sel { "badge" } else { "small-label" };
            let mid = p.mid_line(style, top, STEP - 4.)?;
            let mut left = x + 14.;
            if let Some((name, h)) = hubs.iter().find(|(k, _)| k == &row.key) {
                let pixels = h.rgba.clone();
                p.shape(
                    format!("wheel:{name}"),
                    [left, top + 4., 48., 48.],
                    move || (HUB_SIZE, HUB_SIZE, pixels.to_vec()),
                )?;
                left += 60.;
            }
            p.text(
                style,
                &p.fit(style, &row.name, x + 476. - left)?,
                [left, mid],
                Align::Left,
            )?;
            p.text(
                style,
                &p.fit(style, &row.maker, 176.)?,
                [x + at::ROW_W - 12., mid],
                Align::Right,
            )?;
        }
        let text = if b.waiting {
            "Reading installed wheels...".into()
        } else if b.rows.len() == 1 {
            "No matches. Reset filters.".into()
        } else {
            format!(
                "{} / {}     Left / Right   Maker code",
                w.sel,
                b.rows.len() - 1
            )
        };
        p.text(
            "small-label",
            &text,
            [
                x + 8.,
                p.mid_line("small-label", TOP + N as f32 * STEP + 3., 52.)?,
            ],
            Align::Left,
        )?;
        Ok(())
    }
    pub(super) fn wheel_text(&self, p: &mut Page<'_>) -> Res<()> {
        let Some(row) = self.wheel_shown() else {
            return Ok(());
        };
        let x = at::PANEL[0];
        let width = at::PANEL[2];
        let y = at::PANEL[1] + at::PANEL[3] + 42.;
        p.text(
            "panel-title",
            &p.fit("panel-title", &row.name, width)?,
            [x, y],
            Align::Left,
        )?;
        let note =
            draw::rims::status(row.id).unwrap_or_else(|| "Preview only. No credits spent.".into());
        for (i, line) in [&row.sub, &note].iter().enumerate() {
            p.text(
                "panel-body",
                &p.fit("panel-body", line, width)?,
                [x, y + 46. + i as f32 * 39.],
                Align::Left,
            )?;
        }
        Ok(())
    }
    pub(super) fn wheel_hints(&self, _: Place) -> Vec<Hint> {
        vec![
            (L1_R1, "Game", None),
            ("Tab", "Search", Some(MenuAction::ButtonX)),
            ("F", "Reset", Some(MenuAction::ButtonY)),
            (CIRCLE, "Close", Some(MenuAction::Back)),
        ]
    }
}
