use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use crate::app::navigation::MainTab;
use crate::domain::experience::VisualSettings;
use crate::ui::theme::{
    colors, dimens, glass_frame, paint_glass_highlight, paint_icon, safe_bottom_inset, IconKind,
};

/// Barra inferior flotante de estilo Liquid Glass con las cuatro secciones principales.
pub fn floating_bottom_bar(
    ctx: &egui::Context,
    active: MainTab,
    visual: &VisualSettings,
) -> Option<MainTab> {
    let mut selected_tab = None;
    let content_rect = ctx.content_rect();
    let bar_width = (content_rect.width() - 24.0).clamp(260.0, 520.0);
    let bottom_margin = safe_bottom_inset();
    let bar_pos = Pos2::new(
        content_rect.center().x - bar_width * 0.5,
        content_rect.bottom() - bottom_margin - dimens::BOTTOM_BAR_HEIGHT,
    );

    let area_resp = egui::Area::new(egui::Id::unique("avora_bottom_bar"))
        .order(egui::Order::Foreground)
        .fixed_pos(bar_pos)
        .constrain(false)
        .show(ctx, |ui| {
            ui.set_width(bar_width);
            let frame_resp = glass_frame(visual, 28, 6, false).show(ui, |ui| {
                ui.set_width(bar_width - 14.0);
                ui.set_height(dimens::BOTTOM_BAR_HEIGHT - 14.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let item_w = (bar_width - 14.0 - 12.0) / 4.0;
                    let item_h = dimens::BOTTOM_BAR_HEIGHT - 14.0;

                    for tab in MainTab::ALL {
                        let is_active = tab == active;
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(item_w, item_h.max(dimens::MIN_TOUCH_TARGET)), Sense::click());

                        if is_active {
                            ui.painter().rect_filled(
                                rect,
                                CornerRadius::same(22),
                                colors::PRIMARY_SOFT,
                            );
                            ui.painter().rect_stroke(
                                rect,
                                CornerRadius::same(22),
                                Stroke::new(1.0, Color32::from_rgba_unmultiplied(139, 156, 255, 110)),
                                StrokeKind::Inside,
                            );
                        } else if resp.is_pointer_button_down_on() {
                            ui.painter().rect_filled(
                                rect,
                                CornerRadius::same(22),
                                Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                            );
                        }

                        let fg = if is_active {
                            colors::PRIMARY
                        } else {
                            colors::TEXT_SECONDARY
                        };
                        let icon = match tab {
                            MainTab::Home => IconKind::Home,
                            MainTab::Explore => IconKind::Explore,
                            MainTab::Journal => IconKind::Journal,
                            MainTab::Profile => IconKind::Profile,
                        };
                        paint_icon(
                            ui.painter(),
                            Pos2::new(rect.center().x, rect.top() + 18.0),
                            20.0,
                            icon,
                            fg,
                        );
                        ui.painter().text(
                            Pos2::new(rect.center().x, rect.bottom() - 12.0),
                            Align2::CENTER_CENTER,
                            tab.label(),
                            FontId::proportional(if is_active { 11.5 } else { 11.0 }),
                            fg,
                        );

                        if resp.clicked() {
                            selected_tab = Some(tab);
                        }
                    }
                });
            });
            paint_glass_highlight(ui.painter(), frame_resp.response.rect, 26.0);
        });

    // Asegurar que la barra no sea traspasada por toques de la pantalla inferior.
    let _ = area_resp;
    selected_tab
}

/// Dibuja un pequeño toast flotante de confirmación en la parte superior.
pub fn floating_toast(ctx: &egui::Context, text: &str, is_success: bool, visual: &VisualSettings) {
    let content_rect = ctx.content_rect();
    let width = (content_rect.width() - 32.0).clamp(220.0, 420.0);
    let pos = Pos2::new(
        content_rect.center().x - width * 0.5,
        content_rect.top() + crate::ui::theme::safe_top_inset() + 8.0,
    );

    egui::Area::new(egui::Id::unique("avora_toast"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pos)
        .interactable(false)
        .show(ctx, |ui| {
            ui.set_width(width);
            let accent = if is_success {
                colors::SUCCESS
            } else {
                colors::TEXT_SECONDARY
            };
            let frame = glass_frame(visual, 18, 12, true);
            let resp = frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                    paint_icon(
                        ui.painter(),
                        r.center(),
                        16.0,
                        if is_success { IconKind::Check } else { IconKind::Sparkle },
                        accent,
                    );
                    ui.label(
                        egui::RichText::new(text)
                            .size(13.5)
                            .color(colors::TEXT_PRIMARY),
                    );
                });
            });
            paint_glass_highlight(ui.painter(), resp.response.rect, 18.0);
        });

    let _ = Rect::NOTHING;
}
