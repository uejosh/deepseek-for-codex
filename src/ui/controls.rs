use super::{INK, MUTED, OUTLINE, icons::Icon};
use crate::config::Model;
use eframe::egui::*;

pub fn setup_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        (
            "regular",
            include_bytes!("../../assets/Inter-Regular.otf").as_slice(),
        ),
        (
            "semibold",
            include_bytes!("../../assets/Inter-SemiBold.otf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(bytes).into());
    }
    let regular = fonts.families.get_mut(&FontFamily::Proportional).unwrap();
    regular.insert(0, "regular".into());
    let mut bold = regular.clone();
    bold.insert(0, "semibold".into());
    fonts
        .families
        .insert(FontFamily::Name("Inter Semibold".into()), bold);
    ctx.set_fonts(fonts);
    ctx.set_theme(Theme::Light);
    ctx.style_mut(|s| {
        s.visuals.selection.bg_fill = Color32::from_gray(205);
        s.visuals.selection.stroke = Stroke::new(1.0_f32, INK);
        s.visuals.text_cursor.stroke = Stroke::new(1.5_f32, INK);
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(14.));
        s.visuals.override_text_color = Some(INK);
    });
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("Inter Semibold".into()))
}

pub fn text(ui: &Ui, at: Pos2, label: &str, font: FontId, color: Color32) -> Rect {
    ui.painter()
        .text(at, Align2::LEFT_CENTER, label, font, color)
}

pub fn hit(ui: &Ui, rect: Rect, label: &str) -> Response {
    let r = ui
        .interact(rect, ui.make_persistent_id(label), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
    if r.has_focus() && !r.hovered() {
        ui.painter()
            .rect_stroke(rect.expand(2.), 8, (1.5, INK), StrokeKind::Outside);
    }
    r
}

pub fn nav(ui: &Ui, rect: Rect, label: &str, icon: Icon, active: bool) -> Response {
    let r = hit(ui, rect, label);
    if active || r.hovered() {
        let tone = if r.is_pointer_button_down_on() {
            220
        } else if active {
            231
        } else {
            237
        };
        ui.painter().rect_filled(rect, 7, Color32::from_gray(tone));
    }
    icon.draw(ui, rect.left_center() + vec2(20., 0.), 19.);
    let font = if active {
        bold(13.5)
    } else {
        FontId::proportional(13.5)
    };
    let bounds = text(ui, rect.left_center() + vec2(41., 0.), label, font, INK);
    if matches!(icon, Icon::Book) {
        Icon::Link.draw(ui, bounds.right_center() + vec2(11., 0.), 15.);
    }
    r
}

pub fn icon_button(ui: &Ui, center: Pos2, icon: Icon, label: &str) -> Response {
    let rect = Rect::from_center_size(center, Vec2::splat(29.));
    let r = hit(ui, rect, label);
    if r.hovered() {
        ui.painter().rect_filled(rect, 6, Color32::from_gray(239));
    }
    icon.draw(ui, center, 19.);
    r.on_hover_text(label)
}

pub fn action(ui: &Ui, rect: Rect, label: &str, primary: bool) -> bool {
    let r = hit(ui, rect, label);
    let tones = if primary {
        [17, 49, 68]
    } else {
        [237, 226, 216]
    };
    let index = if r.is_pointer_button_down_on() {
        2
    } else if r.hovered() {
        1
    } else {
        0
    };
    ui.painter()
        .rect_filled(rect, 7, Color32::from_gray(tones[index]));
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        if primary {
            bold(14.)
        } else {
            FontId::proportional(14.)
        },
        if primary { Color32::WHITE } else { INK },
    );
    r.clicked()
}

pub fn model_list(ui: &Ui, rect: Rect, selected: &mut Model, current: Option<Model>) {
    for (i, model) in Model::ALL.into_iter().enumerate() {
        let row = Rect::from_min_size(
            rect.min + vec2(0., i as f32 * rect.height() / 2.),
            vec2(rect.width(), rect.height() / 2.),
        );
        let response = ui
            .interact(row, ui.make_persistent_id(model.slug()), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if response.clicked() {
            *selected = model;
        }
        let checked = *selected == model;
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::RadioButton, true, checked, model.name())
        });
        let painter = ui.painter();
        if response.hovered() || response.has_focus() {
            painter.rect_filled(row.shrink(2.), 6, Color32::from_gray(247));
        }
        if response.has_focus() && !response.hovered() {
            painter.rect_stroke(row.shrink(2.), 6, (1., INK), StrokeKind::Inside);
        }
        let (icon, detail) = match model {
            Model::Flash => (Icon::Flash, "Fast responses with text and image input."),
            Model::Pro => (Icon::Layers, "Advanced reasoning for complex coding tasks."),
        };
        let left = row.left_center();
        icon.draw(ui, left + vec2(30., 0.), 23.);
        let bounds = text(ui, left + vec2(60., -10.), model.name(), bold(15.), INK);
        if current == Some(model) {
            text(
                ui,
                bounds.right_center() + vec2(10., 0.),
                "Current",
                FontId::proportional(12.),
                MUTED,
            );
        }
        text(
            ui,
            left + vec2(60., 10.),
            detail,
            FontId::proportional(13.),
            MUTED,
        );
        let radio = row.right_center() - vec2(26., 0.);
        let t = ui
            .ctx()
            .animate_bool_with_time(response.id.with("radio"), checked, 0.13);
        painter.circle_stroke(radio, 8., (1.15, MUTED));
        if t > 0. {
            painter.circle_filled(radio, 8.7 * t, INK);
            painter.circle_filled(radio, 3.5 * t, Color32::WHITE);
        }
    }
    ui.painter().line_segment(
        [rect.left_center(), rect.right_center()],
        (1., Color32::from_gray(211)),
    );
    ui.painter()
        .rect_stroke(rect, 8, (1., OUTLINE), StrokeKind::Inside);
}
