//! Startup update prompt dialog for egui frontends.
//!
//! Lusk Texte : the same card as Lusk PDF's (a newer craft-update), ported to this copy: the
//! app's icon, name and editor, its accent on the update button, and every word put in the
//! interface language by the app ([`crate::translate`]).

use egui::{Align, Align2, Color32, Layout, RichText, Vec2};

use crate::app::App;
use crate::release::Release;
use crate::translate::{Translate, button, english};

/// Lusk Texte : the editor named under the app's name ("par Lusk").
const DEVELOPER: &str = "Lusk";
/// Lusk Texte : the app's accent, its dark teal (`crates/ui-egui/src/theme.rs`); white text on it.
const LUSK_TEXTE_ACCENT: Color32 = Color32::from_rgb(0x14, 0x75, 0x74);

/// What the user chose in the startup update prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartupPromptResponse {
    /// Dialog is still open and waiting for user input.
    Pending,
    /// User chose to update and restart now.
    UpdateAndRestart,
    /// User chose to download manually via browser.
    Download,
    /// User dismissed the dialog for now.
    Later,
}

/// State for the startup update prompt dialog.
#[derive(Clone, Debug)]
pub struct StartupPrompt {
    pub app: &'static App,
    pub release: Release,
    pub running_version: String,
    pub is_self_updating: bool,
    pub open: bool,
    /// A message for the user, already in the interface language.
    pub status_message: Option<String>,
    /// Whether `status_message` reports a problem (drawn as an alert) rather than news.
    pub status_is_error: bool,
    pub is_installing: bool,
    /// Puts the card's words in the interface language ([`crate::translate`]); English by default.
    pub translate: Translate,
}

impl StartupPrompt {
    /// Creates a new prompt dialog state for the given app and newly discovered release.
    pub fn new(app: &'static App, release: Release, running_version: impl Into<String>) -> Self {
        let is_self_updating = crate::self_update::is_self_updating(app);
        Self {
            app,
            release,
            running_version: running_version.into(),
            is_self_updating,
            open: true,
            status_message: None,
            status_is_error: false,
            is_installing: false,
            translate: english,
        }
    }

    /// The prompt with its words in the interface language ([`crate::translate`]).
    #[must_use]
    pub fn with_translator(mut self, translate: Translate) -> Self {
        self.translate = translate;
        self
    }

    /// Shows news in the card.
    pub fn inform(&mut self, message: impl Into<String>) {
        self.status_message = Some(message.into());
        self.status_is_error = false;
    }

    /// Shows a problem in the card.
    pub fn warn(&mut self, message: impl Into<String>) {
        self.status_message = Some(message.into());
        self.status_is_error = true;
    }

    /// Renders the modal window on the given egui context.
    pub fn show(&mut self, ctx: &egui::Context) -> StartupPromptResponse {
        if !self.open {
            return StartupPromptResponse::Later;
        }

        let mut response = StartupPromptResponse::Pending;

        backdrop(ctx);

        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            response = StartupPromptResponse::Later;
        }

        let pal = Palette::new(ctx, self.app);
        let Palette { card_bg, border_color, text_primary, text_muted, fill, on_fill, alert, alert_bg, .. } = pal;
        let t = self.translate;
        let version = self.release.version_label();

        egui::Area::new(egui::Id::unique("craft_update.startup_prompt"))
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(card_bg)
                    .stroke(egui::Stroke::new(1.0, border_color))
                    .corner_radius(egui::CornerRadius::ZERO)
                    .inner_margin(egui::Margin::symmetric(20, 18))
                    .show(ui, |ui| {
                        ui.set_width(400.0);
                        style_card(ui, &pal);
                        let version_line = t("v{from} to {to}", &[("from", &self.running_version), ("to", &version)]);
                        if card_header(ui, self.app, &pal, t, true, &version_line) {
                            response = StartupPromptResponse::Later;
                        }

                        ui.add_space(8.0);

                        if let Some(msg) = &self.status_message {
                            let (ink, bg) = if self.status_is_error { (alert, alert_bg) } else { (text_primary, card_bg) };
                            let edge = if self.status_is_error { alert } else { fill };
                            egui::Frame::new()
                                .fill(bg)
                                .stroke(egui::Stroke::new(1.0, edge))
                                .corner_radius(egui::CornerRadius::ZERO)
                                .inner_margin(egui::Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    bounded(ui, "craft_update.prompt_message", |ui| {
                                        ui.label(RichText::new(msg).size(12.0).color(ink));
                                    });
                                });
                            ui.add_space(4.0);
                        }

                        if self.is_installing {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(RichText::new(t("Downloading and installing update…", &[])).size(12.0).color(text_primary));
                            });
                        } else {
                            let desc = t(
                                "{app} {version} is available with the latest features and bug fixes.",
                                &[("app", self.app.name), ("version", &version)],
                            );
                            ui.label(RichText::new(desc).size(12.5).color(text_muted));
                        }

                        ui.add_space(10.0);
                        let (hairline_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
                        ui.painter().hline(hairline_rect.x_range(), hairline_rect.top(), egui::Stroke::new(1.0, border_color));
                        ui.add_space(8.0);

                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.set_min_height(26.0);
                            let whats_new = t("What's new", &[]);
                            let link = ui.add(egui::Label::new(RichText::new(&whats_new).size(11.5).color(text_primary)).sense(egui::Sense::click()));
                            link.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &whats_new));
                            let y = link.rect.bottom() - 0.5;
                            ui.painter()
                                .line_segment([egui::pos2(link.rect.left(), y), egui::pos2(link.rect.right(), y)], egui::Stroke::new(1.0, fill));
                            if link.has_focus() {
                                let ring = egui::Stroke::new(2.0, text_primary);
                                ui.painter().rect_stroke(link.rect.expand(2.0), egui::CornerRadius::ZERO, ring, egui::StrokeKind::Outside);
                            }
                            if link.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && self.release.html_url.starts_with("https://") {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(&self.release.html_url));
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if self.is_installing {
                                    let dismiss_btn = egui::Button::new(RichText::new(button(t, "Dismiss")).size(10.5).monospace().color(text_muted))
                                        .corner_radius(egui::CornerRadius::ZERO)
                                        .min_size(Vec2::new(72.0, 26.0));
                                    if ui.add(dismiss_btn).clicked() {
                                        response = StartupPromptResponse::Later;
                                    }
                                } else {
                                    if self.is_self_updating {
                                        let update_btn =
                                            egui::Button::new(RichText::new(button(t, "Update and Restart")).size(10.5).strong().monospace().color(on_fill))
                                                .fill(fill)
                                                .corner_radius(egui::CornerRadius::ZERO)
                                                .min_size(Vec2::new(140.0, 26.0));
                                        if ui.add(update_btn).clicked() {
                                            response = StartupPromptResponse::UpdateAndRestart;
                                        }
                                    } else {
                                        let dl_btn = egui::Button::new(RichText::new(button(t, "Download")).size(10.5).strong().monospace().color(on_fill))
                                            .fill(fill)
                                            .corner_radius(egui::CornerRadius::ZERO)
                                            .min_size(Vec2::new(90.0, 26.0));
                                        if ui.add(dl_btn).clicked() {
                                            response = StartupPromptResponse::Download;
                                        }
                                    }

                                    let later_btn = egui::Button::new(RichText::new(button(t, "Later")).size(10.5).monospace().color(text_primary))
                                        .corner_radius(egui::CornerRadius::ZERO)
                                        .min_size(Vec2::new(65.0, 26.0));
                                    if ui.add(later_btn).clicked() {
                                        response = StartupPromptResponse::Later;
                                    }
                                }
                            });
                        });
                    });
            });

        if response == StartupPromptResponse::Later {
            self.open = false;
        }

        response
    }
}

/// The card's colours for the current theme and app.
#[derive(Clone, Copy)]
struct Palette {
    is_dark: bool,
    card_bg: Color32,
    border_color: Color32,
    text_primary: Color32,
    text_muted: Color32,
    /// The app's accent.
    fill: Color32,
    /// Text on `fill`.
    on_fill: Color32,
    /// Errors and failure reasons, on the card and on `alert_bg`.
    alert: Color32,
    /// The box around a message in the prompt.
    alert_bg: Color32,
}

impl Palette {
    fn new(ctx: &egui::Context, app: &App) -> Self {
        let is_dark = ctx.theme() == egui::Theme::Dark;
        let _ = app;
        let fill = LUSK_TEXTE_ACCENT;
        Self {
            is_dark,
            card_bg: if is_dark { Color32::from_rgb(26, 26, 28) } else { Color32::from_rgb(255, 255, 255) },
            border_color: if is_dark { Color32::from_rgb(52, 52, 56) } else { Color32::from_rgb(215, 215, 220) },
            text_primary: if is_dark { Color32::from_rgb(245, 245, 248) } else { Color32::from_rgb(20, 20, 25) },
            text_muted: if is_dark { Color32::from_rgb(150, 150, 160) } else { Color32::from_rgb(105, 105, 115) },
            fill,
            on_fill: ink_on(fill),
            alert: if is_dark { Color32::from_rgb(225, 95, 30) } else { Color32::from_rgb(184, 66, 8) },
            alert_bg: if is_dark { Color32::from_rgb(44, 26, 18) } else { Color32::from_rgb(255, 242, 235) },
        }
    }
}

/// The dimmed modal backdrop; it senses clicks so they don't reach widgets underneath. True when
/// it was clicked (a click outside the card).
fn backdrop(ctx: &egui::Context) -> bool {
    let screen_rect = ctx.content_rect();
    egui::Area::new(egui::Id::unique("craft_update_backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(screen_rect.min)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen_rect.size(), egui::Sense::click_and_drag());
            ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha(150));
            response.clicked()
        })
        .inner
}

/// The host app's widget style isn't ours to rely on (a light theme's hover can be dark under
/// this card's dark text), so the card's buttons get their own states.
fn style_card(ui: &mut egui::Ui, pal: &Palette) {
    let widgets = &mut ui.visuals_mut().widgets;
    let (hover_bg, press_bg) = button_states(pal.is_dark);
    for (state, bg) in [(&mut widgets.inactive, pal.card_bg), (&mut widgets.hovered, hover_bg), (&mut widgets.active, press_bg)] {
        state.weak_bg_fill = bg;
        state.bg_fill = bg;
        state.bg_stroke = egui::Stroke::new(1.0, pal.border_color);
    }
    // egui draws a focused button (and a pressed one) in the active state: its border is
    // the focus ring, in the body text colour so it shows on the card and around a fill.
    widgets.active.bg_stroke = egui::Stroke::new(2.0, pal.text_primary);
    ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
}

/// Header row: app icon (or its initial in a badge), name, developer, `second_line` and a close
/// button, worded by `t`. `update_pill` adds the "UPDATE" chip. True when the close button was clicked.
fn card_header(ui: &mut egui::Ui, app: &App, pal: &Palette, t: Translate, update_pill: bool, second_line: &str) -> bool {
    let Palette { text_primary, text_muted, fill, on_fill, .. } = *pal;
    let mut closed = false;
    ui.horizontal(|ui| {
        let (badge_rect, _) = ui.allocate_exact_size(Vec2::new(34.0, 34.0), egui::Sense::hover());
        if let Some(icon) = icon_texture(ui.ctx(), app) {
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(icon.id(), badge_rect, uv, Color32::WHITE);
        } else {
            ui.painter().rect_filled(badge_rect, egui::CornerRadius::ZERO, fill);
            let initial = app.name.chars().next().map(|c| c.to_string()).unwrap_or_else(|| "A".to_string());
            ui.painter().text(badge_rect.center(), Align2::CENTER_CENTER, initial, egui::FontId::monospace(18.0), on_fill);
        }

        ui.add_space(4.0);

        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new(app.name).size(15.0).strong().color(text_primary));
                ui.label(RichText::new(t("by {developer}", &[("developer", DEVELOPER)])).size(11.5).color(text_muted));
                if update_pill {
                    // A chip, not accent-coloured text: small accent text misses WCAG's 4.5:1 for
                    // several apps (PdfCraft's red on the dark card, amber on the light one).
                    egui::Frame::new().fill(fill).inner_margin(egui::Margin::symmetric(4, 1)).show(ui, |ui| {
                        ui.label(RichText::new(button(t, "Update")).size(10.0).monospace().color(on_fill));
                    });
                }
            });
            // ASCII only, like the rest of the card: an app whose fonts lack a glyph may panic
            // instead of drawing a box, and the startup prompt shows up unasked.
            ui.label(RichText::new(second_line).size(11.0).monospace().color(text_muted));
        });

        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            // Two strokes, not a "✕" glyph: none of the bundled faces has U+2715.
            let (rect, close) = ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::click());
            close.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t("Close", &[])));
            let color = if close.hovered() { text_primary } else { text_muted };
            let (center, reach) = (rect.center(), 4.5);
            let stroke = egui::Stroke::new(1.5, color);
            ui.painter().line_segment([center + Vec2::new(-reach, -reach), center + Vec2::new(reach, reach)], stroke);
            ui.painter().line_segment([center + Vec2::new(-reach, reach), center + Vec2::new(reach, -reach)], stroke);
            if close.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                closed = true;
            }
        });
    });
    closed
}

/// The tallest an error or failure reason draws in a card; a longer one scrolls, so the card's
/// buttons stay on screen.
const REASON_MAX_HEIGHT: f32 = 160.0;

/// Draws `add_contents` (an error or a failure reason) at most [`REASON_MAX_HEIGHT`] tall,
/// scrolling the rest.
fn bounded(ui: &mut egui::Ui, id: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::ScrollArea::vertical().id_salt(id).max_height(REASON_MAX_HEIGHT).auto_shrink([false, true]).show(ui, add_contents);
}

/// Backgrounds of an unfilled button (LATER, DISMISS) when hovered and when pressed: a step from
/// the card, so its text keeps the contrast it has at rest.
fn button_states(is_dark: bool) -> (Color32, Color32) {
    if is_dark {
        (Color32::from_rgb(44, 44, 48), Color32::from_rgb(58, 58, 64))
    } else {
        (Color32::from_rgb(236, 236, 241), Color32::from_rgb(222, 222, 230))
    }
}


/// WCAG relative luminance of `c`: 0 for black to 1 for white.
fn luminance(c: Color32) -> f32 {
    let channel = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

/// WCAG contrast ratio of two colours: 1 (none) to 21 (black on white).
fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Text for a label on `fill`: white or black, whichever contrasts more. Every Craft app accent
/// then reaches WCAG AA's 4.5:1 for the prompt's small labels (5:1 at the least).
fn ink_on(fill: Color32) -> Color32 {
    if contrast(fill, Color32::WHITE) >= contrast(fill, Color32::BLACK) { Color32::WHITE } else { Color32::BLACK }
}

/// The largest icon the prompt decodes, a side; app icons are 128 px.
const ICON_MAX_SIDE: u32 = 1024;

/// `app`'s icon as a texture, decoded once per context and app; `None` when the app has none or
/// it doesn't decode, and the prompt shows the app's initial instead.
fn icon_texture(ctx: &egui::Context, app: &App) -> Option<egui::TextureHandle> {
    let png = app.icon_png?;
    let id = egui::Id::unique(("craft_update.icon", app.id));
    if let Some(cached) = ctx.data(|d| d.get_temp::<Option<egui::TextureHandle>>(id)) {
        return cached;
    }
    // The renderer's own limit too: load_texture panics (debug) on a texture larger than it takes.
    let max_side = u32::try_from(ctx.input(|i| i.max_texture_side)).unwrap_or(u32::MAX).min(ICON_MAX_SIDE);
    let texture =
        decode_icon(png, max_side).map(|image| ctx.load_texture(format!("craft_update.icon.{}", app.id), image, egui::TextureOptions::LINEAR));
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

/// A PNG as an RGBA image, or `None` when it doesn't decode or is over `max_side` a side.
fn decode_icon(png: &[u8], max_side: u32) -> Option<egui::ColorImage> {
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(png), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(max_side);
    limits.max_image_height = Some(max_side);
    reader.limits(limits);
    let rgba = reader.decode().ok()?.to_rgba8();
    let size = [usize::try_from(rgba.width()).ok()?, usize::try_from(rgba.height()).ok()?];
    Some(egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suite::PHOTOCRAFT;
    use egui::{Context, Event, FullOutput, Key, Modifiers, RawInput, Rect};

    const DARK_CARD: Color32 = Color32::from_rgb(26, 26, 28);
    const DARK_STATUS: Color32 = Color32::from_rgb(44, 26, 18);

    fn screen() -> Rect {
        Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0))
    }

    /// A dark, animation-free context so a single frame paints final (unfaded) colors.
    fn dark_context() -> Context {
        let ctx = Context::default();
        ctx.set_theme(egui::ThemePreference::Dark);
        ctx.global_style_mut(|style| style.animation_time = 0.0);
        ctx
    }

    /// A prompt in a known installation mode, without probing the host for a real install.
    fn prompt_for(is_self_updating: bool) -> StartupPrompt {
        let release = Release { version: crate::version::parse("0.2.0"), tag: "v0.2.0".to_string(), ..Release::default() };
        StartupPrompt {
            app: &PHOTOCRAFT,
            release,
            running_version: "0.1.0".to_string(),
            is_self_updating,
            open: true,
            status_message: None,
            status_is_error: false,
            is_installing: false,
            translate: english,
        }
    }

    fn frame(ctx: &Context, prompt: &mut StartupPrompt, events: Vec<Event>) -> (StartupPromptResponse, FullOutput) {
        let mut response = StartupPromptResponse::Pending;
        let mut output = ctx.run_ui(RawInput { screen_rect: Some(screen()), events, ..RawInput::default() }, |ui| {
            response = prompt.show(ui.ctx());
        });
        output.textures_delta.clear(); // Headless test: no renderer consumes the font atlas.
        (response, output)
    }

    fn collect_text(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    collect_text(shape, out);
                }
            }
            egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
            _ => {}
        }
    }

    /// Every string the frame actually painted, one per line.
    fn painted_text(output: &FullOutput) -> String {
        let mut texts = Vec::new();
        for clipped in &output.shapes {
            collect_text(&clipped.shape, &mut texts);
        }
        texts.join("\n")
    }

    /// The rectangle fills painted this frame, so the card and alert surfaces can be told apart.
    fn rect_fills(output: &FullOutput) -> Vec<(Rect, Color32)> {
        fn collect(shape: &egui::Shape, out: &mut Vec<(Rect, Color32)>) {
            match shape {
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, out);
                    }
                }
                egui::Shape::Rect(rect) => out.push((rect.rect, rect.fill)),
                _ => {}
            }
        }
        let mut fills = Vec::new();
        for clipped in &output.shapes {
            collect(&clipped.shape, &mut fills);
        }
        fills
    }

    #[test]
    fn creates_startup_prompt_dialog() {
        let release = Release { version: crate::version::parse("0.2.0"), tag: "v0.2.0".to_string(), ..Release::default() };
        let prompt = StartupPrompt::new(&PHOTOCRAFT, release, "0.1.0");
        assert_eq!(prompt.app.name, "PhotoCraft");
        assert_eq!(prompt.running_version, "0.1.0");
        assert!(prompt.open);
    }

    #[test]
    fn download_prompt_paints_card_actions_and_stays_pending() {
        let ctx = dark_context();
        let mut prompt = prompt_for(false);
        // A new Area first measures itself invisibly; inspect the following visible frame.
        let (sizing, _) = frame(&ctx, &mut prompt, Vec::new());
        assert_eq!(sizing, StartupPromptResponse::Pending);
        let (response, output) = frame(&ctx, &mut prompt, Vec::new());
        assert_eq!(response, StartupPromptResponse::Pending);
        assert!(prompt.open);
        let painted = painted_text(&output);
        for expected in [
            "PhotoCraft",
            "UPDATE",
            "v0.1.0 to 0.2.0",
            "PhotoCraft 0.2.0 is available with the latest features and bug fixes.",
            "What's new",
            "DOWNLOAD",
            "LATER",
        ] {
            assert!(painted.contains(expected), "missing {expected:?} in painted text {painted:?}");
        }
        assert!(!painted.contains("UPDATE AND RESTART"), "download branch must not offer the self-update button: {painted:?}");
        // No glyph that a font might lack: apps that panic on a missing glyph would take the prompt down (#343).
        assert!(painted.is_ascii(), "the prompt paints a non-ASCII character: {painted:?}");
        let fills = rect_fills(&output);
        let backdrop = fills.iter().any(|(rect, fill)| *fill == Color32::from_black_alpha(150) && rect.size() == screen().size());
        assert!(backdrop, "modal backdrop missing: {fills:?}");
        let card = fills.iter().any(|(_, fill)| *fill == DARK_CARD);
        assert!(card, "dialog card missing: {fills:?}");
    }

    #[test]
    fn self_updating_prompt_offers_update_and_restart() {
        let ctx = dark_context();
        let mut prompt = prompt_for(true);
        // A new Area first measures itself invisibly; inspect the following visible frame.
        let (sizing, _) = frame(&ctx, &mut prompt, Vec::new());
        assert_eq!(sizing, StartupPromptResponse::Pending);
        let (response, output) = frame(&ctx, &mut prompt, Vec::new());
        assert_eq!(response, StartupPromptResponse::Pending);
        assert!(prompt.open);
        let painted = painted_text(&output);
        assert!(painted.contains("UPDATE AND RESTART"), "self-update button missing: {painted:?}");
        assert!(painted.contains("LATER"), "dismiss button missing: {painted:?}");
        assert!(!painted.contains("DOWNLOAD"), "self-updating copy must not offer the manual download button: {painted:?}");
        let card = rect_fills(&output).iter().any(|(_, fill)| *fill == DARK_CARD);
        assert!(card, "dialog card missing");
    }

    #[test]
    fn installing_prompt_paints_status_and_dismiss() {
        let ctx = dark_context();
        let mut prompt = prompt_for(true);
        prompt.is_installing = true;
        prompt.warn("Couldn't reach GitHub");
        // A new Area first measures itself invisibly; inspect the following visible frame.
        let (sizing, _) = frame(&ctx, &mut prompt, Vec::new());
        assert_eq!(sizing, StartupPromptResponse::Pending);
        let (response, output) = frame(&ctx, &mut prompt, Vec::new());
        assert_eq!(response, StartupPromptResponse::Pending);
        assert!(prompt.open);
        let painted = painted_text(&output);
        for expected in ["PhotoCraft", "Downloading and installing update…", "Couldn't reach GitHub", "DISMISS", "What's new"] {
            assert!(painted.contains(expected), "missing {expected:?} in painted text {painted:?}");
        }
        for absent in ["LATER", "DOWNLOAD", "UPDATE AND RESTART"] {
            assert!(!painted.contains(absent), "unexpected {absent:?} while installing: {painted:?}");
        }
        let fills = rect_fills(&output);
        let alert = fills.iter().any(|(_, fill)| *fill == DARK_STATUS);
        assert!(alert, "status alert frame missing: {fills:?}");
    }

    #[test]
    fn escape_dismisses_open_prompt() {
        let ctx = dark_context();
        let mut prompt = prompt_for(false);
        let (first, _) = frame(&ctx, &mut prompt, Vec::new());
        assert_eq!(first, StartupPromptResponse::Pending);
        assert!(prompt.open);
        let escape = Event::Key { key: Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
        let (dismissed, dismissed_output) = frame(&ctx, &mut prompt, vec![escape]);
        assert_eq!(dismissed, StartupPromptResponse::Later);
        assert!(!prompt.open);
        // The dismissing frame still paints the dialog; the closed state applies from the next frame on.
        assert!(!painted_text(&dismissed_output).is_empty(), "dismissing frame should have painted the dialog");
        let (later, closed_output) = frame(&ctx, &mut prompt, Vec::new());
        assert_eq!(later, StartupPromptResponse::Later);
        assert!(closed_output.shapes.is_empty(), "closed prompt painted {} shapes", closed_output.shapes.len());
    }

    #[test]
    fn closed_prompt_returns_later_without_painting() {
        let ctx = dark_context();
        let mut prompt = prompt_for(false);
        prompt.open = false;
        let (response, output) = frame(&ctx, &mut prompt, Vec::new());
        assert_eq!(response, StartupPromptResponse::Later);
        assert!(!prompt.open);
        assert!(output.shapes.is_empty(), "closed prompt painted {} shapes", output.shapes.len());
        assert!(painted_text(&output).is_empty());
    }
}
