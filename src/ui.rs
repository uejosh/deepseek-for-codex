mod controls;
mod icons;

use crate::{
    config::{self, Model},
    storage::{self, Files, Status},
};
use controls::*;
use eframe::egui::*;
use icons::Icon;
use std::path::PathBuf;

const INK: Color32 = Color32::from_gray(17);
const MUTED: Color32 = Color32::from_gray(93);
const RULE: Color32 = Color32::from_gray(221);
const OUTLINE: Color32 = Color32::from_gray(194);
const ERROR: Color32 = Color32::from_rgb(166, 40, 36);
const GUIDE: &str = "https://api-docs.deepseek.com/quick_start/agent_integrations/codex/";
const KEYS: &str = "https://platform.deepseek.com/api_keys";
const KEY_ID: &str = "deepseek-key";

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Setup,
    Backup,
}

struct Dialog {
    title: String,
    body: String,
    confirm: Option<&'static str>,
}

pub struct App {
    home: Option<PathBuf>,
    files: Option<Files>,
    status: Status,
    openai_selected: bool,
    issue: Option<String>,
    page: Page,
    model: Model,
    key: String,
    visible: bool,
    key_error: Option<String>,
    dialog: Option<Dialog>,
}

impl App {
    pub fn new(ctx: &Context) -> Self {
        setup_fonts(ctx);
        let mut app = Self {
            home: None,
            files: None,
            status: Status::default(),
            openai_selected: false,
            issue: None,
            page: Page::Setup,
            model: Model::Flash,
            key: String::new(),
            visible: false,
            key_error: None,
            dialog: None,
        };
        app.reload();
        app
    }

    fn reload(&mut self) {
        self.files = None;
        self.status = Status::default();
        self.openai_selected = false;
        self.issue = None;
        self.key_error = None;
        self.visible = false;
        let result = storage::codex_home().and_then(|home| {
            self.home = Some(home.clone());
            let files = Files::load(&home)?;
            self.openai_selected = files.openai_selected();
            let result = files.status();
            self.files = Some(files);
            result
        });
        match result {
            Ok(status) => {
                self.model = status.current.unwrap_or(Model::Flash);
                self.status = status;
                self.key = if self.installed() {
                    String::new()
                } else {
                    std::env::var("DEEPSEEK_API_KEY").unwrap_or_default()
                };
            }
            Err(e) => self.issue = Some(format!("{e:#}")),
        }
    }

    fn installed(&self) -> bool {
        self.files
            .as_ref()
            .is_some_and(|files| files.backup.is_some())
    }

    fn message(&mut self, title: &str, body: String) {
        self.dialog = Some(Dialog {
            title: title.into(),
            body,
            confirm: None,
        });
    }

    fn open_folder(&mut self) {
        let Some(home) = self.home.as_ref().filter(|p| p.is_dir()) else {
            self.message(
                "Codex folder not found",
                "Launch Codex once, then refresh this window.".into(),
            );
            return;
        };
        let command = if cfg!(windows) {
            "explorer.exe"
        } else {
            "xdg-open"
        };
        if let Err(err) = std::process::Command::new(command).arg(home).spawn() {
            self.message(
                "Couldn’t open the folder",
                format!("{}\n{err}", home.display()),
            );
        }
    }

    fn review(&mut self, ctx: &Context) {
        let Some(files) = &self.files else { return };
        self.visible = false;
        if self.page == Page::Backup {
            let plan = match files.plan_restore() {
                Ok(plan) => plan,
                Err(e) => return self.message("Can’t restore yet", e.to_string()),
            };
            let action = match &files.backup {
                Some(saved) if saved.original.is_some() => {
                    "This restores your backup, discards later changes and clears model, catalog, endpoint, profile and API login overrides that can block OpenAI."
                }
                Some(_) => {
                    "There was no original config.toml. This replaces the setup settings with the built-in OpenAI provider."
                }
                None => {
                    "This updates config.toml to use OpenAI and clears custom model, catalog, endpoint, profile and API login overrides."
                }
            };
            let mut body = format!("Quit Codex or ChatGPT from the system tray first.\n\n{action}");
            if plan.safety_copy.is_some() {
                body.push_str("\n\nA safety copy will be saved in your Codex folder. Keep it private because it may contain API keys.");
            }
            self.dialog = Some(Dialog {
                title: "Restore OpenAI models?".into(),
                body,
                confirm: Some("Restore"),
            });
            return;
        }
        if (!self.status.has_key || !self.key.trim().is_empty())
            && let Err(e) = config::validate_key(self.key.trim())
        {
            self.key_error = Some(e.to_string());
            ctx.memory_mut(|m| m.request_focus(Id::new(KEY_ID)));
            return;
        }
        let mut body = if self.installed() {
            let key = if self.key.trim().is_empty() {
                "keep your saved key"
            } else {
                "replace your saved key"
            };
            format!(
                "This will refresh models.json, update config.toml and {key}. Your original backup stays in place."
            )
        } else {
            "This will back up your Codex settings, save your API key in plain text in config.toml and create models.json.".into()
        };
        if !self.status.conflicts.is_empty() {
            body.push_str(&format!(
                "\n\nSetup removes these conflicting settings from the active file — {}.",
                self.status.conflicts.join(", ")
            ));
        }
        body.push_str("\n\nCodex will send requests to DeepSeek. Alpha Search is enabled and may incur charges.");
        if self.model == Model::Flash {
            body.push_str(" Flash also enables Code Mode, Computer Use and Browser Use.");
        }
        self.dialog = Some(Dialog {
            title: format!("Use {} in Codex?", self.model.name()),
            body,
            confirm: Some("Continue"),
        });
    }

    fn commit(&mut self, ctx: &Context) {
        let Some(files) = &self.files else { return };
        let restoring = self.page == Page::Backup;
        let result = if restoring {
            files.restore()
        } else {
            files.apply(self.model, &self.key)
        };
        match result {
            Ok(()) => {
                self.key.clear();
                text_edit::TextEditState::default().store(ctx, Id::new(KEY_ID));
                self.reload();
                if restoring {
                    if self.openai_selected {
                        self.message("OpenAI provider restored",
                            "Verified the OpenAI settings in config.toml. Reopen Codex or ChatGPT and start a new chat. Sign in with ChatGPT if prompted.".into());
                    } else {
                        self.message("Check Codex settings",
                            "Couldn’t verify the OpenAI provider. Quit Codex, refresh and try again.".into());
                    }
                } else {
                    self.message(&format!("{} is configured", self.model.name()), "Restart Codex to load the changes. If you use the ChatGPT desktop app, choose Quit from its system tray menu, then reopen it.".into());
                }
            }
            Err(e) => self.message("Couldn’t finish the change", format!("{e:#}")),
        }
    }

    fn sidebar(&mut self, ui: &Ui, panel: Rect) {
        ui.painter().rect_filled(panel, 0, Color32::from_gray(247));
        let p = panel.min;
        Icon::Terminal.draw(ui, p + vec2(31., 31.), 28.);
        text(ui, p + vec2(54., 31.), "Codex Setup", bold(16.), INK);
        let item = |y| Rect::from_min_size(p + vec2(10., y), vec2(panel.width() - 20., 34.));
        for (page, y, title, icon) in [
            (Page::Setup, 67., "Configuration", Icon::Sliders),
            (Page::Backup, 105., "Backup & restore", Icon::History),
        ] {
            if nav(ui, item(y), title, icon, self.page == page).clicked() {
                self.page = page;
                self.visible = false;
            }
        }
        let folder = nav(
            ui,
            item(panel.height() - 87.),
            "Codex folder",
            Icon::Folder,
            false,
        );
        if folder.clicked() {
            self.open_folder();
        }
        if let Some(path) = &self.home {
            folder.on_hover_text(path.display().to_string());
        }
        if nav(
            ui,
            item(panel.height() - 51.),
            "Setup guide",
            Icon::Book,
            false,
        )
        .clicked()
        {
            ui.ctx().open_url(OpenUrl::new_tab(GUIDE));
        }
    }

    fn key_input(&mut self, ui: &mut Ui, rect: Rect) {
        let label = rect.left_top() - vec2(0., 21.);
        text(ui, label, "API key", bold(15.), INK);
        // Size the whole link from its rendered text, including at fractional DPI.
        let link_text =
            ui.painter()
                .layout_no_wrap("Get API key".into(), FontId::proportional(13.), INK);
        let link = Rect::from_min_max(
            pos2(rect.right() - link_text.size().x - 19., label.y - 13.),
            pos2(rect.right(), label.y + 13.),
        );
        let get = hit(ui, link, "Get API key");
        ui.painter().galley(
            link.left_center() - vec2(0., link_text.size().y * 0.5),
            link_text,
            INK,
        );
        Icon::Link.draw(ui, link.right_center() - vec2(6.5, 0.), 15.);
        ui.painter().hline(
            link.x_range(),
            label.y + 8.,
            (if get.hovered() { 1.6 } else { 0.8 }, INK),
        );
        if get.clicked() {
            ui.ctx().open_url(OpenUrl::new_tab(KEYS));
        }

        let hint = if self.status.has_key {
            "Keep saved key"
        } else {
            "sk-…"
        };
        let area = Rect::from_min_max(rect.min + vec2(12., 2.), rect.max - vec2(42., 2.));
        let response = ui.put(
            area,
            TextEdit::singleline(&mut self.key)
                .id(Id::new(KEY_ID))
                .hint_text(RichText::new(hint).color(Color32::from_gray(112)))
                .password(!self.visible)
                .font(FontId::proportional(14.))
                .vertical_align(Align::Center)
                .desired_width(area.width())
                .margin(0)
                .frame(false),
        );
        if response.changed() {
            self.key_error = None;
        }
        let color = if self.key_error.is_some() {
            ERROR
        } else if response.has_focus() {
            INK
        } else if response.hovered() {
            MUTED
        } else {
            OUTLINE
        };
        ui.painter().rect_stroke(
            rect,
            7,
            (if response.has_focus() { 1.5 } else { 1. }, color),
            StrokeKind::Inside,
        );
        let (icon, name) = if self.visible {
            (Icon::EyeOff, "Hide API key")
        } else {
            (Icon::Eye, "Show API key")
        };
        if icon_button(ui, rect.right_center() - vec2(20., 0.), icon, name).clicked() {
            self.visible = !self.visible;
        }
        let note = if self.status.has_key {
            "Leave blank to keep your key. New keys are saved in plain text in config.toml."
        } else {
            "Your key is saved in plain text in config.toml."
        };
        paragraph(
            ui,
            rect.left_bottom() + vec2(0., 6.),
            rect.width(),
            self.key_error.as_deref().unwrap_or(note),
            if self.key_error.is_some() {
                ERROR
            } else {
                MUTED
            },
            12.5,
        );
        if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            self.review(ui.ctx());
        }
    }

    fn content(&mut self, ui: &mut Ui, rect: Rect) {
        let p = rect.min;
        let width = rect.width();
        let backup = self.page == Page::Backup;
        let title = if backup {
            "Backup & restore"
        } else {
            "DeepSeek for Codex"
        };
        text(ui, p + vec2(0., 25.), title, bold(19.), INK);
        if icon_button(
            ui,
            rect.right_top() + vec2(-11., 25.),
            Icon::Reload,
            "Refresh settings",
        )
        .clicked()
        {
            self.reload();
        }
        ui.painter().hline(rect.x_range(), p.y + 51., (1., RULE));
        let footer = rect.bottom() - 67.;
        ui.painter().hline(rect.x_range(), footer, (1., RULE));
        let y = footer + 32.;
        let start = p + vec2(0., 78.);
        let (info, label) = if backup {
            if let Some(files) = &self.files
                && let Some(saved) = &files.backup
            {
                text(ui, start, "Original configuration", bold(15.), INK);
                let original = if saved.original.is_some() {
                    "config.toml"
                } else {
                    "No original config.toml"
                };
                for (i, (key, val)) in [
                    ("Saved", saved.date()),
                    ("Backup folder", "backup-deepseek"),
                    ("Original file", original),
                ]
                .into_iter()
                .enumerate()
                {
                    let row = start + vec2(0., 45. + i as f32 * 40.);
                    text(ui, row, key, FontId::proportional(14.), MUTED);
                    text(ui, row + vec2(148., 0.), val, bold(14.), INK);
                    ui.painter().hline(rect.x_range(), row.y + 20., (1., RULE));
                }
                paragraph(
                    ui,
                    start + vec2(0., 171.),
                    width,
                    "Restore your backup and switch to OpenAI’s GPT models. Save any changes made since setup elsewhere before continuing.",
                    MUTED,
                    14.,
                );
                ("Backup available", "Restore OpenAI")
            } else if self.files.is_some() {
                let (title, message) = if self.openai_selected {
                    (
                        "OpenAI selected",
                        "Your Codex settings use the built-in OpenAI provider. Reopen Codex or ChatGPT and start a new chat to use GPT models.",
                    )
                } else {
                    (
                        "No backup available",
                        "You can switch back to OpenAI’s GPT models without a backup. Restore OpenAI updates the settings in your Codex folder.",
                    )
                };
                text(ui, start, title, bold(15.), INK);
                paragraph(ui, start + vec2(0., 22.), width, message, MUTED, 14.);
                if let Some(home) = &self.home {
                    text(ui, start + vec2(0., 123.), "Codex folder", bold(15.), INK);
                    paragraph(
                        ui,
                        start + vec2(0., 144.),
                        width,
                        &home.display().to_string(),
                        MUTED,
                        13.,
                    );
                }
                ("", "Restore OpenAI")
            } else {
                text(ui, start, "Check your Codex folder", bold(15.), INK);
                paragraph(
                    ui,
                    start + vec2(0., 22.),
                    width,
                    self.issue.as_deref().unwrap_or_default(),
                    MUTED,
                    14.,
                );
                ("", "Refresh")
            }
        } else if let Some(problem) = &self.issue {
            text(ui, start, "Check your Codex folder", bold(15.), INK);
            paragraph(ui, start + vec2(0., 21.), width, problem, MUTED, 14.);
            if let Some(path) = &self.home {
                paragraph(
                    ui,
                    start + vec2(0., 140.),
                    width,
                    &path.display().to_string(),
                    MUTED,
                    13.,
                );
            }
            ("", "Refresh")
        } else {
            text(ui, start, "Default model", bold(15.), INK);
            model_list(
                ui,
                Rect::from_min_size(p + vec2(0., 98.), vec2(width, 118.)),
                &mut self.model,
                self.status.current,
            );
            self.key_input(
                ui,
                Rect::from_min_size(p + vec2(0., 273.), vec2(width, 35.)),
            );
            if !self.installed() {
                ("Automatic backup", "Set up DeepSeek")
            } else if self.status.current == Some(self.model) {
                ("Backup available", "Update settings")
            } else {
                ("Backup available", "Switch model")
            }
        };
        if !info.is_empty() {
            Icon::Backup.draw(ui, pos2(rect.left() + 12., y), 19.);
            text(
                ui,
                pos2(rect.left() + 31., y),
                info,
                FontId::proportional(13.),
                MUTED,
            );
        }
        let button = Rect::from_center_size(pos2(rect.right() - 76., y), vec2(152., 35.));
        if action(ui, button, label, true) {
            if self.files.is_none() || (!backup && self.issue.is_some()) {
                self.reload();
            } else {
                self.review(ui.ctx());
            }
        }
    }

    fn modal(&mut self, ctx: &Context) {
        let Some(dialog) = &self.dialog else { return };
        let popup = Modal::new(Id::new("dialog"))
            .backdrop_color(Color32::from_black_alpha(75))
            .frame(
                Frame::new()
                    .inner_margin(20)
                    .corner_radius(12)
                    .fill(Color32::WHITE)
                    .shadow(Shadow {
                        offset: [0, 7],
                        blur: 24,
                        spread: 0,
                        color: Color32::from_black_alpha(38),
                    }),
            )
            .show(ctx, |ui| {
                ui.set_width(416.);
                let (top, _) = ui.allocate_exact_size(vec2(416., 23.), Sense::hover());
                text(ui, top.left_center(), &dialog.title, bold(18.), INK);
                let close =
                    icon_button(ui, top.right_center() - vec2(7., 0.), Icon::Close, "Close")
                        .clicked();
                ui.add_space(6.);
                ScrollArea::vertical()
                    .max_height((ctx.screen_rect().height() - 180.).max(100.))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(&dialog.body)
                                .size(14.)
                                .color(MUTED)
                                .line_height(Some(20.)),
                        );
                    });
                ui.add_space(25.);
                let (row, _) = ui.allocate_exact_size(vec2(416., 33.), Sense::hover());
                let yes =
                    Rect::from_center_size(row.right_center() - vec2(47., 0.), vec2(94., 33.));
                let cancel = dialog.confirm.is_some()
                    && action(ui, yes.translate(vec2(-102., 0.)), "Cancel", false);
                let ok = action(ui, yes, dialog.confirm.unwrap_or("Done"), true);
                (close || cancel, ok)
            });
        let (cancel, ok) = popup.inner;
        if popup.should_close() || cancel || ok {
            let commit = ok && dialog.confirm.is_some();
            self.dialog = None;
            if commit {
                self.commit(ctx);
            }
            ctx.request_repaint();
        }
    }
}

fn paragraph(ui: &Ui, at: Pos2, width: f32, content: &str, color: Color32, size: f32) {
    let galley = ui
        .painter()
        .layout(content.to_owned(), FontId::proportional(size), color, width);
    ui.painter().galley(at, galley, color);
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if !ctx.input(|i| i.focused) {
            self.visible = false;
        }
        CentralPanel::default()
            .frame(Frame::new().fill(Color32::WHITE))
            .show(ctx, |ui| {
                let viewport = ui.max_rect();
                let sidebar = Rect::from_min_size(viewport.min, vec2(187., viewport.height()));
                self.sidebar(ui, sidebar);
                let area = Rect::from_min_max(sidebar.right_top(), viewport.max);
                let width = (area.width() - 36.).min(710.);
                let rect = Rect::from_center_size(area.center(), vec2(width, area.height()));
                self.content(ui, rect);
            });
        self.modal(ctx);
    }
}
