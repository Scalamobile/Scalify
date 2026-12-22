//! Scalify UI, shared by desktop, web and Android.
//! The layout adapts to width: wide = sidebar + content + player bar,
//! narrow = content + mini player + bottom tabs + full-screen player.

use std::collections::HashSet;
use std::sync::Arc;

use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Galley, Margin, Painter, Pos2, Rect,
    Response, Sense, Shape, Stroke, TextFormat, Ui, UiBuilder, pos2, vec2,
};

use crate::data::{Catalog, Collection, Cover, Kind, fmt_time};
use crate::icons::{self, Icon};
use crate::theme::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Home,
    Search,
    Library,
    Collection(usize),
}

struct Player {
    queue: Vec<usize>,
    pos: usize,
    source: Option<usize>,
    playing: bool,
    elapsed: f32,
    shuffle: bool,
    repeat: bool,
    volume: f32,
    muted: bool,
    rng: u32,
}

impl Player {
    fn current(&self) -> Option<usize> {
        self.queue.get(self.pos).copied()
    }
}

pub struct ScalifyApp {
    cat: Catalog,
    view: View,
    history: Vec<View>,
    query: String,
    lib_filter: Option<Kind>,
    liked: HashSet<usize>,
    player: Player,
    now_playing_open: bool,
    queue_panel: bool,
    home_filter: usize,
}

enum Action {
    Open(usize),
    PlayCollection(usize, usize),
    Toggle,
    Next,
    Prev,
    Like(usize),
    Nav(View),
}

impl ScalifyApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply(&cc.egui_ctx);
        let cat = Catalog::demo();
        let liked = cat.collections[cat.collections.iter().position(|c| c.pinned).unwrap_or(0)]
            .tracks
            .iter()
            .copied()
            .collect();
        let first = cat.collections.iter().position(|c| c.kind == Kind::Playlist).unwrap_or(0);
        let queue = cat.collections[first].tracks.clone();
        Self {
            cat,
            view: View::Home,
            history: Vec::new(),
            query: String::new(),
            lib_filter: None,
            liked,
            player: Player {
                queue,
                pos: 0,
                source: Some(first),
                playing: false,
                elapsed: 37.0,
                shuffle: false,
                repeat: false,
                volume: 0.7,
                muted: false,
                rng: 0x1234_5678,
            },
            now_playing_open: false,
            queue_panel: false,
            home_filter: 0,
        }
    }

    // ---------------------------------------------------------------- logic

    fn navigate(&mut self, v: View) {
        if v != self.view {
            self.history.push(self.view);
            if self.history.len() > 50 {
                self.history.remove(0);
            }
            self.view = v;
        }
    }

    fn apply_action(&mut self, a: Action) {
        let p = &mut self.player;
        match a {
            Action::Open(ci) => self.navigate(View::Collection(ci)),
            Action::Nav(v) => {
                self.history.clear();
                self.view = v;
                self.now_playing_open = false;
            }
            Action::PlayCollection(ci, start) => {
                if p.source == Some(ci) && start == usize::MAX {
                    p.playing = !p.playing;
                } else {
                    p.queue = self.cat.collections[ci].tracks.clone();
                    p.pos = if start == usize::MAX { 0 } else { start };
                    p.source = Some(ci);
                    p.elapsed = 0.0;
                    p.playing = true;
                }
            }
            Action::Toggle => p.playing = !p.playing,
            Action::Next => self.next_track(),
            Action::Prev => {
                if p.elapsed > 3.0 || p.pos == 0 {
                    p.elapsed = 0.0;
                } else {
                    p.pos -= 1;
                    p.elapsed = 0.0;
                }
            }
            Action::Like(t) => {
                if !self.liked.remove(&t) {
                    self.liked.insert(t);
                }
            }
        }
    }

    fn next_track(&mut self) {
        let p = &mut self.player;
        if p.queue.is_empty() {
            return;
        }
        p.elapsed = 0.0;
        if p.shuffle && p.queue.len() > 1 {
            p.rng = p.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let mut n = (p.rng >> 8) as usize % p.queue.len();
            if n == p.pos {
                n = (n + 1) % p.queue.len();
            }
            p.pos = n;
        } else if p.pos + 1 < p.queue.len() {
            p.pos += 1;
        } else {
            p.pos = 0;
            p.playing = p.repeat;
        }
    }

    fn tick(&mut self, ctx: &egui::Context) {
        if !self.player.playing {
            return;
        }
        let dt = ctx.input(|i| i.stable_dt).min(0.5);
        self.player.elapsed += dt;
        if let Some(t) = self.player.current() {
            if self.player.elapsed >= self.cat.tracks[t].secs as f32 {
                self.next_track();
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }

    fn is_source_playing(&self, ci: usize) -> bool {
        self.player.playing && self.player.source == Some(ci)
    }

    // ---------------------------------------------------------------- layouts

    fn desktop(&mut self, ui: &mut Ui) {
        let mut actions = Vec::new();

        egui::Panel::top("top_bar")
            .exact_size(60.0)
            .frame(Frame::NONE.fill(BG).inner_margin(Margin::symmetric(12, 10)))
            .show(ui, |ui| self.top_bar(ui, &mut actions));

        egui::Panel::bottom("player_bar")
            .exact_size(88.0)
            .frame(Frame::NONE.fill(BG).inner_margin(Margin::symmetric(14, 10)))
            .show(ui, |ui| self.player_bar(ui, &mut actions));

        egui::Panel::left("library")
            .resizable(true)
            .default_size(300.0)
            .min_size(240.0)
            .max_size(440.0)
            .frame(Frame::NONE.fill(BG).inner_margin(Margin { left: 8, right: 4, top: 0, bottom: 0 }))
            .show(ui, |ui| {
                card_frame().show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    self.library(ui, false, &mut actions);
                });
            });

        if self.queue_panel {
            egui::Panel::right("queue")
                .resizable(false)
                .exact_size(320.0)
                .frame(Frame::NONE.fill(BG).inner_margin(Margin { left: 4, right: 8, top: 0, bottom: 0 }))
                .show(ui, |ui| {
                    card_frame().show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        self.queue_side(ui, &mut actions);
                    });
                });
        }

        egui::CentralPanel::no_frame()
            .frame(Frame::NONE.fill(BG).inner_margin(Margin { left: 4, right: 8, top: 0, bottom: 0 }))
            .show(ui, |ui| {
                Frame::NONE.fill(SURFACE).corner_radius(10).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    self.content(ui, false, &mut actions);
                });
            });

        for a in actions {
            self.apply_action(a);
        }
    }

    fn mobile(&mut self, ui: &mut Ui) {
        let mut actions = Vec::new();
        let insets = ui.ctx().input(|i| i.safe_area_insets());

        if self.now_playing_open {
            egui::CentralPanel::no_frame().show(ui, |ui| self.full_player(ui, insets.0.top, &mut actions));
            for a in actions {
                self.apply_action(a);
            }
            return;
        }

        egui::Panel::bottom("tabs")
            .exact_size(64.0 + insets.0.bottom)
            .frame(Frame::NONE.fill(Color32::from_rgb(0x08, 0x09, 0x0D)))
            .show(ui, |ui| self.bottom_tabs(ui, &mut actions));

        if self.player.current().is_some() {
            egui::Panel::bottom("mini")
                .exact_size(70.0)
                .frame(Frame::NONE.fill(BG).inner_margin(Margin::symmetric(8, 4)))
                .show(ui, |ui| self.mini_player(ui, &mut actions));
        }

        egui::CentralPanel::no_frame()
            .frame(Frame::NONE.fill(BG).inner_margin(Margin { left: 0, right: 0, top: insets.0.top as i8, bottom: 0 }))
            .show(ui, |ui| self.content(ui, true, &mut actions));

        for a in actions {
            self.apply_action(a);
        }
    }

    // ---------------------------------------------------------------- chrome

    fn top_bar(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        ui.horizontal_centered(|ui| {
            logo(ui);
            ui.add_space(12.0);
            if circle_icon_button(ui, Icon::Back, 34.0, !self.history.is_empty()).clicked() {
                if let Some(v) = self.history.pop() {
                    self.view = v;
                }
            }
            let avail = ui.available_width();
            let search_w = (avail * 0.45).clamp(240.0, 480.0);
            ui.add_space(((avail - search_w) / 2.0 - 120.0).max(8.0));
            let home = circle_icon_button(ui, Icon::Home, 40.0, true);
            if home.clicked() {
                actions.push(Action::Nav(View::Home));
            }
            if self.search_box(ui, search_w).gained_focus() && self.view != View::Search {
                self.navigate(View::Search);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                avatar(ui, "MF", 34.0);
                ui.add_space(6.0);
                pill_button(ui, "Scopri Premium", true);
            });
        });
    }

    fn search_box(&mut self, ui: &mut Ui, width: f32) -> Response {
        let (rect, _) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
        ui.painter().rect_filled(rect, 20.0, SURFACE_HI);
        let icon_rect = Rect::from_center_size(pos2(rect.left() + 22.0, rect.center().y), vec2(20.0, 20.0));
        icons::paint(ui.painter(), Icon::Search, icon_rect, TEXT_DIM);
        let edit_rect = Rect::from_min_max(pos2(rect.left() + 40.0, rect.top()), pos2(rect.right() - 14.0, rect.bottom()));
        let resp = ui.put(
            edit_rect,
            egui::TextEdit::singleline(&mut self.query)
                .hint_text("Cosa vuoi ascoltare?")
                .frame(Frame::NONE)
                .align(egui::Align2::LEFT_CENTER)
                .font(FontId::proportional(15.0)),
        );
        if resp.has_focus() {
            ui.painter().rect_stroke(rect, 20.0, Stroke::new(1.5, TEXT), egui::StrokeKind::Inside);
        }
        resp
    }

    fn bottom_tabs(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let rect = ui.max_rect();
        let tabs = [(Icon::Home, "Home", View::Home), (Icon::Search, "Cerca", View::Search), (Icon::Library, "La tua libreria", View::Library)];
        let w = rect.width() / tabs.len() as f32;
        for (i, (icon, label, view)) in tabs.into_iter().enumerate() {
            let r = Rect::from_min_size(pos2(rect.left() + w * i as f32, rect.top()), vec2(w, 64.0));
            let resp = ui.interact(r, ui.scope_id().with(("tab", i)), Sense::click());
            let active = match (self.view, view) {
                (View::Collection(_), View::Home) => true,
                (a, b) => a == b,
            };
            let col = if active { TEXT } else { TEXT_DIM };
            icons::paint(ui.painter(), icon, Rect::from_center_size(r.center() - vec2(0.0, 9.0), vec2(26.0, 26.0)), col);
            ui.painter().text(r.center() + vec2(0.0, 16.0), Align2::CENTER_CENTER, label, FontId::proportional(11.0), col);
            if resp.clicked() {
                actions.push(Action::Nav(view));
            }
        }
    }

    // ---------------------------------------------------------------- library

    fn library(&mut self, ui: &mut Ui, compact: bool, actions: &mut Vec<Action>) {
        ui.horizontal(|ui| {
            if compact {
                avatar(ui, "MF", 32.0);
                ui.add_space(4.0);
            } else {
                let (r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                icons::paint(ui.painter(), Icon::Library, r, TEXT_DIM);
            }
            ui.label(egui::RichText::new("La tua libreria").strong().size(if compact { 22.0 } else { 16.0 }));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                circle_icon_button(ui, Icon::Plus, 32.0, true).on_hover_text("Crea playlist");
            });
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for kind in [Kind::Playlist, Kind::Album, Kind::Artist] {
                let on = self.lib_filter == Some(kind);
                if chip(ui, kind.label(), on).clicked() {
                    self.lib_filter = if on { None } else { Some(kind) };
                }
            }
        });
        ui.add_space(8.0);

        let mut order: Vec<usize> = (0..self.cat.collections.len())
            .filter(|&i| self.lib_filter.is_none_or(|k| self.cat.collections[i].kind == k))
            .collect();
        order.sort_by_key(|&i| !self.cat.collections[i].pinned);

        egui::ScrollArea::vertical()
            .id_salt(("lib_scroll", compact))
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for ci in order {
                    let selected = self.view == View::Collection(ci);
                    let playing = self.is_source_playing(ci);
                    if library_row(ui, &self.cat.collections[ci], selected, playing).clicked() {
                        actions.push(Action::Open(ci));
                    }
                }
                ui.add_space(12.0);
            });
    }

    fn queue_side(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        ui.label(egui::RichText::new("In riproduzione").strong().size(16.0));
        ui.add_space(8.0);
        let Some(t) = self.player.current() else { return };
        let track = self.cat.tracks[t].clone();
        egui::ScrollArea::vertical().id_salt("queue_scroll").auto_shrink([false; 2]).show(ui, |ui| {
            let w = ui.available_width();
            let (r, _) = ui.allocate_exact_size(vec2(w, w), Sense::hover());
            draw_cover(ui.painter(), r, track.cover, 8.0, Some(&track.album));
            ui.add_space(8.0);
            ui.label(egui::RichText::new(&track.title).strong().size(20.0));
            ui.label(egui::RichText::new(&track.artist).color(TEXT_DIM));
            ui.add_space(16.0);
            ui.label(egui::RichText::new("Prossimi brani").strong());
            ui.add_space(4.0);
            let pos = self.player.pos;
            let queue = self.player.queue.clone();
            for (qi, &tid) in queue.iter().enumerate().skip(pos + 1).take(12) {
                if track_row(ui, &self.cat.tracks[tid], None, false, self.liked.contains(&tid), true).clicked() {
                    self.player.pos = qi;
                    self.player.elapsed = 0.0;
                    self.player.playing = true;
                }
            }
            let _ = actions;
        });
    }

    // ---------------------------------------------------------------- content

    fn content(&mut self, ui: &mut Ui, compact: bool, actions: &mut Vec<Action>) {
        let view = self.view;
        egui::ScrollArea::vertical()
            .id_salt(("content", view_key(view)))
            .auto_shrink([false; 2])
            .show(ui, |ui| match view {
                View::Home => self.home(ui, compact, actions),
                View::Search => self.search(ui, compact, actions),
                View::Library => {
                    Frame::NONE.inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| self.library(ui, true, actions));
                }
                View::Collection(ci) => self.collection_view(ui, ci, compact, actions),
            });
    }

    fn home(&mut self, ui: &mut Ui, compact: bool, actions: &mut Vec<Action>) {
        let full = ui.max_rect();
        let tint = self
            .player
            .current()
            .map(|t| self.cat.tracks[t].cover.base)
            .unwrap_or(SURFACE_HI);
        gradient(ui.painter(), Rect::from_min_size(full.min, vec2(full.width(), 320.0)), tint.gamma_multiply(0.9), SURFACE_OR_BG(compact));

        let pad = if compact { 14 } else { 22 };
        Frame::NONE.inner_margin(Margin::symmetric(pad, 16)).show(ui, |ui| {
            if compact {
                ui.horizontal(|ui| {
                    avatar(ui, "MF", 32.0);
                    ui.add_space(4.0);
                    for (i, l) in ["Tutto", "Musica", "Podcast"].iter().enumerate() {
                        if chip(ui, l, self.home_filter == i).clicked() {
                            self.home_filter = i;
                        }
                    }
                });
            } else {
                ui.horizontal(|ui| {
                    for (i, l) in ["Tutto", "Musica", "Podcast"].iter().enumerate() {
                        if chip(ui, l, self.home_filter == i).clicked() {
                            self.home_filter = i;
                        }
                    }
                });
            }
            ui.add_space(14.0);
            ui.label(egui::RichText::new(greeting()).size(if compact { 22.0 } else { 30.0 }).strong());
            ui.add_space(12.0);

            // Quick picks grid
            let picks: Vec<usize> = (0..self.cat.collections.len())
                .filter(|&i| self.cat.collections[i].kind != Kind::Artist)
                .take(8)
                .collect();
            let w = ui.available_width();
            let cols = if compact { 2 } else { ((w / 280.0) as usize).clamp(2, 4) };
            let gap = 8.0;
            let tile_w = (w - gap * (cols as f32 - 1.0)) / cols as f32;
            let tile_h = if compact { 56.0 } else { 64.0 };
            for row in picks.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for &ci in row {
                        let playing = self.is_source_playing(ci);
                        let (open, play) = quick_tile(ui, &self.cat.collections[ci], vec2(tile_w, tile_h), playing);
                        if play {
                            actions.push(Action::PlayCollection(ci, usize::MAX));
                        } else if open {
                            actions.push(Action::Open(ci));
                        }
                    }
                });
                ui.add_space(gap - ui.spacing().item_spacing.y);
            }

            let playlists: Vec<usize> = self.indices(Kind::Playlist);
            let albums: Vec<usize> = self.indices(Kind::Album);
            let artists: Vec<usize> = self.indices(Kind::Artist);
            self.shelf(ui, "Fatti per te", &playlists, compact, actions);
            self.shelf(ui, "Album del momento", &albums, compact, actions);
            self.shelf(ui, "I tuoi artisti preferiti", &artists, compact, actions);
            let mut recent = albums.clone();
            recent.reverse();
            self.shelf(ui, "Ascoltati di recente", &recent, compact, actions);
            ui.add_space(24.0);
        });
    }

    fn indices(&self, kind: Kind) -> Vec<usize> {
        (0..self.cat.collections.len()).filter(|&i| self.cat.collections[i].kind == kind).collect()
    }

    fn shelf(&self, ui: &mut Ui, title: &str, items: &[usize], compact: bool, actions: &mut Vec<Action>) {
        ui.add_space(22.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(title).size(if compact { 19.0 } else { 22.0 }).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new("Mostra tutto").color(TEXT_DIM).small().strong());
            });
        });
        ui.add_space(6.0);
        let card_w = if compact { 140.0 } else { 180.0 };
        egui::ScrollArea::horizontal()
            .id_salt(("shelf", title))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = if compact { 12.0 } else { 4.0 };
                    for &ci in items {
                        let (open, play) = collection_card(ui, &self.cat.collections[ci], card_w, compact, self.is_source_playing(ci));
                        if play {
                            actions.push(Action::PlayCollection(ci, usize::MAX));
                        } else if open {
                            actions.push(Action::Open(ci));
                        }
                    }
                });
            });
    }

    fn search(&mut self, ui: &mut Ui, compact: bool, actions: &mut Vec<Action>) {
        let pad = if compact { 14 } else { 22 };
        Frame::NONE.inner_margin(Margin::symmetric(pad, 16)).show(ui, |ui| {
            if compact {
                ui.label(egui::RichText::new("Cerca").size(24.0).strong());
                ui.add_space(10.0);
                let w = ui.available_width();
                self.search_box(ui, w);
                ui.add_space(14.0);
            }
            let q = self.query.trim().to_lowercase();
            if q.is_empty() {
                ui.label(egui::RichText::new("Sfoglia tutto").size(20.0).strong());
                ui.add_space(10.0);
                let w = ui.available_width();
                let cols = if compact { 2 } else { ((w / 210.0) as usize).clamp(2, 6) };
                let gap = 14.0;
                let tw = (w - gap * (cols as f32 - 1.0)) / cols as f32;
                let th = if compact { 96.0 } else { tw * 0.6 };
                for row in self.cat.genres.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for g in row {
                            genre_tile(ui, g.name, g.color, vec2(tw, th));
                        }
                    });
                    ui.add_space(gap - ui.spacing().item_spacing.y);
                }
                return;
            }

            let tracks: Vec<usize> = (0..self.cat.tracks.len())
                .filter(|&i| {
                    let t = &self.cat.tracks[i];
                    t.title.to_lowercase().contains(&q) || t.artist.to_lowercase().contains(&q) || t.album.to_lowercase().contains(&q)
                })
                .collect();
            let cols: Vec<usize> = (0..self.cat.collections.len())
                .filter(|&i| {
                    let c = &self.cat.collections[i];
                    c.name.to_lowercase().contains(&q) || c.owner.to_lowercase().contains(&q)
                })
                .collect();

            if tracks.is_empty() && cols.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(format!("Nessun risultato per \"{}\"", self.query.trim())).size(20.0).strong());
                    ui.label(egui::RichText::new("Controlla l'ortografia o prova con altre parole.").color(TEXT_DIM));
                });
                return;
            }
            if !tracks.is_empty() {
                ui.label(egui::RichText::new("Brani").size(20.0).strong());
                ui.add_space(6.0);
                for &t in tracks.iter().take(10) {
                    let cur = self.player.current() == Some(t);
                    let r = track_row(ui, &self.cat.tracks[t], None, cur, self.liked.contains(&t), compact);
                    if r.clicked() {
                        self.player.queue = tracks.clone();
                        self.player.pos = tracks.iter().position(|&x| x == t).unwrap_or(0);
                        self.player.source = None;
                        self.player.elapsed = 0.0;
                        self.player.playing = true;
                    }
                }
            }
            if !cols.is_empty() {
                self.shelf(ui, "Playlist, album e artisti", &cols, compact, actions);
            }
        });
    }

    fn collection_view(&mut self, ui: &mut Ui, ci: usize, compact: bool, actions: &mut Vec<Action>) {
        let col = self.cat.collections[ci].clone();
        let full = ui.max_rect();
        let header_h = if compact { 360.0 } else { 300.0 };
        gradient(ui.painter(), Rect::from_min_size(full.min, vec2(full.width(), header_h + 140.0)), col.cover.base.lerp_to_gamma(col.cover.a, 0.25), SURFACE_OR_BG(compact));

        let total: u32 = col.tracks.iter().map(|&t| self.cat.tracks[t].secs).sum();
        let pad = if compact { 16 } else { 24 };
        Frame::NONE.inner_margin(Margin::symmetric(pad, 18)).show(ui, |ui| {
            if compact {
                if circle_icon_button(ui, Icon::Back, 32.0, true).clicked() {
                    self.view = self.history.pop().unwrap_or(View::Home);
                }
                let side = (ui.available_width() * 0.62).min(260.0);
                ui.vertical_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
                    paint_shadow(ui.painter(), r);
                    draw_collection_cover(ui.painter(), r, &col);
                });
                ui.add_space(14.0);
                ui.label(egui::RichText::new(&col.name).size(24.0).strong());
                ui.label(egui::RichText::new(&col.description).color(TEXT_DIM));
                ui.label(egui::RichText::new(format!("{} · {} brani, {}", col.owner, col.tracks.len(), fmt_long(total))).small().color(TEXT_DIM));
            } else {
                ui.horizontal(|ui| {
                    let side = 210.0;
                    let (r, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
                    paint_shadow(ui.painter(), r);
                    draw_collection_cover(ui.painter(), r, &col);
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.add_space(side - 120.0);
                        ui.label(egui::RichText::new(col.kind.label()).small().strong());
                        let size = if col.name.len() > 16 { 48.0 } else { 68.0 };
                        ui.label(egui::RichText::new(&col.name).size(size).strong());
                        ui.label(egui::RichText::new(&col.description).color(TEXT_DIM));
                        ui.label(egui::RichText::new(format!("{} · {} brani, {}", col.owner, col.tracks.len(), fmt_long(total))).strong());
                    });
                });
            }

            ui.add_space(18.0);
            ui.horizontal(|ui| {
                let playing = self.is_source_playing(ci);
                if play_circle(ui, if compact { 52.0 } else { 58.0 }, playing).clicked() {
                    actions.push(Action::PlayCollection(ci, usize::MAX));
                }
                ui.add_space(10.0);
                let shuffle_col = if self.player.shuffle { ACCENT } else { TEXT_DIM };
                if icon_button(ui, Icon::Shuffle, 34.0, shuffle_col).clicked() {
                    self.player.shuffle = !self.player.shuffle;
                }
                icon_button(ui, Icon::Plus, 34.0, TEXT_DIM);
                icon_button(ui, Icon::More, 34.0, TEXT_DIM);
            });
            ui.add_space(14.0);

            if !compact {
                // column header
                let w = ui.available_width();
                let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
                let p = ui.painter();
                let f = FontId::proportional(13.0);
                p.text(pos2(r.left() + 16.0, r.center().y), Align2::LEFT_CENTER, "#", f.clone(), TEXT_DIM);
                p.text(pos2(r.left() + 52.0, r.center().y), Align2::LEFT_CENTER, "Titolo", f.clone(), TEXT_DIM);
                if w > 620.0 {
                    p.text(pos2(r.left() + w * 0.5, r.center().y), Align2::LEFT_CENTER, "Album", f.clone(), TEXT_DIM);
                }
                icons::paint(p, Icon::Clock, Rect::from_center_size(pos2(r.right() - 36.0, r.center().y), vec2(18.0, 18.0)), TEXT_DIM);
                p.line_segment([pos2(r.left(), r.bottom()), pos2(r.right(), r.bottom())], Stroke::new(1.0, SURFACE_HOVER));
                ui.add_space(6.0);
            }

            for (i, &t) in col.tracks.iter().enumerate() {
                let cur = self.player.source == Some(ci) && self.player.current() == Some(t);
                let liked = self.liked.contains(&t);
                let r = track_row(ui, &self.cat.tracks[t], Some(i + 1), cur, liked, compact);
                let heart_hit = r.interact_pointer_pos().is_some_and(|p| p.x > r.rect.right() - 110.0 && p.x < r.rect.right() - 70.0);
                if r.clicked() && heart_hit && !compact {
                    actions.push(Action::Like(t));
                } else if r.clicked() || r.double_clicked() {
                    actions.push(Action::PlayCollection(ci, i));
                }
            }
            ui.add_space(30.0);
        });
    }

    // ---------------------------------------------------------------- players

    fn player_bar(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let rect = ui.max_rect();
        let left_w = (rect.width() * 0.3).min(360.0);
        let right_w = left_w;
        let left = Rect::from_min_size(rect.min, vec2(left_w, rect.height()));
        let center = Rect::from_min_max(pos2(rect.left() + left_w, rect.top()), pos2(rect.right() - right_w, rect.bottom()));
        let right = Rect::from_min_max(pos2(rect.right() - right_w, rect.top()), rect.max);

        // left: now playing
        if let Some(t) = self.player.current() {
            let track = self.cat.tracks[t].clone();
            let cover_r = Rect::from_min_size(pos2(left.left(), left.center().y - 30.0), vec2(60.0, 60.0));
            draw_cover(ui.painter(), cover_r, track.cover, 6.0, None);
            let tx = cover_r.right() + 12.0;
            let tw = left.right() - tx - 48.0;
            paint_trunc(ui.painter(), pos2(tx, left.center().y - 10.0), &track.title, FontId::proportional(14.5), TEXT, tw, Align2::LEFT_CENTER);
            paint_trunc(ui.painter(), pos2(tx, left.center().y + 11.0), &track.artist, FontId::proportional(12.5), TEXT_DIM, tw, Align2::LEFT_CENTER);
            let liked = self.liked.contains(&t);
            let hr = Rect::from_center_size(pos2(left.right() - 26.0, left.center().y), vec2(30.0, 30.0));
            if heart_button(ui, hr, liked, ui.scope_id().with("bar_heart")).clicked() {
                actions.push(Action::Like(t));
            }
        }

        // center: controls + seek bar
        let cy = center.top() + 24.0;
        let cx = center.center().x;
        let btn = |ui: &mut Ui, icon: Icon, x: f32, size: f32, col: Color32, id: &str| -> bool {
            let r = Rect::from_center_size(pos2(cx + x, cy), vec2(size, size));
            let resp = ui.interact(r, ui.scope_id().with(id), Sense::click());
            let col = if resp.hovered() && col == TEXT_DIM { TEXT } else { col };
            icons::paint(ui.painter(), icon, r.shrink(size * 0.12), col);
            resp.clicked()
        };
        let shuffle_c = if self.player.shuffle { ACCENT } else { TEXT_DIM };
        let repeat_c = if self.player.repeat { ACCENT } else { TEXT_DIM };
        if btn(ui, Icon::Shuffle, -96.0, 24.0, shuffle_c, "shuffle") {
            self.player.shuffle = !self.player.shuffle;
        }
        if btn(ui, Icon::Prev, -50.0, 26.0, TEXT_DIM, "prev") {
            actions.push(Action::Prev);
        }
        {
            let r = Rect::from_center_size(pos2(cx, cy), vec2(36.0, 36.0));
            let resp = ui.interact(r, ui.scope_id().with("play"), Sense::click());
            let rad = if resp.hovered() { 18.5 } else { 17.0 };
            ui.painter().circle_filled(r.center(), rad, TEXT);
            let ic = if self.player.playing { Icon::Pause } else { Icon::Play };
            icons::paint(ui.painter(), ic, r.shrink(9.0).translate(vec2(if self.player.playing { 0.0 } else { 1.0 }, 0.0)), BG);
            if resp.clicked() {
                actions.push(Action::Toggle);
            }
        }
        if btn(ui, Icon::Next, 50.0, 26.0, TEXT_DIM, "next") {
            actions.push(Action::Next);
        }
        if btn(ui, Icon::Repeat, 96.0, 24.0, repeat_c, "repeat") {
            self.player.repeat = !self.player.repeat;
        }

        let total = self.player.current().map(|t| self.cat.tracks[t].secs).unwrap_or(0) as f32;
        let bar_w = (center.width() - 120.0).clamp(120.0, 600.0);
        let by = center.bottom() - 14.0;
        let bar = Rect::from_center_size(pos2(cx, by), vec2(bar_w, 14.0));
        let font = FontId::proportional(11.5);
        ui.painter().text(pos2(bar.left() - 10.0, by), Align2::RIGHT_CENTER, fmt_time(self.player.elapsed as u32), font.clone(), TEXT_DIM);
        ui.painter().text(pos2(bar.right() + 10.0, by), Align2::LEFT_CENTER, fmt_time(total as u32), font, TEXT_DIM);
        let frac = if total > 0.0 { self.player.elapsed / total } else { 0.0 };
        if let Some(f) = seek_bar(ui, bar, frac, ui.scope_id().with("seek")) {
            self.player.elapsed = f * total;
        }

        // right: queue + volume
        let vy = right.center().y;
        let vol_bar = Rect::from_min_max(pos2(right.right() - 110.0, vy - 7.0), pos2(right.right() - 6.0, vy + 7.0));
        let vr = Rect::from_center_size(pos2(vol_bar.left() - 20.0, vy), vec2(24.0, 24.0));
        let vresp = ui.interact(vr, ui.scope_id().with("mute"), Sense::click());
        let vol_icon = if self.player.muted || self.player.volume == 0.0 { Icon::Mute } else { Icon::Volume };
        icons::paint(ui.painter(), vol_icon, vr, if vresp.hovered() { TEXT } else { TEXT_DIM });
        if vresp.clicked() {
            self.player.muted = !self.player.muted;
        }
        let shown = if self.player.muted { 0.0 } else { self.player.volume };
        if let Some(v) = seek_bar(ui, vol_bar, shown, ui.scope_id().with("vol")) {
            self.player.volume = v;
            self.player.muted = false;
        }
        let qr = Rect::from_center_size(pos2(vr.left() - 24.0, vy), vec2(22.0, 22.0));
        let qresp = ui.interact(qr, ui.scope_id().with("queue_btn"), Sense::click());
        let qc = if self.queue_panel { ACCENT } else if qresp.hovered() { TEXT } else { TEXT_DIM };
        icons::paint(ui.painter(), Icon::Queue, qr, qc);
        if qresp.clicked() {
            self.queue_panel = !self.queue_panel;
        }
    }

    fn mini_player(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let Some(t) = self.player.current() else { return };
        let track = self.cat.tracks[t].clone();
        let rect = ui.max_rect();
        let bg = track.cover.base.lerp_to_gamma(BG, 0.25);
        let resp = ui.interact(rect, ui.scope_id().with("mini"), Sense::click());
        ui.painter().rect_filled(rect, 8.0, bg);
        let cover_r = Rect::from_min_size(rect.min + vec2(8.0, 8.0), vec2(rect.height() - 16.0, rect.height() - 16.0));
        draw_cover(ui.painter(), cover_r, track.cover, 5.0, None);
        let tx = cover_r.right() + 10.0;
        let tw = rect.right() - tx - 96.0;
        paint_trunc(ui.painter(), pos2(tx, rect.center().y - 9.0), &track.title, FontId::proportional(14.0), TEXT, tw, Align2::LEFT_CENTER);
        paint_trunc(ui.painter(), pos2(tx, rect.center().y + 10.0), &track.artist, FontId::proportional(12.5), TEXT_DIM, tw, Align2::LEFT_CENTER);

        let pr = Rect::from_center_size(pos2(rect.right() - 30.0, rect.center().y), vec2(40.0, 40.0));
        let presp = ui.interact(pr, ui.scope_id().with("mini_play"), Sense::click());
        icons::paint(ui.painter(), if self.player.playing { Icon::Pause } else { Icon::Play }, pr.shrink(8.0), TEXT);
        let hr = Rect::from_center_size(pos2(rect.right() - 74.0, rect.center().y), vec2(34.0, 34.0));
        let hresp = heart_button(ui, hr, self.liked.contains(&t), ui.scope_id().with("mini_heart"));

        // progress line
        let total = track.secs as f32;
        let frac = (self.player.elapsed / total).clamp(0.0, 1.0);
        let line = Rect::from_min_max(pos2(rect.left() + 8.0, rect.bottom() - 3.0), pos2(rect.right() - 8.0, rect.bottom() - 1.0));
        ui.painter().rect_filled(line, 1.0, Color32::from_white_alpha(50));
        ui.painter().rect_filled(Rect::from_min_size(line.min, vec2(line.width() * frac, line.height())), 1.0, TEXT);

        if presp.clicked() {
            actions.push(Action::Toggle);
        } else if hresp.clicked() {
            actions.push(Action::Like(t));
        } else if resp.clicked() {
            self.now_playing_open = true;
        }
    }

    fn full_player(&mut self, ui: &mut Ui, top_inset: f32, actions: &mut Vec<Action>) {
        let Some(t) = self.player.current() else {
            self.now_playing_open = false;
            return;
        };
        let track = self.cat.tracks[t].clone();
        let rect = ui.max_rect();
        gradient(ui.painter(), rect, track.cover.base.lerp_to_gamma(track.cover.a, 0.2), BG);

        let m = 22.0;
        let inner = Rect::from_min_max(rect.min + vec2(m, m * 0.5 + top_inset), rect.max - vec2(m, m));
        ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            ui.horizontal(|ui| {
                if icon_button(ui, Icon::ChevronDown, 32.0, TEXT).clicked() {
                    self.now_playing_open = false;
                }
                let src = self.player.source.map(|s| self.cat.collections[s].name.clone()).unwrap_or_else(|| "Ricerca".into());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    icon_button(ui, Icon::More, 32.0, TEXT);
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("IN RIPRODUZIONE DA").size(10.5).color(TEXT_DIM));
                        ui.label(egui::RichText::new(src).strong().size(13.0));
                    });
                });
            });
            ui.add_space(20.0);
            let w = ui.available_width();
            let side = w.min(ui.available_height() - 260.0).max(120.0);
            ui.vertical_centered(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
                paint_shadow(ui.painter(), r);
                draw_cover(ui.painter(), r, track.cover, 10.0, Some(&track.album));
            });
            ui.add_space(24.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(w - 50.0);
                    ui.add(egui::Label::new(egui::RichText::new(&track.title).size(22.0).strong()).truncate());
                    ui.label(egui::RichText::new(&track.artist).color(TEXT_DIM).size(15.0));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (hr, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                    if heart_button(ui, hr, self.liked.contains(&t), ui.scope_id().with("fp_heart")).clicked() {
                        actions.push(Action::Like(t));
                    }
                });
            });
            ui.add_space(14.0);
            let (bar, _) = ui.allocate_exact_size(vec2(w, 18.0), Sense::hover());
            let total = track.secs as f32;
            if let Some(f) = seek_bar(ui, bar, self.player.elapsed / total, ui.scope_id().with("fp_seek")) {
                self.player.elapsed = f * total;
            }
            let (tr, _) = ui.allocate_exact_size(vec2(w, 16.0), Sense::hover());
            let f = FontId::proportional(11.5);
            ui.painter().text(tr.left_center(), Align2::LEFT_CENTER, fmt_time(self.player.elapsed as u32), f.clone(), TEXT_DIM);
            ui.painter().text(tr.right_center(), Align2::RIGHT_CENTER, format!("-{}", fmt_time(track.secs.saturating_sub(self.player.elapsed as u32))), f, TEXT_DIM);
            ui.add_space(10.0);

            let (cr, _) = ui.allocate_exact_size(vec2(w, 72.0), Sense::hover());
            let cy = cr.center().y;
            let slots = [cr.left() + 16.0, cr.left() + w * 0.27, cr.center().x, cr.right() - w * 0.27, cr.right() - 16.0];
            let hit = |ui: &mut Ui, x: f32, size: f32, icon: Icon, col: Color32, id: &str| {
                let r = Rect::from_center_size(pos2(x, cy), vec2(size, size));
                let resp = ui.interact(r, ui.scope_id().with(id), Sense::click());
                icons::paint(ui.painter(), icon, r, col);
                resp.clicked()
            };
            if hit(ui, slots[0], 28.0, Icon::Shuffle, if self.player.shuffle { ACCENT } else { TEXT }, "fp_sh") {
                self.player.shuffle = !self.player.shuffle;
            }
            if hit(ui, slots[1], 38.0, Icon::Prev, TEXT, "fp_prev") {
                actions.push(Action::Prev);
            }
            {
                let r = Rect::from_center_size(pos2(slots[2], cy), vec2(68.0, 68.0));
                let resp = ui.interact(r, ui.scope_id().with("fp_play"), Sense::click());
                ui.painter().circle_filled(r.center(), 34.0, TEXT);
                let ic = if self.player.playing { Icon::Pause } else { Icon::Play };
                icons::paint(ui.painter(), ic, r.shrink(18.0).translate(vec2(if self.player.playing { 0.0 } else { 2.0 }, 0.0)), BG);
                if resp.clicked() {
                    actions.push(Action::Toggle);
                }
            }
            if hit(ui, slots[3], 38.0, Icon::Next, TEXT, "fp_next") {
                actions.push(Action::Next);
            }
            if hit(ui, slots[4], 28.0, Icon::Repeat, if self.player.repeat { ACCENT } else { TEXT }, "fp_rep") {
                self.player.repeat = !self.player.repeat;
            }
        });
    }
}

impl eframe::App for ScalifyApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.tick(&ctx);

        if ctx.input(|i| i.key_pressed(egui::Key::Space)) && !ctx.egui_wants_keyboard_input() {
            self.apply_action(Action::Toggle);
        }

        let width = ui.max_rect().width();
        if width < MOBILE_BREAKPOINT {
            self.mobile(ui);
        } else {
            self.now_playing_open = false;
            self.desktop(ui);
        }
    }
}

// -------------------------------------------------------------------- helpers

#[allow(non_snake_case)]
fn SURFACE_OR_BG(compact: bool) -> Color32 {
    if compact { BG } else { SURFACE }
}

fn view_key(v: View) -> usize {
    match v {
        View::Home => 0,
        View::Search => 1,
        View::Library => 2,
        View::Collection(i) => 100 + i,
    }
}

fn card_frame() -> Frame {
    Frame::NONE.fill(SURFACE).corner_radius(10).inner_margin(Margin::same(12))
}

fn greeting() -> &'static str {
    "Bentornato"
}

fn fmt_long(secs: u32) -> String {
    let m = secs / 60;
    if m >= 60 { format!("circa {} h {} min", m / 60, m % 60) } else { format!("{} min {} s", m, secs % 60) }
}

fn trunc_galley(p: &Painter, text: &str, font: FontId, color: Color32, max_w: f32) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(text.to_owned(), TextFormat::simple(font, color));
    job.wrap = TextWrapping::truncate_at_width(max_w.max(10.0));
    p.layout_job(job)
}

fn paint_trunc(p: &Painter, pos: Pos2, text: &str, font: FontId, color: Color32, max_w: f32, align: Align2) {
    let g = trunc_galley(p, text, font, color, max_w);
    let r = align.anchor_size(pos, g.size());
    p.galley(r.min, g, color);
}

fn gradient(p: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    p.add(mesh);
}

fn paint_shadow(p: &Painter, r: Rect) {
    let shadow = egui::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(140) };
    p.add(shadow.as_shape(r, CornerRadius::same(8)));
}

/// Abstract procedural cover: base colour, two clipped blobs and a ring.
fn draw_cover(p: &Painter, r: Rect, c: Cover, radius: f32, label: Option<&str>) {
    p.rect_filled(r, radius, c.base);
    let clip = p.with_clip_rect(r.shrink(radius * 0.3).intersect(p.clip_rect()));
    let s = r.width();
    let f = |k: u32| ((c.seed >> k) & 0xff) as f32 / 255.0;
    clip.circle_filled(r.min + vec2(s * (0.15 + 0.7 * f(0)), s * (0.6 + 0.4 * f(8))), s * 0.45, c.a.gamma_multiply(0.85));
    clip.circle_filled(r.min + vec2(s * (0.6 + 0.4 * f(16)), s * (0.1 + 0.3 * f(24))), s * 0.28, c.b.gamma_multiply(0.8));
    clip.circle_stroke(r.min + vec2(s * (0.3 + 0.4 * f(4)), s * (0.3 + 0.3 * f(12))), s * 0.18, Stroke::new(s * 0.03, c.b.gamma_multiply(0.6)));
    if let Some(l) = label {
        if s > 90.0 {
            paint_trunc(p, r.left_bottom() + vec2(s * 0.07, -s * 0.07), l, FontId::new((s * 0.09).clamp(11.0, 30.0), FontFamily::Proportional), TEXT, s * 0.86, Align2::LEFT_BOTTOM);
        }
    }
}

fn draw_collection_cover(p: &Painter, r: Rect, col: &Collection) {
    match col.kind {
        Kind::Artist => {
            let c = col.cover;
            p.circle_filled(r.center(), r.width() / 2.0, c.base);
            p.circle_filled(r.center() + vec2(0.0, r.width() * 0.08), r.width() * 0.34, c.a.gamma_multiply(0.85));
            p.circle_filled(r.center() - vec2(0.0, r.width() * 0.16), r.width() * 0.16, c.b.gamma_multiply(0.9));
            let initials: String = col.name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect();
            p.text(r.center() + vec2(0.0, r.width() * 0.22), Align2::CENTER_CENTER, initials, FontId::proportional(r.width() * 0.14), TEXT);
        }
        Kind::Playlist => draw_cover(p, r, col.cover, 6.0, Some(&col.name)),
        Kind::Album => draw_cover(p, r, col.cover, 6.0, None),
    }
}

fn logo(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(118.0, 34.0), Sense::hover());
    let p = ui.painter();
    let c = pos2(r.left() + 17.0, r.center().y);
    p.circle_filled(c, 16.0, ACCENT);
    // three stacked "scale" bars
    for (i, h) in [8.0, 14.0, 10.0].into_iter().enumerate() {
        let x = c.x - 6.0 + i as f32 * 6.0;
        p.rect_filled(Rect::from_center_size(pos2(x, c.y), vec2(3.5, h)), 1.5, BG);
    }
    p.text(pos2(c.x + 24.0, c.y), Align2::LEFT_CENTER, "Scalify", FontId::proportional(19.0), TEXT);
}

fn avatar(ui: &mut Ui, initials: &str, size: f32) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    ui.painter().circle_filled(r.center(), size / 2.0, Color32::from_rgb(0x6A, 0x4C, 0x93));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, initials, FontId::proportional(size * 0.38), TEXT);
    resp
}

fn pill_button(ui: &mut Ui, text: &str, inverted: bool) -> Response {
    let font = FontId::proportional(13.5);
    let g = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), BG);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 32.0, 34.0), Sense::click());
    let (bg, fg) = if inverted { (TEXT, BG) } else { (SURFACE_HI, TEXT) };
    let bg = if resp.hovered() { bg.gamma_multiply(0.9) } else { bg };
    ui.painter().rect_filled(r, 17.0, bg);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, font, fg);
    resp
}

fn chip(ui: &mut Ui, text: &str, on: bool) -> Response {
    let font = FontId::proportional(13.5);
    let g = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), TEXT);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 26.0, 32.0), Sense::click());
    let bg = if on { ACCENT } else if resp.hovered() { SURFACE_HOVER } else { SURFACE_HI };
    ui.painter().rect_filled(r, 16.0, bg);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, font, if on { BG } else { TEXT });
    resp
}

fn icon_button(ui: &mut Ui, icon: Icon, size: f32, color: Color32) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let col = if resp.hovered() && color == TEXT_DIM { TEXT } else { color };
    icons::paint(ui.painter(), icon, r.shrink(size * 0.15), col);
    resp
}

fn circle_icon_button(ui: &mut Ui, icon: Icon, size: f32, enabled: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), if enabled { Sense::click() } else { Sense::hover() });
    let bg = if resp.hovered() && enabled { SURFACE_HOVER } else { SURFACE_HI };
    ui.painter().circle_filled(r.center(), size / 2.0, bg);
    icons::paint(ui.painter(), icon, r.shrink(size * 0.25), if enabled { TEXT } else { TEXT_DIM.gamma_multiply(0.6) });
    resp
}

fn play_circle(ui: &mut Ui, size: f32, playing: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    paint_play_circle(ui.painter(), r, playing, resp.hovered());
    resp
}

fn paint_play_circle(p: &Painter, r: Rect, playing: bool, hovered: bool) {
    let rad = r.width() / 2.0 * if hovered { 1.05 } else { 1.0 };
    p.circle_filled(r.center() + vec2(0.0, 3.0), rad, Color32::from_black_alpha(90));
    p.circle_filled(r.center(), rad, if hovered { ACCENT_HI } else { ACCENT });
    let ic = if playing { Icon::Pause } else { Icon::Play };
    let nudge = if playing { 0.0 } else { r.width() * 0.03 };
    icons::paint(p, ic, r.shrink(r.width() * 0.28).translate(vec2(nudge, 0.0)), BG);
}

fn heart_button(ui: &mut Ui, r: Rect, liked: bool, id: egui::Id) -> Response {
    let resp = ui.interact(r, id, Sense::click());
    let (icon, col) = if liked { (Icon::HeartFilled, ACCENT) } else { (Icon::Heart, if resp.hovered() { TEXT } else { TEXT_DIM }) };
    icons::paint(ui.painter(), icon, r.shrink(r.width() * 0.18), col);
    resp
}

/// Thin horizontal slider. Returns the new fraction while dragged/clicked.
fn seek_bar(ui: &mut Ui, rect: Rect, frac: f32, id: egui::Id) -> Option<f32> {
    let resp = ui.interact(rect, id, Sense::click_and_drag());
    let frac = frac.clamp(0.0, 1.0);
    let line = Rect::from_center_size(rect.center(), vec2(rect.width(), 4.0));
    let p = ui.painter();
    p.rect_filled(line, 2.0, Color32::from_white_alpha(45));
    let active = resp.hovered() || resp.dragged();
    let fill = Rect::from_min_size(line.min, vec2(line.width() * frac, line.height()));
    p.rect_filled(fill, 2.0, if active { ACCENT } else { TEXT });
    if active {
        p.circle_filled(pos2(fill.right(), line.center().y), 6.0, TEXT);
    }
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            return Some(((pos.x - line.left()) / line.width()).clamp(0.0, 1.0));
        }
    }
    None
}

fn library_row(ui: &mut Ui, col: &Collection, selected: bool, playing: bool) -> Response {
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(w, 64.0), Sense::click());
    let p = ui.painter();
    if selected {
        p.rect_filled(r, 6.0, SURFACE_HI);
    } else if resp.hovered() {
        p.rect_filled(r, 6.0, SURFACE_HOVER.gamma_multiply(0.6));
    }
    let cr = Rect::from_min_size(r.min + vec2(6.0, 6.0), vec2(52.0, 52.0));
    draw_collection_cover(p, cr, col);
    let tx = cr.right() + 12.0;
    let tw = r.right() - tx - 30.0;
    let title_col = if playing { ACCENT } else { TEXT };
    paint_trunc(p, pos2(tx, r.center().y - 10.0), &col.name, FontId::proportional(14.5), title_col, tw, Align2::LEFT_CENTER);
    let sub = format!("{} · {}", col.kind.label(), col.owner);
    paint_trunc(p, pos2(tx, r.center().y + 11.0), &sub, FontId::proportional(12.5), TEXT_DIM, tw, Align2::LEFT_CENTER);
    if col.pinned {
        p.circle_filled(pos2(r.right() - 14.0, r.center().y), 3.5, ACCENT);
    }
    if playing {
        equalizer(p, Rect::from_center_size(pos2(r.right() - 28.0, r.center().y), vec2(14.0, 14.0)), ui.ctx().input(|i| i.time));
    }
    resp
}

fn equalizer(p: &Painter, r: Rect, time: f64) {
    for i in 0..3 {
        let h = (0.35 + 0.65 * (((time * 6.0 + i as f64 * 1.7).sin() * 0.5 + 0.5) as f32)) * r.height();
        let x = r.left() + i as f32 * r.width() / 3.0;
        p.rect_filled(Rect::from_min_max(pos2(x, r.bottom() - h), pos2(x + r.width() / 4.0, r.bottom())), 1.0, ACCENT);
    }
}

/// Returns (open_clicked, play_clicked).
fn quick_tile(ui: &mut Ui, col: &Collection, size: egui::Vec2, playing: bool) -> (bool, bool) {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let bg = if resp.hovered() { Color32::from_white_alpha(38) } else { Color32::from_white_alpha(20) };
    p.rect_filled(r, 6.0, bg);
    let cr = Rect::from_min_size(r.min, vec2(size.y, size.y));
    draw_cover(p, cr, col.cover, 6.0, None);
    // square-off the right edge of the cover
    let tx = cr.right() + 12.0;
    let show_play = resp.hovered() || playing;
    let tw = r.right() - tx - if show_play && size.x > 200.0 { 56.0 } else { 10.0 };
    paint_trunc(p, pos2(tx, r.center().y), &col.name, FontId::proportional(14.0), TEXT, tw, Align2::LEFT_CENTER);
    let mut play = false;
    if show_play && size.x > 200.0 {
        let pr = Rect::from_center_size(pos2(r.right() - 26.0, r.center().y), vec2(36.0, 36.0));
        let presp = ui.interact(pr, resp.id.with("play"), Sense::click());
        paint_play_circle(ui.painter(), pr, playing, presp.hovered());
        play = presp.clicked();
    } else if playing {
        equalizer(p, Rect::from_center_size(pos2(r.right() - 18.0, r.center().y), vec2(12.0, 12.0)), ui.ctx().input(|i| i.time));
    }
    (resp.clicked() && !play, play)
}

/// Returns (open_clicked, play_clicked).
fn collection_card(ui: &mut Ui, col: &Collection, w: f32, compact: bool, playing: bool) -> (bool, bool) {
    let pad = if compact { 0.0 } else { 12.0 };
    let h = w + 58.0 + if compact { -8.0 } else { 6.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(w + 2.0 * pad, h), Sense::click());
    let p = ui.painter();
    if resp.hovered() && !compact {
        p.rect_filled(r, 8.0, SURFACE_HI);
    }
    let cr = Rect::from_min_size(r.min + vec2(pad, pad), vec2(w, w));
    if col.kind != Kind::Artist {
        paint_shadow(p, cr.shrink(4.0));
    }
    draw_collection_cover(p, cr, col);
    let ty = cr.bottom() + 10.0;
    paint_trunc(p, pos2(cr.left(), ty), &col.name, FontId::proportional(14.5), TEXT, w, Align2::LEFT_TOP);
    let sub = if col.kind == Kind::Artist { "Artista".to_string() } else { format!("{} · {}", col.kind.label(), col.owner) };
    paint_trunc(p, pos2(cr.left(), ty + 21.0), &sub, FontId::proportional(12.5), TEXT_DIM, w, Align2::LEFT_TOP);

    let mut play = false;
    if !compact && (resp.hovered() || playing) {
        let t = ui.ctx().animate_bool(resp.id.with("anim"), resp.hovered() || playing);
        let pr = Rect::from_center_size(cr.right_bottom() - vec2(32.0, 32.0 - 8.0 * (1.0 - t)), vec2(46.0, 46.0));
        let presp = ui.interact(pr, resp.id.with("play"), Sense::click());
        paint_play_circle(&ui.painter().with_clip_rect(ui.clip_rect()), pr, playing, presp.hovered());
        play = presp.clicked();
    }
    (resp.clicked() && !play, play)
}

fn genre_tile(ui: &mut Ui, name: &str, color: Color32, size: egui::Vec2) -> Response {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let col = if resp.hovered() { color.lerp_to_gamma(Color32::WHITE, 0.08) } else { color };
    p.rect_filled(r, 8.0, col);
    let clip = p.with_clip_rect(r.intersect(p.clip_rect()));
    // tilted decorative card in the corner
    let s = size.y * 0.55;
    let c = pos2(r.right() - s * 0.35, r.bottom() - s * 0.3);
    let (sin, cos) = 0.42_f32.sin_cos();
    let pts: Vec<Pos2> = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
        .iter()
        .map(|(x, y)| c + vec2(x * cos - y * sin, x * sin + y * cos) * s)
        .collect();
    clip.add(Shape::convex_polygon(pts, color.lerp_to_gamma(Color32::BLACK, 0.35), Stroke::NONE));
    clip.circle_filled(c, s * 0.18, color.lerp_to_gamma(Color32::WHITE, 0.4));
    paint_trunc(p, r.min + vec2(14.0, 12.0), name, FontId::proportional(19.0), TEXT, size.x - 28.0, Align2::LEFT_TOP);
    resp
}

fn track_row(ui: &mut Ui, t: &crate::data::Track, index: Option<usize>, current: bool, liked: bool, compact: bool) -> Response {
    let w = ui.available_width();
    let h = if compact { 60.0 } else { 56.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let p = ui.painter();
    if resp.hovered() && !compact {
        p.rect_filled(r, 6.0, Color32::from_white_alpha(14));
    }
    let mut x = r.left();
    if !compact {
        if let Some(i) = index {
            let c = pos2(x + 20.0, r.center().y);
            if resp.hovered() {
                icons::paint(p, Icon::Play, Rect::from_center_size(c, vec2(16.0, 16.0)), TEXT);
            } else if current {
                equalizer(p, Rect::from_center_size(c, vec2(14.0, 14.0)), ui.ctx().input(|i| i.time));
            } else {
                p.text(c, Align2::CENTER_CENTER, i.to_string(), FontId::proportional(14.0), TEXT_DIM);
            }
            x += 44.0;
        }
    }
    let cr = Rect::from_min_size(pos2(x + 4.0, r.center().y - 22.0), vec2(44.0, 44.0));
    draw_cover(p, cr, t.cover, 4.0, None);
    let tx = cr.right() + 12.0;
    let album_x = r.left() + w * 0.5;
    let show_album = !compact && w > 620.0;
    let tw = if show_album { album_x - tx - 16.0 } else { r.right() - tx - if compact { 50.0 } else { 120.0 } };
    paint_trunc(p, pos2(tx, r.center().y - 10.0), &t.title, FontId::proportional(14.5), if current { ACCENT } else { TEXT }, tw, Align2::LEFT_CENTER);
    paint_trunc(p, pos2(tx, r.center().y + 11.0), &t.artist, FontId::proportional(12.5), TEXT_DIM, tw, Align2::LEFT_CENTER);
    if show_album {
        paint_trunc(p, pos2(album_x, r.center().y), &t.album, FontId::proportional(13.5), TEXT_DIM, r.right() - album_x - 130.0, Align2::LEFT_CENTER);
    }
    if compact {
        icons::paint(p, Icon::More, Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(20.0, 20.0)), TEXT_DIM);
        if liked {
            icons::paint(p, Icon::HeartFilled, Rect::from_center_size(pos2(r.right() - 44.0, r.center().y), vec2(16.0, 16.0)), ACCENT);
        }
    } else {
        let hc = pos2(r.right() - 90.0, r.center().y);
        if liked {
            icons::paint(p, Icon::HeartFilled, Rect::from_center_size(hc, vec2(16.0, 16.0)), ACCENT);
        } else if resp.hovered() {
            icons::paint(p, Icon::Heart, Rect::from_center_size(hc, vec2(16.0, 16.0)), TEXT_DIM);
        }
        p.text(pos2(r.right() - 24.0, r.center().y), Align2::RIGHT_CENTER, fmt_time(t.secs), FontId::proportional(13.5), TEXT_DIM);
    }
    resp
}
