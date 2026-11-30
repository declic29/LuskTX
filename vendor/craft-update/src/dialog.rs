//! Startup update prompt dialog for egui frontends.
//!
//! Lusk Texte : the window speaks French and wears the application's colours (its teal, rounded
//! corners, soft shadows) instead of the original's square, monospaced English card.

use egui::{Align, Align2, Color32, CornerRadius, Layout, RichText, Stroke, Vec2};

use crate::app::App;
use crate::release::Release;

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
    pub status_message: Option<String>,
    /// Lusk Texte : whether `status_message` reports a problem (shown in orange) rather than
    /// news (shown in the application's teal).
    pub status_is_error: bool,
    pub is_installing: bool,
}

/// Lusk Texte : the application's colours (`crates/ui-egui/src/theme.rs`).
const TEAL: Color32 = Color32::from_rgb(0x1D, 0x9C, 0x9B);
const TEAL_INK: Color32 = Color32::from_rgb(0x14, 0x75, 0x74);
const ORANGE: Color32 = Color32::from_rgb(0xC2, 0x5E, 0x14);

/// The card's colours for the light or dark theme.
struct Palette {
    card: Color32,
    border: Color32,
    text: Color32,
    muted: Color32,
    soft: Color32,
    accent: Color32,
    info_bg: Color32,
    info_text: Color32,
    alert_bg: Color32,
    alert_text: Color32,
}

impl Palette {
    fn for_theme(dark: bool) -> Self {
        if dark {
            Self {
                card: Color32::from_rgb(0x22, 0x2A, 0x2B),
                border: Color32::from_rgb(0x34, 0x45, 0x46),
                text: Color32::from_rgb(0xEE, 0xF4, 0xF4),
                muted: Color32::from_rgb(0xA4, 0xB4, 0xB4),
                soft: Color32::from_rgb(0x1B, 0x3B, 0x3B),
                accent: Color32::from_rgb(0x4F, 0xC3, 0xC1),
                info_bg: Color32::from_rgb(0x1B, 0x3B, 0x3B),
                info_text: Color32::from_rgb(0x9F, 0xE0, 0xDE),
                alert_bg: Color32::from_rgb(0x3D, 0x2A, 0x1E),
                alert_text: Color32::from_rgb(0xF2, 0xB0, 0x7E),
            }
        } else {
            Self {
                card: Color32::WHITE,
                border: Color32::from_rgb(0xD6, 0xEC, 0xEB),
                text: Color32::from_rgb(0x1F, 0x2D, 0x2D),
                muted: Color32::from_rgb(0x5E, 0x6E, 0x6E),
                soft: Color32::from_rgb(0xE8, 0xF5, 0xF4),
                accent: TEAL_INK,
                info_bg: Color32::from_rgb(0xE8, 0xF5, 0xF4),
                info_text: TEAL_INK,
                alert_bg: Color32::from_rgb(0xFF, 0xF3, 0xEA),
                alert_text: ORANGE,
            }
        }
    }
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
        }
    }

    /// Shows news (in teal) in the card.
    pub fn inform(&mut self, message: impl Into<String>) {
        self.status_message = Some(message.into());
        self.status_is_error = false;
    }

    /// Shows a problem (in orange) in the card.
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

        // Modal dimmed background overlay; it senses clicks so they don't reach widgets underneath.
        let screen_rect = ctx.content_rect();
        egui::Area::new(egui::Id::unique("craft_update_backdrop")).order(egui::Order::Middle).fixed_pos(screen_rect.min).show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen_rect.size(), egui::Sense::click_and_drag());
            ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha(90));
        });

        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            response = StartupPromptResponse::Later;
        }

        let colors = Palette::for_theme(ctx.theme() == egui::Theme::Dark);
        let icon = icon_texture(ctx, self.app);

        egui::Area::new(egui::Id::unique("craft_update.startup_prompt"))
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(colors.card)
                    .stroke(Stroke::new(1.0, colors.border))
                    .corner_radius(CornerRadius::same(16))
                    .shadow(egui::epaint::Shadow { offset: [0, 10], blur: 32, spread: 0, color: Color32::from_black_alpha(46) })
                    .inner_margin(egui::Margin::symmetric(24, 22))
                    .show(ui, |ui| {
                        ui.set_width(420.0);
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);

                        // Header: the app's icon, its name, the news and a close button.
                        ui.horizontal(|ui| {
                            let (badge, _) = ui.allocate_exact_size(Vec2::splat(48.0), egui::Sense::hover());
                            match &icon {
                                Some(texture) => {
                                    egui::Image::new(texture).fit_to_exact_size(badge.size()).paint_at(ui, badge);
                                }
                                None => {
                                    ui.painter().rect_filled(badge, CornerRadius::same(12), TEAL);
                                    let initial = self.app.name.chars().next().map(|c| c.to_string()).unwrap_or_default();
                                    ui.painter().text(badge.center(), Align2::CENTER_CENTER, initial, egui::FontId::proportional(22.0), Color32::WHITE);
                                }
                            }
                            ui.add_space(6.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 3.0;
                                ui.add_space(2.0);
                                ui.label(RichText::new(self.app.name).size(17.0).strong().color(colors.text));
                                ui.label(RichText::new("Nouvelle version disponible").size(12.5).color(colors.accent));
                            });

                            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                                // Two strokes, not a "✕" glyph: not every font has U+2715.
                                let (rect, close) = ui.allocate_exact_size(Vec2::splat(24.0), egui::Sense::click());
                                close.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Fermer"));
                                if close.hovered() {
                                    ui.painter().circle_filled(rect.center(), 12.0, colors.soft);
                                }
                                let color = if close.hovered() { colors.text } else { colors.muted };
                                let (center, reach) = (rect.center(), 4.5);
                                let stroke = Stroke::new(1.5, color);
                                ui.painter().line_segment([center + Vec2::new(-reach, -reach), center + Vec2::new(reach, reach)], stroke);
                                ui.painter().line_segment([center + Vec2::new(-reach, reach), center + Vec2::new(reach, -reach)], stroke);
                                if close.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    response = StartupPromptResponse::Later;
                                }
                            });
                        });

                        ui.add_space(12.0);

                        // The versions, in a soft pill.
                        egui::Frame::new().fill(colors.soft).corner_radius(CornerRadius::same(255)).inner_margin(egui::Margin::symmetric(12, 4)).show(
                            ui,
                            |ui| {
                                let versions = format!("Version {} (vous avez la {})", self.release.version_label(), self.running_version);
                                ui.label(RichText::new(versions).size(12.0).color(colors.accent));
                            },
                        );

                        ui.add_space(8.0);

                        if self.is_installing {
                            ui.horizontal(|ui| {
                                ui.add(egui::Spinner::new().color(TEAL));
                                ui.label(RichText::new("Téléchargement et installation de la mise à jour…").size(13.0).color(colors.text));
                            });
                        } else {
                            let desc = format!(
                                "{} {} est disponible, avec les dernières améliorations et corrections. Vos documents ne sont pas touchés.",
                                self.app.name,
                                self.release.version_label()
                            );
                            ui.label(RichText::new(desc).size(13.0).color(colors.muted));
                        }

                        if let Some(msg) = &self.status_message {
                            ui.add_space(6.0);
                            let (bg, fg) = if self.status_is_error { (colors.alert_bg, colors.alert_text) } else { (colors.info_bg, colors.info_text) };
                            egui::Frame::new().fill(bg).corner_radius(CornerRadius::same(10)).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(msg).size(12.5).color(fg));
                            });
                        }

                        ui.add_space(16.0);

                        // Footer: what's new, then the actions.
                        ui.horizontal(|ui| {
                            let what_new = egui::Hyperlink::from_label_and_url(RichText::new("Voir les nouveautés").size(12.5).color(colors.accent), &self.release.html_url);
                            ui.add(what_new);

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let primary = |label: &str| {
                                    egui::Button::new(RichText::new(label).size(13.0).strong().color(Color32::WHITE))
                                        .fill(TEAL)
                                        .stroke(Stroke::NONE)
                                        .corner_radius(CornerRadius::same(8))
                                        .min_size(Vec2::new(0.0, 34.0))
                                };
                                let secondary = |label: &str| {
                                    egui::Button::new(RichText::new(label).size(13.0).color(colors.text))
                                        .fill(colors.card)
                                        .stroke(Stroke::new(1.0, colors.border))
                                        .corner_radius(CornerRadius::same(8))
                                        .min_size(Vec2::new(0.0, 34.0))
                                };
                                if self.is_installing {
                                    if ui.add(secondary("Masquer")).clicked() {
                                        response = StartupPromptResponse::Later;
                                    }
                                } else {
                                    let (label, choice) = if self.is_self_updating {
                                        ("Mettre à jour et redémarrer", StartupPromptResponse::UpdateAndRestart)
                                    } else {
                                        ("Télécharger", StartupPromptResponse::Download)
                                    };
                                    if ui.add(primary(label)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        response = choice;
                                    }
                                    let later = ui.add(secondary("Plus tard"));
                                    if later.hovered() {
                                        ui.painter().rect_stroke(later.rect, CornerRadius::same(8), Stroke::new(1.0, colors.accent), egui::StrokeKind::Inside);
                                    }
                                    if later.clicked() {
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

/// Lusk Texte : the app's icon (`App::icon_png`) as a texture, decoded once.
fn icon_texture(ctx: &egui::Context, app: &App) -> Option<egui::TextureHandle> {
    let png = app.icon_png?;
    let id = egui::Id::unique(("craft_update.icon", app.id));
    if let Some(texture) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(texture);
    }
    let image = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let texture = ctx.load_texture("craft_update_icon", egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()), egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    Some(texture)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suite::PHOTOCRAFT;
    use egui::{Context, Event, FullOutput, Key, Modifiers, RawInput, Rect};

    const DARK_CARD: Color32 = Color32::from_rgb(0x22, 0x2A, 0x2B);
    const DARK_STATUS: Color32 = Color32::from_rgb(0x3D, 0x2A, 0x1E);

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
            "Nouvelle version disponible",
            "Version 0.2.0 (vous avez la 0.1.0)",
            "PhotoCraft 0.2.0 est disponible",
            "Voir les nouveautés",
            "Télécharger",
            "Plus tard",
        ] {
            assert!(painted.contains(expected), "missing {expected:?} in painted text {painted:?}");
        }
        assert!(!painted.contains("Mettre à jour et redémarrer"), "download branch must not offer the self-update button: {painted:?}");
        let fills = rect_fills(&output);
        let backdrop = fills.iter().any(|(rect, fill)| *fill == Color32::from_black_alpha(90) && rect.size() == screen().size());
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
        assert!(painted.contains("Mettre à jour et redémarrer"), "self-update button missing: {painted:?}");
        assert!(painted.contains("Plus tard"), "dismiss button missing: {painted:?}");
        assert!(!painted.contains("Télécharger"), "self-updating copy must not offer the manual download button: {painted:?}");
        let card = rect_fills(&output).iter().any(|(_, fill)| *fill == DARK_CARD);
        assert!(card, "dialog card missing");
    }

    #[test]
    fn installing_prompt_paints_status_and_dismiss() {
        let ctx = dark_context();
        let mut prompt = prompt_for(true);
        prompt.is_installing = true;
        prompt.warn("GitHub est injoignable");
        // A new Area first measures itself invisibly; inspect the following visible frame.
        let (sizing, _) = frame(&ctx, &mut prompt, Vec::new());
        assert_eq!(sizing, StartupPromptResponse::Pending);
        let (response, output) = frame(&ctx, &mut prompt, Vec::new());
        assert_eq!(response, StartupPromptResponse::Pending);
        assert!(prompt.open);
        let painted = painted_text(&output);
        for expected in ["PhotoCraft", "Téléchargement et installation de la mise à jour…", "GitHub est injoignable", "Masquer", "Voir les nouveautés"] {
            assert!(painted.contains(expected), "missing {expected:?} in painted text {painted:?}");
        }
        for absent in ["Plus tard", "Télécharger", "Mettre à jour et redémarrer"] {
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
