use super::*;
use image::{
    DynamicImage,
    imageops::{self, FilterType},
};
use larp_launcher::preflight::HealthSeverity;

const WHITE: Rgba = Rgba::hex(0xf6f1fa);
const SUB: Rgba = Rgba::hex(0xc1b8c8);
pub(super) const SELECTED: Rgba = Rgba::hex(0xc59af5);
const PLAY_FILL: Rgba = Rgba::hex(0xb985f2);
const SELECTED_BG: Rgba = Rgba::hex(0x3a2e49);
const PINK: Rgba = Rgba::hex(0xf0a6a0);
const AMBER: Rgba = Rgba::hex(0xe4c296);
const BASE: Rgba = Rgba::hex(0x1c1b20);
const SIDEBAR: Rgba = Rgba::hex(0x202126);
const PANEL: Rgba = Rgba::hex(0x29282d);
const HOVER: Rgba = Rgba::hex(0x322b3b);
const LINE: Rgba = Rgba::hex(0x46444d);
const DARK: Rgba = Rgba::hex(0x18171c);
const ALERT: Rgba = Rgba::hex(0x37292a);
pub(crate) const LIST_TOP: f32 = 138.;
pub(crate) const LIST_BOTTOM: f32 = 746.;
const LIST_X: f32 = 48.;
const LIST_W: f32 = 764.;
const ROW_H: f32 = 50.;
const ROW_STRIDE: f32 = 52.;
const HEAD_H: f32 = 44.;
const WARP_H: f32 = 112.;
const SIDE_X: f32 = 844.;
const SIDE_W: f32 = 388.;
const VIEW_W: f32 = 1456.;
const VIEW_H: f32 = 800.;
const SIDEBAR_W: f32 = 176.;
const HERO: Rect = Rect::new(532., 135., 682., 245.);
const PAPER: Rgba = Rgba::hex(0xe7dbc9);
const INK: Rgba = Rgba::hex(0x302b2c);
const MUTED_INK: Rgba = Rgba::hex(0x625558);

fn ty(size: f32) -> TypeToken {
    let size = size.max(13.);
    TypeToken {
        size,
        line: size * 1.43,
        semibold: size >= 17.,
    }
}
fn label(p: &mut Painter, s: &str, x: f32, y: f32, size: f32, c: Rgba) {
    p.text(s, x, y, ty(size), c, false);
}
fn fit(p: &mut Painter, s: &str, w: f32, size: f32) -> String {
    let mut t = s.chars().take(150).collect::<String>();
    if p.measure(&t, ty(size), false) > w {
        while p.measure(&t, ty(size), false) > w - 22. && !t.is_empty() {
            t.pop();
        }
        t.push('…')
    }
    t
}
fn boxy(p: &mut Painter, r: Rect, c: Rgba) {
    p.rect(r, c, 2.);
    p.border(r, LINE, 1., 2., None);
}
fn load_artwork(
    root: &Path,
    game: Option<&Path>,
    state_art: &Path,
    stem: &str,
) -> Option<DynamicImage> {
    let dirs = core::art::search_dirs(root, game.and_then(|g| g.parent()), Some(state_art));
    core::art::load_custom_image(&dirs, stem)
}
fn rule(p: &mut Painter, x: f32, y: f32, width: f32) {
    p.rect(Rect::new(x, y, width, 1.), LINE, 0.);
}

fn icon(p: &mut Painter, paths: &[&[[f32; 2]]], x: f32, y: f32, color: Rgba) {
    for path in paths {
        for pair in path.windows(2) {
            let point = |[u, v]: [f32; 2]| [x + u, y + v];
            p.segment(point(pair[0]), point(pair[1]), 1.5, color);
        }
    }
}

include!(concat!(env!("OUT_DIR"), "/navigation.rs"));
const NAV_ICONS: [&[&[[f32; 2]]]; 5] = [HOME, GRAPHICS, DISPLAY, CONTROLS, TOOLS];

pub(super) fn viewport(spec: OutputSpec) -> (f32, f32, f32) {
    let s = (spec.width as f32 / VIEW_W).min(spec.height as f32 / VIEW_H);
    let x = (spec.width as f32 / s - VIEW_W) * 0.5;
    let y = (spec.height as f32 / s - VIEW_H) * 0.5;
    (s, x, y)
}

pub(super) fn tab_rects(x: f32, y: f32) -> [Rect; 5] {
    std::array::from_fn(|i| Rect::new(x + 11., y + 112. + i as f32 * 53., 154., 47.))
}

pub(super) fn tab_indicator(r: Rect) -> Rect {
    Rect::new(r.x, r.y + 9., 2.5, r.h - 18.)
}

fn readable_mib(mib: usize) -> String {
    format!("{:.0} GB", mib as f64 / 1024.)
}
impl AppState {
    fn background(&mut self, w: u32, h: u32, s: f32, x: f32, y: f32) {
        let home = self.page == Page::Home;
        let cheap = self.live_resize;
        if (self.backdrop.width, self.backdrop.height) == (w, h) && (self.resampled || cheap) {
            if self.home_bg != home
                && let Some(other) = &mut self.alternate
            {
                std::mem::swap(&mut self.backdrop, other);
                self.home_bg = home;
            }
            return;
        }
        self.resampled = !cheap;
        let filter = if cheap {
            FilterType::Nearest
        } else {
            FilterType::Triangle
        };
        self.alternate = None;
        self.home_bg = home;
        let root = self.root.clone();
        let game = self.game.clone();
        let art_dir = self.art.clone();
        let (logo, hero) = self.sources.get_or_insert_with(|| {
            (
                load_artwork(&root, game.as_deref(), &art_dir, "logo"),
                load_artwork(&root, game.as_deref(), &art_dir, "launcher_hero"),
            )
        });
        let (logo, hero) = (logo.as_ref(), hero.as_ref());
        self.custom_art = hero.is_some();
        self.logo_art = logo.is_some();
        let mut plain =
            image::RgbaImage::from_pixel(w, h, image::Rgba(Rgba::pack(BASE).to_le_bytes()));
        let mut img = plain.clone();
        let width = (HERO.w * s).round().max(1.) as u32;
        let height = (HERO.h * s).round().max(1.) as u32;
        let left = ((x + SIDEBAR_W + HERO.x) * s).round() as i64;
        let top = ((y + HERO.y) * s).round() as i64;
        let mut panorama = match hero {
            Some(artwork) => artwork.resize_to_fill(width, height, filter).into_rgba8(),
            None => {
                // Preserve the landscape aspect ratio and crop the right-hand
                // composition into the artwork frame.
                let scene_width = (height * 1184 / 310).max(width);
                let scene = super::coast::panorama(scene_width, height);
                imageops::crop_imm(&scene, scene_width - width, 0, width, height).to_image()
            }
        };
        if let Some(logo) = logo {
            let mark = logo.resize((184. * s) as u32, (80. * s) as u32, filter);
            let at_x = width as i64 - mark.width() as i64 - (25. * s) as i64;
            let at_y = height as i64 - mark.height() as i64 - (18. * s) as i64;
            imageops::overlay(&mut panorama, &mark, at_x, at_y);
        }
        imageops::overlay(&mut img, &panorama, left, top);
        if !home {
            std::mem::swap(&mut img, &mut plain);
        }
        self.alternate = Some(Image {
            width: w,
            height: h,
            rgba: plain.into_raw(),
        });
        self.backdrop = Image {
            width: w,
            height: h,
            rgba: img.into_raw(),
        };
        self.bg_revision += 1;
    }
    fn reduced(&self) -> bool {
        self.cfg.ui.reduce_motion || self.os_reduce || self.smoke
    }
    fn spring(&mut self, id: u32, start: f32, target: f32, token: SpringToken) -> f32 {
        let now = self.now();
        let reduced = self.reduced();
        let sp = self
            .springs
            .entry(id)
            .or_insert_with(|| Spring::at_rest(start as f64, token, now));
        if reduced {
            *sp = Spring::at_rest(target as f64, token, now)
        }
        if sp.target != target as f64 {
            sp.retarget(target as f64, now)
        }
        self.animate |= !sp.is_settled(now);
        sp.sample(now, None) as f32
    }
    fn mark(&mut self, p: &mut Painter, id: u32, r: Rect) {
        if !self.highlighted(id) {
            return;
        }
        let (color, inset) = if self.mode == InputMode::Pointer {
            (SUB.alpha(0.6), 0.)
        } else {
            (SELECTED, 2.)
        };
        p.border(r.inset(inset, inset), color, 1.5, 2., None);
    }
    fn button(&mut self, p: &mut Painter, id: u32, r: Rect, s: &str, active: bool) {
        let primary = id == PLAY || id == NEXT || id == DONE;
        let fill = if id == PLAY {
            if self.highlighted(id) {
                SELECTED
            } else {
                PLAY_FILL
            }
        } else if active {
            SELECTED_BG
        } else if primary {
            WHITE
        } else if self.highlighted(id) {
            HOVER
        } else {
            PANEL
        };
        p.rect(r, fill, if id == PLAY { 7. } else { 4. });
        if !primary {
            p.border(r, if active { SELECTED } else { LINE }, 1., 3., None);
        }
        let size = if id == PLAY { 20. } else { 16. };
        let t = fit(p, s, r.w - 24., size);
        p.text_center(
            &t,
            r.x + r.w * 0.5 + if id == PLAY { 9. } else { 0. },
            r.y + r.h * 0.5 + size * 0.35,
            ty(size),
            if primary { DARK } else { WHITE },
        );
        if id == PLAY {
            let tw = p.measure(&t, ty(size), false);
            p.shape(
                Rect::new(
                    r.x + r.w * 0.5 - tw * 0.5 - 12.,
                    r.y + r.h * 0.5 - 7.,
                    10.,
                    14.,
                ),
                Shape::TriangleRight,
                DARK,
            );
        }
        if id != 0 {
            p.hit(id, Part::Button, r);
            self.mark(p, id, r)
        }
    }
    fn toggle(&mut self, p: &mut Painter, id: u32, x: f32, y: f32, on: bool) {
        let t = if on { 15. } else { 0. };
        let dx = self.spring(1000 + id, t, t, SPRING_TOGGLE);
        let track = if on { SELECTED } else { LINE };
        p.rect(Rect::new(x + 7., y + 4., 39., 22.), track, 4.);
        p.rect(
            Rect::new(x + 11. + dx, y + 8., 16., 14.),
            if on { BASE } else { WHITE },
            2.,
        );
    }
    fn back(&mut self, p: &mut Painter, x: f32, y: f32, title: &str) {
        self.button(
            p,
            BACK,
            Rect::new(x + 48., y + 100., 110., 42.),
            "‹ Back",
            false,
        );
        label(p, title, x + 180., y + 131., 26., WHITE);
    }
    fn cards(&mut self, p: &mut Painter, x: f32, y: f32, enabled: bool) {
        let selected = self.selected();
        let recommended = self.recommended();
        for (i, (_, name, subtitle)) in PRESETS.iter().enumerate() {
            let r = Rect::new(x + i as f32 * 237., y, 236., 102.);
            let on = selected == Some(i);
            let rec = recommended == i;
            if on || self.highlighted(PRESET + i as u32) {
                p.rect(r, if on { SELECTED_BG } else { HOVER }, 0.);
            }
            rule(p, r.x, r.y, r.w);
            rule(p, r.x, r.bottom(), r.w);
            p.rect(Rect::new(r.x, y, 1., r.h), LINE, 0.);
            if i == PRESETS.len() - 1 {
                p.rect(Rect::new(r.right(), y, 1., r.h), LINE, 0.);
            }
            if on {
                p.rect(Rect::new(r.x, y, r.w, 2.), SELECTED, 0.);
                p.check(r.right() - 31., y + 22., 12., SELECTED);
            }
            label(p, name, r.x + 17., y + 34., 17., WHITE);
            let description = fit(p, subtitle, r.w - 33., 14.);
            label(p, &description, r.x + 17., y + 59., 14., SUB);
            if rec {
                label(p, "Recommended", r.x + 17., y + 83., 13., SUB);
            }
            if enabled {
                p.hit(PRESET + i as u32, Part::Button, r);
                self.mark(p, PRESET + i as u32, r);
            }
        }
    }
    pub fn paint(&mut self, spec: OutputSpec) -> Result<()> {
        let (w, h) = (spec.width, spec.height);
        let (s, canvas_x, y) = viewport(spec);
        self.background(w, h, s, canvas_x, y);
        self.seq += 1;
        self.animate = false;
        let mut packet = std::mem::take(&mut self.packet);
        let mut text = self.text.take().unwrap();
        text.set_scale(s);
        packet.reset(spec, self.seq);
        let mut p = Painter::new(&mut packet, &mut text);
        p.s = s;
        p.begin_slot(SLOT_MIDDLE);
        let setup = matches!(self.page, Page::Setup(_));
        let x = canvas_x + if setup { SIDEBAR_W * 0.5 } else { SIDEBAR_W };
        let slide = self.spring(900, 14., 0., SPRING_PAGE);
        if let Page::Setup(n) = self.page {
            self.setup(&mut p, x + slide, y, n)
        } else {
            self.sidebar(&mut p, canvas_x, y, h as f32 / s);
            if self.external && self.page != Page::Home {
                self.external_notice(&mut p, x, y);
            }
            match self.page {
                Page::Home => self.home(&mut p, x, y),
                Page::Graphics | Page::Display | Page::Controls | Page::Overlay => {
                    self.list(&mut p, x + slide, y)
                }
                Page::Tools => self.tools(&mut p, x + slide, y),
                Page::Shader => self.shader(&mut p, x + slide, y),
                Page::Saves => self.saves(&mut p, x + slide, y),
                Page::Snapshots => self.history(&mut p, x + slide, y),
                Page::Launching => self.launching_view(&mut p, x, y),
                Page::Crash => self.crash_view(&mut p, x + slide, y),
                Page::Setup(_) => {}
            }
        }
        if let Some(error) = self.save_error.clone()
            && !self.external
        {
            let top = if matches!(self.page, Page::Setup(_)) {
                24.
            } else {
                81.
            };
            let error = fit(&mut p, &error, 1186., 17.);
            p.rect(Rect::new(x + 35., y + top, 1210., 30.), ALERT, 2.);
            p.text_center(&error, x + 640., y + top + 21., ty(17.), PINK);
        }
        if self.now() >= self.until {
            self.until = 0.;
        }
        if self.until > 0. || self.task.is_some() {
            let off = self.spring(901, 45., 0., SPRING_TOAST);
            let r = Rect::new(x + 350., y + 732. + off, 580., 54.);
            boxy(&mut p, r, Rgba::hex(0x29282d));
            let msg = if let Some(t) = &self.task {
                let n = t.progress.load(Ordering::Relaxed);
                if n == 0 {
                    format!("{}…", t.label)
                } else {
                    format!("{} · {n}", t.label)
                }
            } else {
                self.message.clone()
            };
            let undo = self.undo.is_some() && self.task.is_none();
            let t = fit(&mut p, &msg, if undo { 435. } else { 540. }, 16.);
            label(&mut p, &t, r.x + 17., r.y + 33., 16., WHITE);
            if undo {
                self.button(
                    &mut p,
                    UNDO,
                    Rect::new(r.right() - 108., r.y + 8., 98., 38.),
                    "Undo",
                    true,
                )
            }
        }
        let err = p.error();
        packet.finish();
        packet.require_atlas(text.atlas());
        self.packet = packet;
        self.text = Some(text);
        ensure!(err.is_none(), "Paint failed {err:?}");
        self.packet
            .validate(spec)
            .map_err(|e| anyhow::anyhow!("Packet {e:?}"))?;
        Ok(())
    }
    fn sidebar(&mut self, p: &mut Painter, x: f32, y: f32, height: f32) {
        let right = x + SIDEBAR_W;
        p.rect(Rect::new(0., 0., right, height), SIDEBAR, 0.);
        p.rect(Rect::new(right - 1., 0., 1., height), LINE, 0.);
        p.rect(Rect::new(x + 15., y + 25., 35., 35.), HOVER, 7.);
        icon(p, MARK, x + 23., y + 33., WHITE);
        label(p, "Larp-Purple", x + 58., y + 49., 17., WHITE);
        rule(p, x + 16., y + 88., 144.);
        let chapter = y + VIEW_H - 46.;
        rule(p, x + 16., chapter - 21., 144.);
        label(
            p,
            concat!("Launcher ", env!("CARGO_PKG_VERSION")),
            x + 19.,
            chapter,
            13.,
            SUB,
        );
        if matches!(self.page, Page::Launching | Page::Crash) {
            return;
        }
        let current = self.page.tab();
        for (i, (text, r)) in TABS.iter().zip(tab_rects(x, y)).enumerate() {
            let id = NAV + i as u32;
            let active = current == Some(i);
            if active || self.highlighted(id) {
                p.rect(r, if active { SELECTED_BG } else { HOVER }, 5.);
            }
            let color = if active { WHITE } else { SUB };
            icon(p, NAV_ICONS[i], r.x + 10., r.y + 14., color);
            label(p, text, r.x + 35., r.y + 28., 14., color);
            p.hit(id, Part::Button, r);
            self.mark(p, id, r);
            if active {
                p.rect(tab_indicator(r), SELECTED, 1.);
            }
        }
    }

    fn external_notice(&mut self, p: &mut Painter, x: f32, y: f32) {
        {
            let r = Rect::new(x + 48., y + 72., 1184., 36.);
            p.rect(r, ALERT, 2.);
            label(
                p,
                "lmb.toml changed outside the launcher",
                r.x + 16.,
                r.y + 25.,
                16.,
                PINK,
            );
            self.button(
                p,
                EXT_RELOAD,
                Rect::new(r.right() - 262., r.y + 3., 120., 30.),
                "Reload",
                false,
            );
            self.button(
                p,
                EXT_KEEP,
                Rect::new(r.right() - 134., r.y + 3., 130., 30.),
                "Keep mine",
                false,
            );
        }
    }
    fn banner_strip(&mut self, p: &mut Painter, r: Rect, b: &Banner) {
        p.rect(r, if b.alert { ALERT } else { PANEL }, 2.);
        p.border(
            r,
            if b.alert { PINK.alpha(0.5) } else { LINE },
            1.,
            2.,
            None,
        );
        let mut right = r.right() - 4.;
        for (id, text) in b.buttons.iter().rev() {
            let bw = (p.measure(text, ty(15.), false) + 28.).min(330.);
            right -= bw;
            self.button(p, *id, Rect::new(right, r.y + 4., bw, 30.), text, false);
            right -= 6.;
        }
        let room = right - r.x - 24.;
        if r.h > 38. {
            p.wrap(&b.text, r.x + 14., r.y + 25., room, ty(14.), WHITE);
            return;
        }
        let t = fit(p, &b.text, room, 15.);
        label(
            p,
            &t,
            r.x + 14.,
            r.y + r.h * 0.5 + 6.,
            15.,
            if b.alert { PINK } else { WHITE },
        );
    }
    pub(crate) fn subtitle(&self) -> String {
        let name = match self.selected() {
            Some(i) => PRESETS[i].1.to_string(),
            None => "Custom settings".to_string(),
        };
        let custom = if self.customized() {
            " · custom changes"
        } else {
            ""
        };
        format!("{name}{custom}")
    }
    fn home(&mut self, p: &mut Painter, x: f32, y: f32) {
        let left = x + 48.;
        label(p, "Library", left, y + 63., 28., WHITE);
        rule(p, left, y + 83., 1184.);
        let ticket = Rect::new(left, y + 115., 1184., 286.);
        let hero = Rect::new(x + HERO.x, y + HERO.y, HERO.w, HERO.h);
        // Paint the ticket around the cached artwork, which sits on the backdrop.
        p.rect(
            Rect::new(ticket.x, ticket.y, hero.x - ticket.x, ticket.h),
            PAPER,
            0.,
        );
        p.rect(
            Rect::new(hero.x, ticket.y, hero.w, hero.y - ticket.y),
            PAPER,
            0.,
        );
        p.rect(
            Rect::new(
                hero.x,
                hero.bottom(),
                hero.w,
                ticket.bottom() - hero.bottom(),
            ),
            PAPER,
            0.,
        );
        p.rect(
            Rect::new(
                hero.right(),
                ticket.y,
                ticket.right() - hero.right(),
                ticket.h,
            ),
            PAPER,
            0.,
        );
        for notch in 0..31 {
            p.rect(
                Rect::new(hero.x - 13., y + 139. + notch as f32 * 8., 1., 4.),
                MUTED_INK,
                0.,
            );
        }
        let content = left + 28.;
        label(p, "Game installation", content, y + 162., 15., MUTED_INK);
        let name = self
            .game
            .as_ref()
            .and_then(|exe| exe.parent())
            .and_then(|dir| dir.file_name())
            .map(|name| name.to_string_lossy())
            .unwrap_or_else(|| "No game selected".into());
        let name = fit(p, &name, 422., 38.);
        label(p, &name, content, y + 214., 38., INK);
        let summary = fit(p, &self.subtitle(), 417., 17.);
        label(p, &summary, content, y + 248., 17., MUTED_INK);
        self.button(
            p,
            PLAY,
            Rect::new(content, y + 291., 137., 48.),
            "Play",
            false,
        );
        let game = if self.game.is_some() {
            "Change game"
        } else {
            "Choose game"
        };
        let steam = if self.installed {
            "In Steam · Add again"
        } else {
            "Add to Steam"
        };
        let mut next = content + 146.;
        for (id, text) in [(GAME, game), (STEAM, steam)] {
            let width = p.measure(text, ty(14.), false) + 20.;
            let r = Rect::new(next, y + 291., width, 48.);
            if self.highlighted(id) {
                p.rect(r, INK.alpha(0.12), 2.);
            }
            label(p, text, r.x + 10., r.y + 29., 14., INK);
            p.rect(
                Rect::new(r.x + 10., r.y + 34., width - 20., 1.),
                MUTED_INK,
                0.,
            );
            p.hit(id, Part::Button, r);
            if self.highlighted(id) {
                p.border(r, INK, 1.5, 2., None);
            }
            next += width;
        }
        let mut slot = 0.;
        for banner in self.banners() {
            let rows = if banner.buttons.iter().any(|(id, _)| *id == UPDATE_DISMISS) {
                2.
            } else {
                1.
            };
            if slot + rows > 3. {
                break;
            }
            let r = Rect::new(
                hero.right() - 602.,
                hero.y + 10. + slot * 44.,
                592.,
                38. + (rows - 1.) * 24.,
            );
            self.banner_strip(p, r, &banner);
            slot += rows;
        }
        self.home_presets(p, left, y);
        let side = x + 756.;
        label(p, "This PC", side, y + 448., 20., WHITE);
        rule(p, side, y + 464., 476.);
        for (i, (key, value)) in self.hardware().iter().enumerate() {
            let top = y + 470. + i as f32 * 32.;
            label(p, key, side, top + 19., 13., SUB);
            let value = fit(p, value, 303., 16.);
            p.text_right(&value, side + 476., top + 19., ty(16.), WHITE, false);
            rule(p, side, top + 27., 476.);
        }
        self.health_panel(p, Rect::new(side, y + 568., 476., 212.));
        if let Some(clean) = self.cleanup.label(true) {
            let armed = self.cleanup.armed();
            let id = if armed { CONFIRM_CLEAN } else { CLEAN };
            let width = (p.measure(&clean, ty(16.), false) + 36.).min(672.);
            self.button(p, id, Rect::new(left, y + 732., width, 42.), &clean, armed);
        }
    }

    fn home_presets(&mut self, p: &mut Painter, x: f32, y: f32) {
        label(p, "Graphics presets", x, y + 448., 20., WHITE);
        rule(p, x, y + 464., 672.);
        let selected = self.selected();
        let recommended = self.recommended();
        let enabled = self.writable();
        for (i, (_, name, notes)) in PRESETS.iter().enumerate() {
            let id = PRESET + i as u32;
            let r = Rect::new(x, y + 470. + i as f32 * 48., 672., 46.);
            let active = selected == Some(i);
            if active || (enabled && self.highlighted(id)) {
                p.rect(r, if active { SELECTED_BG } else { HOVER }, 0.);
            }
            let indicator = Rect::new(r.x + 13., r.y + 16., 14., 14.);
            p.border(indicator, if active { SELECTED } else { SUB }, 1., 7., None);
            if active {
                p.rect(indicator.inset(4., 4.), SELECTED, 3.);
            }
            label(p, name, r.x + 40., r.y + 29., 17., WHITE);
            label(p, notes, r.x + 246., r.y + 29., 15., SUB);
            if recommended == i {
                p.text_right(
                    "Recommended",
                    r.right() - 12.,
                    r.y + 29.,
                    ty(13.),
                    AMBER,
                    false,
                );
            }
            rule(p, x, r.bottom(), r.w);
            if enabled {
                p.hit(id, Part::Button, r);
                self.mark(p, id, r);
            }
        }
    }

    fn health_panel(&mut self, p: &mut Painter, r: Rect) {
        rule(p, r.x, r.y, r.w);
        label(p, "PC check", r.x, r.y + 32., 19., WHITE);
        let Some(report) = &self.health else {
            let t = if self.smoke {
                "Checks run when you open the launcher"
            } else {
                "Checking your PC…"
            };
            label(p, t, r.x, r.y + 61., 15., SUB);
            return;
        };
        let mut checks: Vec<_> = report.checks.clone();
        checks.sort_by_key(|c| match c.severity {
            HealthSeverity::Critical => 0,
            HealthSeverity::Warning => 1,
            HealthSeverity::Ok => 2,
        });
        let issues = checks
            .iter()
            .filter(|c| c.severity != HealthSeverity::Ok)
            .count();
        let (pill, color) = match issues {
            0 => ("All good".to_string(), SUB),
            1 => ("1 issue".to_string(), AMBER),
            n => (format!("{n} issues"), AMBER),
        };
        let pw = p.measure(&pill, ty(14.), false) + 24.;
        let pr = Rect::new(r.right() - pw - 18., r.y + 14., pw, 28.);
        p.rect(pr, color.alpha(0.2), 2.);
        p.text_center(&pill, pr.x + pw * 0.5, pr.y + 20., ty(14.), color);
        for (i, c) in checks.iter().take(5).enumerate() {
            let top = r.y + 42. + i as f32 * 30.;
            let dot = match c.severity {
                HealthSeverity::Critical => PINK,
                HealthSeverity::Warning => AMBER,
                HealthSeverity::Ok => SUB,
            };
            p.rect(Rect::new(r.x + 6., top + 8., 7., 7.), dot, 1.);
            let fix = match (c.id.as_str(), c.severity) {
                (_, HealthSeverity::Ok) => None,
                ("nvidia.shader_heap", _) => Some((HEAP, "Fix")),
                ("windows.developer_mode", _) => Some((DEVELOPER, "Open settings")),
                _ => None,
            };
            let room = r.w - if fix.is_some() { 170. } else { 27. };
            let t = fit(p, &c.title, room, 15.);
            label(p, &t, r.x + 23., top + 13., 14., WHITE);
            let d = fit(p, &c.detail, room, 13.);
            p.text(&d, r.x + 23., top + 28., ty(13.), SUB, false);
            if let Some((id, text)) = fix {
                self.button(
                    p,
                    id,
                    Rect::new(r.right() - 150., top + 1., 132., 28.),
                    text,
                    false,
                );
            }
        }
    }
    fn consent(&mut self, p: &mut Painter, r: Rect) {
        boxy(p, r, PANEL);
        label(p, "Close Steam for me", r.x + 16., r.y + 29., 17., WHITE);
        let on = self.close_steam;
        self.toggle(p, CONSENT, r.right() - 72., r.y + 8., on);
        p.hit(CONSENT, Part::Toggle, r);
        self.mark(p, CONSENT, r);
    }
    fn hardware(&self) -> [(&'static str, String); 3] {
        let hw = &self.hw;
        [
            (
                "GRAPHICS",
                hw.gpu.clone().unwrap_or("System adapter".into()),
            ),
            (
                "VIDEO MEMORY",
                hw.dedicated_mib
                    .map(|n| format!("{:.1} GB", n as f64 / 1024.))
                    .unwrap_or("Unknown".into()),
            ),
            (
                "DISPLAY",
                hw.resolution
                    .clone()
                    .zip(hw.refresh)
                    .map(|(r, h)| format!("{r}  ·  {h} Hz"))
                    .unwrap_or("No active display".into()),
            ),
        ]
    }
    fn setup(&mut self, p: &mut Painter, x: f32, y: f32, n: u8) {
        let left = x + 96.;
        label(p, "Larp-Purple setup", left, y + 113., 17., SUB);
        for i in 0..3 {
            p.rect(
                Rect::new(left + i as f32 * 83., y + 145., 73., 5.),
                if i < n { SELECTED } else { LINE },
                3.,
            );
        }
        let back = if n == 1 && !self.cfg.meta.setup_done {
            "Quit"
        } else {
            "‹ Back"
        };
        self.button(p, BACK, Rect::new(left, y + 690., 150., 56.), back, false);
        match n {
            1 => {
                label(p, "Choose your game", left, y + 210., 28., WHITE);
                for (i, (k, v)) in self.hardware().iter().enumerate() {
                    let hx = left + i as f32 * 362.;
                    label(p, k, hx, y + 252., 12., SUB);
                    let t = fit(p, v, 340., 16.);
                    label(p, &t, hx, y + 276., 16., WHITE);
                }
                let current = self
                    .game
                    .as_ref()
                    .and_then(|g| g.parent())
                    .map(Path::to_path_buf);
                let titles = self.titles.clone();
                for (i, dir) in titles.iter().take(3).enumerate() {
                    let r = Rect::new(left, y + 300. + i as f32 * 78., 1088., 66.);
                    let on = current.as_deref() == Some(dir.as_path());
                    p.rect(r, if on { Rgba::hex(0x3a2e49) } else { PANEL }, 2.);
                    p.border(
                        r,
                        if on { SELECTED } else { LINE },
                        if on { 2. } else { 1. },
                        14.,
                        None,
                    );
                    let name = dir
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    label(p, &name, r.x + 20., r.y + 28., 19., WHITE);
                    let path = fit(p, &dir.display().to_string(), 1040., 13.);
                    p.text(&path, r.x + 20., r.y + 52., ty(13.), SUB, false);
                    let id = TITLE + i as u32;
                    p.hit(id, Part::Button, r);
                    self.mark(p, id, r);
                }
                let below = y + 300. + titles.len().min(3) as f32 * 78.;
                if titles.is_empty() {
                    label(
                        p,
                        "No game found automatically. Browse to the folder that holds the game.",
                        left,
                        below + 24.,
                        16.,
                        SUB,
                    );
                }
                let by = if titles.is_empty() {
                    below + 44.
                } else {
                    below
                };
                self.button(
                    p,
                    BROWSE,
                    Rect::new(left, by, 240., 50.),
                    "Browse folder…",
                    false,
                );
                if let Some(dir) = current.filter(|c| !titles.contains(c)) {
                    let t = fit(p, &format!("Selected · {}", dir.display()), 820., 15.);
                    label(p, &t, left + 260., by + 32., 15., SELECTED);
                }
                self.button(
                    p,
                    NEXT,
                    Rect::new(left + 904., y + 690., 184., 56.),
                    "NEXT",
                    false,
                );
            }
            2 => {
                label(p, "Pick a quality preset", left, y + 210., 28., WHITE);
                let gb = self
                    .hw
                    .dedicated_mib
                    .map_or("your".to_string(), readable_mib);
                label(
                    p,
                    &format!(
                        "Recommended for your {gb} GPU: {}",
                        PRESETS[self.recommended()].1
                    ),
                    left,
                    y + 256.,
                    18.,
                    AMBER,
                );
                label(
                    p,
                    "You can change this any time on Home.",
                    left,
                    y + 290.,
                    16.,
                    SUB,
                );
                self.cards(p, x + 48., y + 330., true);
                self.button(
                    p,
                    NEXT,
                    Rect::new(left + 904., y + 690., 184., 56.),
                    "NEXT",
                    false,
                );
            }
            _ => {
                label(p, "Ready to play", left, y + 210., 28., WHITE);
                let sub = fit(p, &self.subtitle(), 1000., 18.);
                label(p, &sub, left, y + 256., 18., SUB);
                if !self.steam.is_empty() && !self.installed {
                    let r = Rect::new(left, y + 300., 560., 46.);
                    boxy(p, r, PANEL);
                    label(p, "Add to Steam", r.x + 16., r.y + 29., 17., WHITE);
                    let on = self.first_steam;
                    self.toggle(p, STEAM, r.right() - 72., r.y + 8., on);
                    p.hit(STEAM, Part::Toggle, r);
                    self.mark(p, STEAM, r);
                    if self.first_steam {
                        self.consent(p, Rect::new(left, y + 358., 560., 46.));
                    }
                }
                self.button(
                    p,
                    DONE,
                    Rect::new(left + 680., y + 690., 200., 56.),
                    "Finish",
                    false,
                );
                self.button(
                    p,
                    PLAY,
                    Rect::new(left + 896., y + 690., 192., 56.),
                    "PLAY",
                    false,
                );
            }
        }
    }
    fn item_height(item: Item) -> f32 {
        match item {
            Item::Head(_) => HEAD_H,
            Item::Row(_) => ROW_STRIDE,
            Item::Warp => WARP_H,
        }
    }
    fn list(&mut self, p: &mut Painter, x: f32, y: f32) {
        let title = match self.page {
            Page::Graphics => "Graphics",
            Page::Display => "Display & HDR",
            Page::Controls => "Controls & Audio",
            _ => "Overlay & UI",
        };
        if self.page == Page::Overlay {
            self.back(p, x, y, title);
        } else {
            label(p, title, x + LIST_X, y + 65., 29., WHITE);
            rule(p, x + LIST_X, y + 84., 1184.);
            let table = Rect::new(x + LIST_X, y + 101., LIST_W, 33.);
            p.rect(table, PANEL, 0.);
            label(p, "Setting", table.x + 18., table.y + 22., 14., SUB);
            p.text_center("Value", table.right() - 173., table.y + 22., ty(14.), SUB);
        }
        let list_top = if self.page == Page::Overlay {
            LIST_TOP + 48.
        } else {
            LIST_TOP
        };
        let items = self.items();
        let total: f32 = items.iter().map(|i| Self::item_height(*i)).sum();
        let view = LIST_BOTTOM - list_top;
        self.scroll_max = (total - view).max(0.);
        if std::mem::take(&mut self.reveal) {
            let mut top = 0.;
            for item in &items {
                let hh = Self::item_height(*item);
                let id = match item {
                    Item::Row(i) => ROW + *i as u32,
                    Item::Head(Section::Advanced) => ADV_TOGGLE,
                    Item::Warp => WARP_FG_OFF,
                    Item::Head(_) => 0,
                };
                if id == self.focus || (*item == Item::Warp && self.focus == WARP_BYPASS) {
                    if top < self.scroll {
                        self.scroll = top;
                    } else if top + hh > self.scroll + view {
                        self.scroll = top + hh - view;
                    }
                    break;
                }
                top += hh;
            }
        }
        self.scroll = self.scroll.clamp(0., self.scroll_max);
        let target = self.scroll;
        let sc = self.spring(902, target, target, SPRING_GENTLE);
        let clip = Rect::new(x + LIST_X - 8., y + list_top, LIST_W + 16., view);
        p.push_clip(clip);
        let mut top = y + list_top - sc;
        for item in items {
            let hh = Self::item_height(item);
            if top + hh >= y + list_top && top <= y + LIST_BOTTOM {
                match item {
                    Item::Head(section) => self.section_head(p, x, top, section),
                    Item::Row(i) => self.row(p, x, top, i),
                    Item::Warp => self.warp(p, x, top),
                }
            }
            top += hh;
        }
        p.pop_clip();
        if self.scroll_max > 0. {
            let bar = view * view / (view + self.scroll_max);
            let at = (view - bar) * (sc / self.scroll_max).clamp(0., 1.);
            p.rect(
                Rect::new(x + LIST_X + LIST_W + 10., y + list_top + at, 4., bar),
                LINE,
                2.,
            );
        }
        self.side(p, x, y);
    }
    fn section_head(&mut self, p: &mut Painter, x: f32, top: f32, section: Section) {
        if section != Section::Advanced {
            let r = Rect::new(x + LIST_X, top + 4., LIST_W, HEAD_H - 8.);
            label(p, section.title(), r.x + 18., r.y + 25., 16., AMBER);
            rule(p, r.x, r.bottom(), r.w);
            return;
        }
        let r = Rect::new(x + LIST_X, top + 4., LIST_W, HEAD_H - 8.);
        p.rect(r, PANEL, 0.);
        rule(p, r.x, r.y, r.w);
        let (w, h, shape) = if self.advanced {
            (12., 8., Shape::TriangleDown)
        } else {
            (8., 12., Shape::TriangleRight)
        };
        p.shape(
            Rect::new(r.x + 20. - w * 0.5, r.y + 18. - h * 0.5, w, h),
            shape,
            SUB,
        );
        label(p, section.title(), r.x + 34., r.y + 25., 17., WHITE);
        let n = self.advanced_changes();
        if n > 0 {
            let badge = format!("{n} changed");
            let bw = p.measure(&badge, ty(13.), false) + 20.;
            let br = Rect::new(r.right() - bw - 12., r.y + 6., bw, 24.);
            p.rect(br, AMBER.alpha(0.22), 2.);
            p.text_center(&badge, br.x + bw * 0.5, br.y + 17., ty(13.), AMBER);
        }
        p.hit(ADV_TOGGLE, Part::Button, r);
        self.mark(p, ADV_TOGGLE, r);
    }
    fn warp(&mut self, p: &mut Painter, x: f32, top: f32) {
        let r = Rect::new(x + LIST_X, top + 4., LIST_W, WARP_H - 10.);
        p.rect(r, ALERT, 2.);
        p.border(r, PINK.alpha(0.6), 1., 2., None);
        label(
            p,
            "Frame Warp conflicts with frame generation",
            r.x + 16.,
            r.y + 28.,
            17.,
            PINK,
        );
        let detail = "Turn frame generation off, or allow both with the experimental bypass.";
        let d = fit(p, detail, LIST_W - 32., 14.);
        p.text(&d, r.x + 16., r.y + 52., ty(14.), WHITE, false);
        self.button(
            p,
            WARP_FG_OFF,
            Rect::new(r.x + 16., r.y + 62., 170., 34.),
            "Disable FG",
            false,
        );
        self.button(
            p,
            WARP_BYPASS,
            Rect::new(r.x + 198., r.y + 62., 280., 34.),
            "Allow experimental bypass",
            false,
        );
    }
    fn row(&mut self, p: &mut Painter, x: f32, top: f32, i: usize) {
        let row = ROWS[i];
        let id = ROW + i as u32;
        let r = Rect::new(x + LIST_X, top, LIST_W, ROW_H);
        let enabled = self.enabled(i);
        let a = if enabled { 1. } else { 0.42 };
        if self.highlighted(id) {
            p.rect(r, PANEL, 0.);
        }
        rule(p, r.x, r.bottom(), r.w);
        let t = fit(p, row.title, 380., 17.);
        label(p, &t, r.x + 18., r.y + 31., 17., WHITE.alpha(a));
        if !enabled {
            p.hit(id, Part::Label, r);
            self.mark(p, id, r);
            let v = fit(p, &self.value_label(i), 300., 16.);
            p.text_right(&v, r.right() - 20., r.y + 31., ty(16.), SUB.alpha(a), false);
            return;
        }
        let typing = self
            .typing
            .as_ref()
            .filter(|(t, _)| *t == i)
            .map(|(_, s)| s.clone());
        match row.kind {
            Kind::Toggle => {
                let on = (row.get)(&self.cfg) == "on";
                p.hit(id, Part::Toggle, r);
                self.toggle(p, id, r.right() - 74., r.y + 10., on);
            }
            Kind::Slider { min, max, .. } => {
                let raw = (row.get)(&self.cfg);
                let v = raw.parse::<i32>().unwrap_or(min);
                let track = Rect::new(r.right() - 330., r.y + 22., 200., 6.);
                let f = ((v - min) as f32 / (max - min).max(1) as f32).clamp(0., 1.);
                p.hit(id, Part::Row, r);
                p.rect(track, LINE, 3.);
                p.rect(Rect::new(track.x, track.y, track.w * f, 6.), SELECTED, 3.);
                p.rect(
                    Rect::new(track.x + track.w * f - 9., r.y + 16., 18., 18.),
                    WHITE,
                    9.,
                );
                p.hit(id, Part::SliderTrack, track);
                p.text_right(
                    &row.label(&raw),
                    r.right() - 20.,
                    r.y + 31.,
                    ty(16.),
                    WHITE,
                    true,
                );
            }
            Kind::Text => {
                let shown = match &typing {
                    Some(s) => format!("{s}|"),
                    None => {
                        let v = (row.get)(&self.cfg);
                        if v.is_empty() { "None".into() } else { v }
                    }
                };
                let field = Rect::new(r.right() - 340., r.y + 7., 320., 36.);
                p.rect(field, PANEL, 2.);
                p.border(
                    field,
                    if typing.is_some() { SELECTED } else { LINE },
                    1.,
                    2.,
                    None,
                );
                let v = fit(p, &shown, 296., 15.);
                label(p, &v, field.x + 12., field.y + 24., 15., WHITE);
                p.hit(id, Part::Row, r);
                p.hit(id, Part::Value, field);
            }
            _ => {
                let shown = match &typing {
                    Some(s) => format!("{s}| fps · Enter"),
                    None => self.value_label(i),
                };
                p.hit(id, Part::Row, r);
                let left = Rect::new(r.right() - 330., r.y + 5., 40., 40.);
                let right = Rect::new(r.right() - 56., r.y + 5., 40., 40.);
                for control in [left, right] {
                    let face = control.inset(4., 5.);
                    p.rect(face, PANEL, 4.);
                    p.border(face, LINE, 1., 4., None);
                }
                let lx = left.x + 19.;
                let cy = left.y + 20.;
                p.segment([lx + 3., cy - 4.], [lx - 1., cy], 1.5, SUB);
                p.segment([lx - 1., cy], [lx + 3., cy + 4.], 1.5, SUB);
                icon(p, CHEVRON, right.x + 11., right.y + 11., SUB);
                let v = fit(p, &shown, 220., 16.);
                p.text_center(
                    &v,
                    r.right() - 173.,
                    r.y + 31.,
                    ty(16.),
                    if typing.is_some() { SELECTED } else { WHITE },
                );
                p.hit(id, Part::StepLeft, left);
                p.hit(id, Part::StepRight, right);
            }
        }
        self.mark(p, id, r);
    }
    fn side(&mut self, p: &mut Painter, x: f32, y: f32) {
        let focus = if self.mode == InputMode::Pointer {
            self.hover.unwrap_or(self.focus)
        } else {
            self.focus
        };
        let top = if self.page == Page::Overlay {
            LIST_TOP + 48.
        } else {
            LIST_TOP
        };
        let mut top = y + top;
        if self.page == Page::Graphics {
            let context = Rect::new(x + SIDE_X, top, SIDE_W, 76.);
            rule(p, context.x, context.y, context.w);
            label(
                p,
                "Current preset",
                context.x + 18.,
                context.y + 25.,
                14.,
                SUB,
            );
            let preset = fit(p, &self.subtitle(), context.w - 36., 19.);
            label(p, &preset, context.x + 18., context.y + 52., 19., WHITE);
            top = context.bottom() + 7.;
        }
        let r = Rect::new(x + SIDE_X, top, SIDE_W, 150.);
        p.rect(r, PANEL, 0.);
        p.rect(Rect::new(r.x, r.y, 2., r.h), SELECTED, 0.);
        let row = (ROW..TITLE)
            .contains(&focus)
            .then(|| (focus - ROW) as usize)
            .and_then(|i| ROWS.get(i));
        if let Some(row) = row {
            let t = fit(p, row.title, SIDE_W - 40., 19.);
            label(p, &t, r.x + 20., r.y + 36., 19., WHITE);
            p.wrap(row.help, r.x + 20., r.y + 68., SIDE_W - 40., ty(15.), SUB);
            if HDR_DETAIL.contains(&row.key) && !self.cfg.display.hdr {
                label(
                    p,
                    "Turn on HDR to change this.",
                    r.x + 20.,
                    r.bottom() - 22.,
                    14.,
                    AMBER,
                );
            }
        } else {
            label(p, "Settings", r.x + 20., r.y + 36., 19., WHITE);
            p.wrap(
                "Changes save automatically. Use Undo in the message at the bottom to go back.",
                r.x + 20.,
                r.y + 68.,
                SIDE_W - 40.,
                ty(15.),
                SUB,
            );
        }
        if self.page != Page::Graphics {
            return;
        }
        let mut top = r.bottom() + 16.;
        let guards = self.guardrails.clone();
        for (g, guard) in guards.iter().enumerate() {
            let color = match guard.severity {
                frontier::GuardrailSeverity::Conflict => PINK,
                frontier::GuardrailSeverity::Warning => AMBER,
                frontier::GuardrailSeverity::Info => SUB,
            };
            let width = SIDE_W - 32.;
            let title_type = TypeToken {
                line: 21.,
                ..ty(17.)
            };
            let detail_type = TypeToken {
                line: 20.,
                ..ty(16.)
            };
            let title_h = p.wrapped_height(&guard.title, width, title_type);
            let detail_h = p.wrapped_height(&guard.detail, width, detail_type);
            let buttons_top = title_h + detail_h + 15.;
            let height = buttons_top + guard.fixes.len() as f32 * 40. + 10.;
            if top + height > y + LIST_BOTTOM {
                break;
            }
            let gr = Rect::new(x + SIDE_X, top, SIDE_W, height);
            p.rect(gr, PANEL.with_alpha(235), 2.);
            p.border(gr, color.alpha(0.5), 1., 2., None);
            let left = gr.x + 16.;
            p.wrap(&guard.title, left, top + 25., width, title_type, color);
            p.wrap(
                &guard.detail,
                left,
                top + 28. + title_h,
                width,
                detail_type,
                SUB,
            );
            for (f, fix) in guard.fixes.iter().enumerate() {
                self.button(
                    p,
                    GUARD + g as u32 * 4 + f as u32,
                    Rect::new(left, top + buttons_top + f as f32 * 40., width, 34.),
                    &fix.label,
                    false,
                );
            }
            top += height + 10.;
        }
    }
    fn tool_row(&mut self, p: &mut Painter, id: u32, r: Rect, title: &str, detail: &str) {
        if self.highlighted(id) {
            p.rect(r, PANEL, 0.);
        }
        rule(p, r.x, r.bottom(), r.w);
        let reserve = if id == INCLUDE_SAVE { 80. } else { 40. };
        let title = fit(p, title, r.w - reserve, 17.);
        let detail = fit(p, detail, r.w - reserve, 14.);
        label(p, &title, r.x + 8., r.y + 24., 17., WHITE);
        label(p, &detail, r.x + 8., r.y + 46., 14., SUB);
        if id == INCLUDE_SAVE {
            self.toggle(p, id, r.right() - 60., r.y + 14., self.include_save);
        } else {
            icon(p, CHEVRON, r.right() - 25., r.y + 18., SUB);
        }
        p.hit(id, Part::Button, r);
        self.mark(p, id, r);
    }
    fn heap_line(&self) -> String {
        match &self.heap {
            Some(r) => match r.state {
                nv_heap::State::Offer => format!(
                    "Raise to {} MB{}",
                    r.target,
                    r.last_read
                        .map_or(String::new(), |v| format!(" · now {v} MB"))
                ),
                nv_heap::State::Adequate | nv_heap::State::Verified => {
                    format!("OK · {} MB", r.last_read.unwrap_or(r.target))
                }
                nv_heap::State::Requested => "Waiting for driver confirmation".into(),
                state if r.check_request(true).is_ok() => format!("{state:?} · Retry"),
                _ => "Restart to check the NVIDIA profile".into(),
            },
            None => self.heap_status.clone(),
        }
    }
    fn tools(&mut self, p: &mut Painter, x: f32, y: f32) {
        label(p, "Tools", x + 48., y + 65., 29., WHITE);
        let overrides = self.cfg.overrides.len();
        let steam = if self.installed {
            "Already in Steam · Add again".to_string()
        } else if self.steam.is_empty() {
            "Sign into Steam once first".to_string()
        } else {
            "Shortcut with artwork".to_string()
        };
        let report = if self.include_save {
            "Includes logs and your latest save"
        } else {
            "Collect logs in a ZIP file"
        };
        let groups: [(&str, [(u32, &str, String); 4]); 3] = [
            (
                "Data",
                [
                    (
                        SHADERS,
                        "Shader cache",
                        "Find or clear cached shaders".into(),
                    ),
                    (
                        SAVES,
                        "Save manager",
                        "Import, back up and restore saves".into(),
                    ),
                    (
                        HISTORY,
                        "Settings history",
                        "Restore earlier settings".into(),
                    ),
                    (
                        LMB_FILE,
                        "Open settings file",
                        "Open lmb.toml in a text editor".into(),
                    ),
                ],
            ),
            (
                "Integration",
                [
                    (
                        OVERLAY_PAGE,
                        "Overlay & UI",
                        "Performance overlay, HUD and updates".into(),
                    ),
                    (STEAM, "Add to Steam", steam),
                    (
                        DESKTOP,
                        "Desktop shortcut",
                        "Start the game from your desktop".into(),
                    ),
                    (
                        OVERRIDES,
                        "Developer overrides",
                        format!("{overrides} active in lmb.toml"),
                    ),
                ],
            ),
            (
                "Diagnostics",
                [
                    (LOGS, "Open logs folder", "Launcher and game logs".into()),
                    (REPORT, "Save a problem report", report.into()),
                    (
                        INCLUDE_SAVE,
                        "Include latest save",
                        "Attach to the next report".into(),
                    ),
                    (HEAP, "NVIDIA shader heap", self.heap_line()),
                ],
            ),
        ];
        for (col, (heading, entries)) in groups.iter().enumerate() {
            let left = x + 48. + col as f32 * 398.;
            p.rect(Rect::new(left, y + 111., 382., 302.), PANEL, 7.);
            p.border(Rect::new(left, y + 111., 382., 302.), LINE, 1., 7., None);
            label(p, heading, left + 16., y + 142., 18., WHITE);
            rule(p, left + 8., y + 158., 366.);
            for (row, (id, title, detail)) in entries.iter().enumerate() {
                let r = Rect::new(left + 8., y + 159. + row as f32 * 63., 366., 62.);
                self.tool_row(p, *id, r, title, detail);
            }
        }
        let below = y + 430.;
        if self.steam.len() > 1 {
            let name = format!("Steam account {} of {}", self.account + 1, self.steam.len());
            self.button(
                p,
                ACCOUNT,
                Rect::new(x + 446., below + 56., 382., 44.),
                &name,
                false,
            );
        }
        self.consent(p, Rect::new(x + 446., below, 382., 46.));
        if let Some(path) = self.last_report.clone() {
            let t = fit(p, &format!("Last report · {}", path.display()), 860., 15.);
            label(p, &t, x + 48., below + 76., 15., SUB);
            self.button(
                p,
                REPORT_REVEAL,
                Rect::new(x + 1064., below + 50., 168., 40.),
                "Show file",
                false,
            );
        }
    }
    fn shader(&mut self, p: &mut Painter, x: f32, y: f32) {
        self.back(p, x, y, "Shader cache");
        let dir = self.cache_dir();
        let r = Rect::new(x + 48., y + 170., 1184., 92.);
        boxy(p, r, PANEL.with_alpha(235));
        let custom = !self.cfg.meta.cache_dir.trim().is_empty();
        label(
            p,
            if custom {
                "Custom folder"
            } else {
                "Default folder"
            },
            r.x + 20.,
            r.y + 32.,
            15.,
            SUB,
        );
        let t = fit(p, &dir.display().to_string(), r.w - 40., 18.);
        label(p, &t, r.x + 20., r.y + 66., 18., WHITE);
        let buttons = [
            (CACHE_PICK, "Choose folder…"),
            (CACHE_OPEN, "Open folder"),
            (CACHE_CLEAR, "Clear cache"),
            (CACHE_RESET, "Reset to default"),
        ];
        for (i, (id, text)) in buttons.iter().enumerate() {
            self.button(
                p,
                *id,
                Rect::new(x + 48. + i as f32 * 248., y + 286., 236., 50.),
                text,
                false,
            );
        }
        p.wrap(
            "Clearing the cache makes the next launch compile shaders again. The game must be closed.",
            x + 48.,
            y + 380.,
            1184.,
            ty(15.),
            SUB,
        );
        if let Some(clean) = self.cleanup.label(false) {
            let armed = self.cleanup.armed();
            self.button(
                p,
                if armed { CONFIRM_CLEAN } else { CLEAN },
                Rect::new(x + 48., y + 430., 560., 50.),
                &clean,
                armed,
            );
        } else if let Some(old) = self.old_cache() {
            let name = old
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.button(
                p,
                OLD_CACHE,
                Rect::new(x + 48., y + 430., 560., 50.),
                &format!("Delete old shader cache · {name}"),
                false,
            );
        }
    }
    fn saves(&mut self, p: &mut Painter, x: f32, y: f32) {
        self.back(p, x, y, "Save manager");
        label(p, "Found save folders", x + 48., y + 190., 17., SUB);
        let sources = self.save_sources.clone();
        if sources.is_empty() {
            label(
                p,
                "No other saves found. Use Import from folder…",
                x + 48.,
                y + 230.,
                16.,
                SUB,
            );
        }
        for (i, src) in sources.iter().take(4).enumerate() {
            let r = Rect::new(x + 48., y + 204. + i as f32 * 60., 1184., 52.);
            boxy(p, r, PANEL.with_alpha(235));
            let line = format!(
                "{} · {} saves · {}",
                src.label,
                src.slot_count,
                legacy_cache::readable(src.total_bytes)
            );
            let t = fit(p, &line, 980., 16.);
            label(p, &t, r.x + 18., r.y + 32., 16., WHITE);
            self.button(
                p,
                SAVE_SOURCE + i as u32,
                Rect::new(r.right() - 150., r.y + 7., 140., 38.),
                "Import",
                false,
            );
        }
        let mid = y + 204. + sources.len().clamp(1, 4) as f32 * 60. + 16.;
        self.button(
            p,
            SAVE_BACKUP,
            Rect::new(x + 48., mid, 236., 48.),
            "Back up now",
            false,
        );
        self.button(
            p,
            SAVE_PICK,
            Rect::new(x + 296., mid, 260., 48.),
            "Import from folder…",
            false,
        );
        label(p, "Backups", x + 48., mid + 90., 17., SUB);
        let backups = self.backups.clone();
        if backups.is_empty() {
            label(p, "No backups yet", x + 48., mid + 124., 16., SUB);
        }
        for (i, dir) in backups.iter().take(4).enumerate() {
            let r = Rect::new(x + 48., mid + 104. + i as f32 * 56., 1184., 48.);
            boxy(p, r, PANEL.with_alpha(235));
            let name = dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let t = fit(p, &name, 980., 15.);
            label(p, &t, r.x + 18., r.y + 30., 15., WHITE);
            self.button(
                p,
                BACKUP + i as u32,
                Rect::new(r.right() - 150., r.y + 6., 140., 36.),
                "Restore",
                false,
            );
        }
    }
    fn history(&mut self, p: &mut Painter, x: f32, y: f32) {
        self.back(p, x, y, "Snapshots");
        let rows: Vec<_> = self
            .snapshots
            .iter()
            .skip(self.offset)
            .take(PAGE_SIZE)
            .cloned()
            .collect();
        if rows.is_empty() {
            label(p, "No saved settings yet", x + 48., y + 200., 17., SUB);
        }
        for (i, snap) in rows.iter().enumerate() {
            let r = Rect::new(x + 48., y + 168. + i as f32 * 70., 1184., 60.);
            boxy(p, r, PANEL.with_alpha(235));
            let pin = if snap.pinned { "★ " } else { "" };
            label(
                p,
                &format!("{pin}{}", snap.display_time),
                r.x + 18.,
                r.y + 26.,
                15.,
                SUB,
            );
            let summary = if snap.summary.is_empty() {
                "Settings saved"
            } else {
                snap.summary.as_str()
            };
            let t = fit(p, summary, 980., 15.);
            label(p, &t, r.x + 18., r.y + 48., 15., WHITE);
            self.button(
                p,
                RESTORE + i as u32,
                Rect::new(r.right() - 150., r.y + 10., 140., 40.),
                "Restore",
                false,
            );
        }
        if self.offset > 0 {
            self.button(
                p,
                PREV,
                Rect::new(x + 48., y + 668., 160., 44.),
                "Newer",
                false,
            );
        }
        if self.offset + PAGE_SIZE < self.snapshots.len() {
            self.button(
                p,
                MORE,
                Rect::new(x + 1072., y + 668., 160., 44.),
                "Older",
                false,
            );
        }
    }
    fn launching_view(&mut self, p: &mut Painter, x: f32, y: f32) {
        let r = Rect::new(x + 290., y + 210., 700., 340.);
        boxy(p, r, PANEL.with_alpha(240));
        label(p, "Starting the game", r.x + 40., r.y + 64., 30., WHITE);
        let (phase, fraction, message) = match &self.launch {
            Some(l) => (
                l.phase(),
                l.fraction(),
                l.progress
                    .as_ref()
                    .map(|p| p.message.clone())
                    .unwrap_or_default(),
            ),
            None => ("Finishing".into(), Some(1.), String::new()),
        };
        label(p, &phase, r.x + 40., r.y + 118., 19., WHITE);
        let bar = Rect::new(r.x + 40., r.y + 150., r.w - 80., 12.);
        p.rect(bar, LINE, 2.);
        match fraction {
            Some(f) => p.rect(Rect::new(bar.x, bar.y, (bar.w * f).max(12.), 12.), SUB, 2.),
            None => {
                let t = if self.reduced() {
                    0.35
                } else {
                    self.animate = true;
                    (self.now() * 0.6).fract() as f32
                };
                let w = bar.w * 0.25;
                p.rect(Rect::new(bar.x + (bar.w - w) * t, bar.y, w, 12.), SUB, 2.);
            }
        }
        if let Some(f) = fraction {
            p.text_right(
                &format!("{:.0}%", f * 100.),
                bar.right(),
                r.y + 196.,
                ty(16.),
                SUB,
                true,
            );
        }
        let m = fit(p, &message, r.w - 160., 16.);
        label(p, &m, r.x + 40., r.y + 196., 16., SUB);
        p.wrap(
            "Shader preparation may take longer on the first run. This screen closes when the game resumes drawing.",
            r.x + 40.,
            r.y + 240.,
            r.w - 80.,
            ty(14.),
            SUB,
        );
        self.button(
            p,
            CANCEL,
            Rect::new(r.right() - 200., r.bottom() - 70., 160., 48.),
            "Cancel",
            false,
        );
    }
    fn crash_view(&mut self, p: &mut Painter, x: f32, y: f32) {
        let Some(diag) = self.crash.clone() else {
            return;
        };
        label(
            p,
            "The game closed unexpectedly",
            x + 48.,
            y + 134.,
            17.,
            PINK,
        );
        let t = fit(p, &diag.title, 1184., 32.);
        label(p, &t, x + 48., y + 180., 32., WHITE);
        label(
            p,
            &format!("Exit code {}", diag.code_hex),
            x + 48.,
            y + 214.,
            16.,
            SUB,
        );
        let bottom = p.wrap(&diag.summary, x + 48., y + 254., 1184., ty(16.), WHITE);
        let mut top = bottom + 30.;
        if !diag.faulting_pipelines.is_empty() {
            label(p, "Shaders in flight", x + 48., top, 15., AMBER);
            let mut shown = diag
                .faulting_pipelines
                .iter()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .join("  ");
            if diag.faulting_pipelines.len() > 4 {
                shown.push_str(&format!("  +{} more", diag.faulting_pipelines.len() - 4));
            }
            p.text(&shown, x + 48., top + 26., ty(15.), WHITE, true);
            top += 56.;
        }
        let fixes = self.crash_fixes();
        for (i, fix) in fixes.iter().enumerate() {
            let (col, row) = ((i % 3) as f32, (i / 3) as f32);
            let r = Rect::new(x + 48. + col * 398., top + row * 62., 382., 50.);
            self.button(p, CRASH + i as u32, r, fix.label(), fix.recommended(&diag));
        }
    }
}
