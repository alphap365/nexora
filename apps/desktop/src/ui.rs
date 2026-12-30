//! Rendering: the egui frame (sidebar, feed cards, article, account
//! window, toasts) for the desktop app. Visual language matches the
//! Android app: paper background, white rounded cards, ink text, red
//! accent, pill badges, hue placeholders behind publisher images.
//! State and logic live in `app.rs`.

use std::time::Duration;

use eframe::egui;
use nexora_core::models::Article;

use crate::app::{App, Msg};
use crate::net;
use crate::persist::config_dir;

// Shared design tokens (mirror apps/android/.../ui/theme/Color.kt).
const PAPER: egui::Color32 = egui::Color32::from_rgb(250, 250, 249);
const PAPER_DEEP: egui::Color32 = egui::Color32::from_rgb(240, 239, 236);
const PAPER_WHITE: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);
const INK: egui::Color32 = egui::Color32::from_rgb(17, 24, 39);
const INK_SOFT: egui::Color32 = egui::Color32::from_rgb(55, 65, 81);
const MUTED: egui::Color32 = egui::Color32::from_rgb(107, 114, 128);
const LINE: egui::Color32 = egui::Color32::from_rgb(229, 231, 235);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(199, 66, 43);

const TOPIC_TITLES: &[(&str, &str)] = &[
    ("top", "Latest dispatches"),
    ("world", "World"),
    ("tech", "Technology"),
    ("science", "Science"),
    ("business", "Business"),
    ("culture", "Culture"),
    ("saved", "Saved stories"),
];

pub fn apply_visuals(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = PAPER;
    visuals.window_fill = PAPER_WHITE;
    visuals.override_text_color = Some(INK);
    visuals.hyperlink_color = ACCENT;
    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, PAPER_WHITE);
    visuals.widgets.inactive.bg_fill = PAPER_WHITE;
    visuals.widgets.inactive.weak_bg_fill = PAPER_WHITE;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, LINE);
    visuals.widgets.hovered.bg_fill = PAPER_WHITE;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, MUTED);
    visuals.widgets.active.bg_fill = INK;
    ctx.set_visuals(visuals);
}

fn card_frame() -> egui::Frame {
    egui::Frame::none()
        .fill(PAPER_WHITE)
        .rounding(egui::Rounding::same(14.0))
        .stroke(egui::Stroke::new(1.0_f32, LINE))
        .inner_margin(egui::Margin::same(14.0))
        .shadow(egui::Shadow {
            offset: egui::vec2(0.0, 2.0),
            blur: 16.0,
            spread: 0.0,
            color: egui::Color32::from_rgba_unmultiplied(17, 24, 39, 22),
        })
}

/// Relative timestamp like Android's TimeFormat ("5 min ago", "3 h ago",
/// "Dec 25"); falls back to the raw string.
fn fmt_time(published_at: &str) -> String {
    let Some(dt) = nexora_core::store::published_unix(published_at) else {
        return published_at.to_string();
    };
    let age = nexora_core::store::now_unix() - dt;
    if age < 90 {
        "just now".to_string()
    } else if age < 3600 {
        format!("{} min ago", age / 60)
    } else if age < 86_400 {
        format!("{} h ago", age / 3600)
    } else if age < 604_800 {
        format!("{} d ago", age / 86_400)
    } else {
        published_at.chars().take(10).collect()
    }
}

/// Same hue derivation as Android's ArticleMedia placeholder.
fn hue_color(id: &str) -> egui::Color32 {
    let mut hash: i64 = 0;
    for c in id.chars() {
        hash = (hash * 31 + c as i64) % 360;
    }
    // HSV (s=0.18, v=0.93) -> RGB: calm near-white tint wash, mirroring
    // Android's softened ArticleMedia placeholders (no saturated blocks).
    let (s, v) = (0.18f32, 0.93f32);
    let c = v * s;
    let x = c * (1.0 - ((hash as f32) / 60.0 % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match hash / 60 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    egui::Color32::from_rgb(
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}

impl App {
    fn topic_title(&self) -> &'static str {
        TOPIC_TITLES
            .iter()
            .find(|(id, _)| *id == self.category)
            .map(|(_, t)| *t)
            .unwrap_or("Latest dispatches")
    }

    fn bookmark_button(&mut self, ui: &mut egui::Ui, article: &Article) {
        let saved = self.is_bookmarked(&article.id);
        let label = if saved { "Saved" } else { "Save" };
        if ui.button(label).clicked() {
            self.toggle_bookmark(article);
        }
    }

    /// Publisher image if decoded, otherwise the hue placeholder with
    /// the source initial — the same treatment as Android's ArticleMedia.
    fn article_image(&mut self, ui: &mut egui::Ui, article: &Article, size: egui::Vec2) {
        let texture = article
            .image
            .as_deref()
            .filter(|u| !u.is_empty())
            .and_then(|url| self.image_texture(url));
        let (rect, _resp) = ui.allocate_exact_size(size, egui::Sense::hover());
        let painter = ui.painter();
        match texture {
            Some(tex) => {
                let img = egui::Image::new((tex.id(), size)).fit_to_exact_size(size);
                img.paint_at(ui, rect);
                let _ = painter;
            }
            None => {
                painter.rect_filled(rect, egui::Rounding::same(14.0), hue_color(&article.id));
                let initial = article
                    .source
                    .chars()
                    .next()
                    .unwrap_or('N')
                    .to_uppercase()
                    .to_string();
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    initial,
                    egui::FontId::proportional(30.0),
                    INK.gamma_multiply(0.45),
                );
            }
        }
    }

    fn show_sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("sidebar")
            .default_width(224.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(PAPER)
                    .inner_margin(egui::Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("NEXORA").size(26.0).strong());
                    ui.label(egui::RichText::new(".").size(26.0).color(ACCENT).strong());
                });
                ui.add_space(4.0);
                ui.label(egui::RichText::new("A quieter read of the day").color(MUTED).size(12.0));
                ui.separator();

                for cat in self.store.categories() {
                    let selected = self.category == cat.id;
                    let label = format!("{}  ({})", cat.label, cat.count);
                    if ui.selectable_label(selected, label).clicked() {
                        self.category = cat.id.clone();
                        self.selected = None;
                    }
                    ui.add_space(2.0);
                }
                let saved_label = format!("Saved  ({})", self.bookmarks.len());
                if ui.selectable_label(self.category == "saved", saved_label).clicked() {
                    self.category = "saved".to_string();
                    self.selected = None;
                }

                if !self.recents.is_empty() {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("RECENT SEARCHES").color(MUTED).size(11.0));
                    for r in self.recents.clone() {
                        if ui.small_button(&r).clicked() {
                            self.search_text = r.clone();
                            self.query = r;
                            self.selected = None;
                        }
                    }
                    if ui.small_button("Clear recent").clicked() {
                        self.recents.clear();
                        self.persist_recents();
                    }
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(12.0);
                    let account_label = self
                        .auth_user
                        .clone()
                        .unwrap_or_else(|| "Account".to_string());
                    if ui.button(account_label).clicked() {
                        self.show_account = true;
                    }
                    if self.auth_user.is_some() {
                        ui.label(egui::RichText::new("Sync on").color(ACCENT).size(12.0));
                    }
                });
            });
    }

    fn show_feed(&mut self, ui: &mut egui::Ui) {
        let (articles, total) = self.current_feed();
        egui::ScrollArea::vertical().show(ui, |ui| {
            let mut rest_start = 0;
            if self.query.trim().is_empty() {
                if let Some(lead) = articles.first().cloned() {
                    rest_start = 1;
                    card_frame().show(ui, |ui| {
                        self.article_image(ui, &lead, egui::vec2(860.0, 220.0));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("LEAD STORY").color(ACCENT).size(11.0).strong());
                            ui.label(egui::RichText::new(lead.source.to_uppercase()).color(MUTED).size(11.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                                self.bookmark_button(ui, &lead);
                            });
                        });
                        let title_resp = ui.add(
                            egui::Label::new(egui::RichText::new(&lead.title).size(26.0).strong())
                                .sense(egui::Sense::click()),
                        );
                        if title_resp.clicked() {
                            let id = lead.id.clone();
                            self.open_article(id);
                        }
                        ui.label(egui::RichText::new(&lead.summary).size(15.0).color(INK_SOFT));
                        ui.horizontal(|ui| {
                            ui.label(format!("{} · {} min read", fmt_time(&lead.published_at), lead.read_minutes))
                                .on_hover_text("Published");
                            if ui.button("Read the story").clicked() {
                                let id = lead.id.clone();
                                self.open_article(id);
                            }
                        });
                    });
                    ui.add_space(18.0);
                }
            }
            ui.label(egui::RichText::new(format!("{} — {} stories", self.topic_title(), total)).size(18.0).strong());
            ui.separator();
            if articles.is_empty() {
                ui.label("No stories here yet. Pull a refresh or try another topic.");
            }
            let rest: Vec<Article> = articles.iter().skip(rest_start).cloned().collect();
            ui.columns(2, |cols| {
                for (i, article) in rest.iter().enumerate() {
                    let col = &mut cols[i % 2];
                    card_frame().show(col, |ui| {
                        self.article_image(ui, article, egui::vec2(380.0, 170.0));
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "{}  {}",
                                article.category_label,
                                article.source.to_uppercase()
                            ))
                            .color(ACCENT)
                            .size(11.0),
                        );
                        let title_resp = ui.add(
                            egui::Label::new(egui::RichText::new(&article.title).size(16.0).strong())
                                .sense(egui::Sense::click()),
                        );
                        if title_resp.clicked() {
                            let id = article.id.clone();
                            self.open_article(id);
                        }
                        ui.label(egui::RichText::new(&article.summary).size(13.0).color(INK_SOFT));
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!("{} · {} · {} min read", article.source, fmt_time(&article.published_at), article.read_minutes)).color(MUTED).size(12.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                self.bookmark_button(ui, article);
                            });
                        });
                    });
                    col.add_space(12.0);
                }
            });
        });
    }

    fn show_article(&mut self, ui: &mut egui::Ui) {
        let Some(article) = self.selected.clone() else {
            if self.loading_article {
                ui.label("Extracting full text…");
            }
            return;
        };
        egui::ScrollArea::vertical().show(ui, |ui| {
            if ui.button("← Front page").clicked() {
                self.selected = None;
            }
            ui.add_space(8.0);
            if article.image.as_deref().is_some_and(|u| !u.is_empty()) {
                self.article_image(ui, &article, egui::vec2(860.0, 300.0));
                ui.add_space(14.0);
            }
            ui.label(
                egui::RichText::new(format!(
                    "{}  {}",
                    article.category_label,
                    article.source.to_uppercase()
                ))
                .color(ACCENT)
                .size(12.0),
            );
            ui.label(egui::RichText::new(&article.title).size(30.0).strong());
            ui.label(egui::RichText::new(&article.summary).size(16.0).color(INK_SOFT));
            ui.label(format!(
                "{} · {} min read",
                fmt_time(&article.published_at), article.read_minutes
            ));
            ui.horizontal(|ui| {
                self.bookmark_button(ui, &article);
                if !article.url.is_empty() && ui.button("Open original").clicked() {
                    let _ = open::that(&article.url);
                }
                if ui.button("Share (copy link)").clicked() {
                    ui.ctx().copy_text(article.url.clone());
                }
            });
            ui.separator();
            if article.body.len() > 1 || article.body.first().map(|p| p.len() > 600).unwrap_or(false) {
                ui.label(
                    egui::RichText::new("FULL TEXT — EXTRACTED BY RSNEWS")
                        .color(ACCENT)
                        .size(11.0),
                );
            }
            let paragraphs: Vec<String> = if article.body.is_empty() {
                vec![article.summary.clone()]
            } else {
                article.body.clone()
            };
            for (i, p) in paragraphs.iter().enumerate() {
                let size = if i == 0 { 17.0 } else { 15.0 };
                ui.label(egui::RichText::new(p).size(size).color(INK_SOFT));
                ui.add_space(8.0);
            }
        });
    }

    fn show_account_window(&mut self, ctx: &egui::Context) {
        if !self.show_account {
            return;
        }
        let mut open = true;
        egui::Window::new("Account")
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label("Signed-in accounts sync bookmarks and recent searches across devices (Android, desktop, web).");
                ui.label("Server (base URL):");
                ui.text_edit_singleline(&mut self.base_url);
                if self.auth_user.is_some() {
                    ui.label(format!("Signed in as {}", self.auth_user.as_deref().unwrap_or_default()));
                    if ui.button("Sync now").clicked() {
                        self.push_sync();
                    }
                    if ui.button("Sign out").clicked() {
                        if let Some(token) = self.token.take() {
                            let base = self.base_url.trim_end_matches('/').to_string();
                            std::thread::spawn(move || net::logout(&base, &token));
                        }
                        self.auth_user = None;
                        self.auth_status = "Signed out".into();
                        let _ = std::fs::remove_file(config_dir().join("auth.json"));
                    }
                } else {
                    ui.label("Username:");
                    ui.text_edit_singleline(&mut self.login_user);
                    ui.label("Password:");
                    ui.add(egui::TextEdit::singleline(&mut self.login_pass).password(true));
                    ui.horizontal(|ui| {
                        if ui.button("Sign in").clicked() {
                            self.do_auth(false);
                        }
                        if ui.button("Create account").clicked() {
                            self.do_auth(true);
                        }
                    });
                }
                if !self.auth_status.is_empty() {
                    ui.label(&self.auth_status);
                }
            });
        if !open {
            self.show_account = false;
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_msgs(ctx);
        ctx.request_repaint_after(Duration::from_millis(400));

        self.show_sidebar(ctx);

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let mut search_resp: Option<egui::Response> = None;
                egui::Frame::none()
                    .fill(PAPER_DEEP)
                    .rounding(egui::Rounding::same(24.0))
                    .inner_margin(egui::Margin::same(8.0))
                    .show(ui, |ui| {
                        search_resp = Some(
                            ui.add(
                                egui::TextEdit::singleline(&mut self.search_text)
                                    .hint_text("Search headlines, summaries, sources")
                                    .desired_width(360.0)
                                    .frame(false),
                            ),
                        );
                    });
                if let Some(resp) = search_resp {
                    if resp.changed() {
                        self.query = self.search_text.clone();
                        self.selected = None;
                    }
                    if resp.lost_focus() {
                        let q = self.query.clone();
                        self.remember_search(&q);
                    }
                }
                if ui.button("Refresh").clicked() {
                    let store = self.store.clone();
                    let tx = self.tx_for_refresh();
                    std::thread::spawn(move || {
                        store.refresh();
                        let _ = tx.send(Msg::Refreshed);
                    });
                }
            });
        });

        if !self.toasts.is_empty() {
            egui::TopBottomPanel::bottom("toasts").show(ctx, |ui| {
                for (text, _) in self.toasts.clone() {
                    ui.label(format!("New story: {text}"));
                }
            });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if self.loading_article && self.selected.is_none() {
                ui.label("Extracting full text…");
            } else if self.selected.is_some() {
                self.show_article(ui);
            } else {
                self.show_feed(ui);
            }
        });

        self.show_account_window(ctx);
    }
}
