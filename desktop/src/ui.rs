//! Rendering: the egui frame (feed, article, account window, toasts)
//! for the desktop app. State and logic live in `app.rs`.

use std::time::Duration;

use eframe::egui;
use nexora_core::models::Article;

use crate::app::{App, Msg};
use crate::net;
use crate::persist::config_dir;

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

impl App {
    fn topic_title(&self) -> &'static str {
        TOPIC_TITLES
            .iter()
            .find(|(id, _)| *id == self.category)
            .map(|(_, t)| *t)
            .unwrap_or("Latest dispatches")
    }

    fn bookmark_button(&mut self, ui: &mut egui::Ui, article: &Article) {
        let label = if self.is_bookmarked(&article.id) { "Saved" } else { "Save" };
        if ui.button(label).clicked() {
            self.toggle_bookmark(article);
        }
    }

    fn show_feed(&mut self, ui: &mut egui::Ui) {
        let (articles, total) = self.current_feed();
        egui::ScrollArea::vertical().show(ui, |ui| {
            if self.query.trim().is_empty() {
                if let Some(lead) = articles.first().cloned() {
                    ui.label(
                        egui::RichText::new(format!("LEAD STORY   {}", lead.source.to_uppercase()))
                            .color(ACCENT)
                            .size(12.0),
                    );
                    if ui
                        .button(egui::RichText::new(&lead.title).size(26.0).strong())
                        .clicked()
                    {
                        let id = lead.id.clone();
                        self.open_article(id);
                    }
                    ui.label(egui::RichText::new(&lead.summary).size(15.0));
                    ui.horizontal(|ui| {
                        if ui.button("Read the story").clicked() {
                            let id = lead.id.clone();
                            self.open_article(id);
                        }
                        self.bookmark_button(ui, &lead);
                    });
                    ui.separator();
                }
            }
            ui.label(
                egui::RichText::new(format!("{} — {} stories", self.topic_title(), total))
                    .size(17.0)
                    .strong(),
            );
            ui.separator();
            if articles.is_empty() {
                ui.label("No stories here yet. Pull a refresh or try another topic.");
            }
            let rest: Vec<Article> = if self.query.trim().is_empty() && !articles.is_empty() {
                articles[1..].to_vec()
            } else {
                articles
            };
            for article in &rest {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{}  {}",
                                    article.category_label,
                                    article.source.to_uppercase()
                                ))
                                .color(ACCENT)
                                .size(11.0),
                            );
                            if ui
                                .button(egui::RichText::new(&article.title).size(16.0).strong())
                                .clicked()
                            {
                                let id = article.id.clone();
                                self.open_article(id);
                            }
                            ui.label(format!(
                                "{} · {} min read",
                                article.source, article.read_minutes
                            ));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            self.bookmark_button(ui, article);
                        });
                    });
                });
            }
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
            ui.label(egui::RichText::new(&article.summary).size(16.0));
            ui.label(format!(
                "{} · {} min read",
                article.published_at, article.read_minutes
            ));
            ui.horizontal(|ui| {
                self.bookmark_button(ui, &article);
                if !article.url.is_empty() && ui.button("Open original").clicked() {
                    let _ = open::that(&article.url);
                }
            });
            ui.separator();
            if article.body.len() > 1 {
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
                ui.label(egui::RichText::new(p).size(size));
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
        self.handle_msgs();
        ctx.request_repaint_after(Duration::from_millis(400));

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("NEXORA.").size(24.0).strong());
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.search_text)
                        .hint_text("Search headlines, summaries, sources")
                        .desired_width(280.0),
                );
                if resp.changed() {
                    self.query = self.search_text.clone();
                    self.selected = None;
                }
                if resp.lost_focus() {
                    let q = self.query.clone();
                    self.remember_search(&q);
                }
                if ui.button("Refresh").clicked() {
                    let store = self.store.clone();
                    let tx = self.tx_for_refresh();
                    std::thread::spawn(move || {
                        store.refresh();
                        let _ = tx.send(Msg::Refreshed);
                    });
                }
                let account_label = self
                    .auth_user
                    .clone()
                    .unwrap_or_else(|| "Account".to_string());
                if ui.button(account_label).clicked() {
                    self.show_account = true;
                }
            });
            ui.horizontal(|ui| {
                for cat in self.store.categories() {
                    if ui
                        .selectable_label(self.category == cat.id, &cat.label)
                        .clicked()
                    {
                        self.category = cat.id.clone();
                        self.selected = None;
                    }
                }
                let saved_label = format!("Saved ({})", self.bookmarks.len());
                if ui
                    .selectable_label(self.category == "saved", saved_label)
                    .clicked()
                {
                    self.category = "saved".to_string();
                    self.selected = None;
                }
            });
            // Recent searches (also synced when signed in).
            if self.search_text.trim().is_empty() && !self.recents.is_empty() {
                ui.horizontal(|ui| {
                    ui.label("Recent:");
                    for r in self.recents.clone() {
                        if ui.small_button(&r).clicked() {
                            self.search_text = r.clone();
                            self.query = r;
                            self.selected = None;
                        }
                    }
                    if ui.small_button("Clear").clicked() {
                        self.recents.clear();
                        self.persist_recents();
                    }
                });
            }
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
