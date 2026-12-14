use eframe::egui;
use egui::{Color32, Pos2, Rect, Rounding, Stroke, Vec2};

mod theme {
    use egui::Color32;
    pub const BG_BASE: Color32 = Color32::from_rgb(0x14, 0x16, 0x1A);
    pub const BG_PANEL: Color32 = Color32::from_rgb(0x1C, 0x1F, 0x24);
    pub const BG_ELEVATED: Color32 = Color32::from_rgb(0x24, 0x28, 0x30);
    pub const BG_VIEWPORT: Color32 = Color32::from_rgb(0x0E, 0x10, 0x14);
    pub const ACCENT: Color32 = Color32::from_rgb(0x8B, 0xFF, 0x4A);
    pub const TEXT: Color32 = Color32::from_rgb(0xE8, 0xEA, 0xED);
    pub const TEXT_DIM: Color32 = Color32::from_rgb(0x8A, 0x90, 0x99);
    pub const AXIS_X: Color32 = Color32::from_rgb(0xFF, 0x4B, 0x5E);
    pub const AXIS_Y: Color32 = Color32::from_rgb(0x4B, 0xFF, 0x88);
    pub const AXIS_Z: Color32 = Color32::from_rgb(0x4B, 0x9C, 0xFF);
}

#[derive(Clone)]
struct Object {
    name: String,
    pos: [f32; 3],
    size: [f32; 3],
    color: [u8; 3],
}

struct Roblender {
    objects: Vec<Object>,
    selected: Option<usize>,
    rotation: f32,
    last_frame: std::time::Instant,
    status: String,
}

impl Default for Roblender {
    fn default() -> Self {
        Self {
            objects: vec![Object {
                name: "Cube".into(),
                pos: [0.0, 0.5, 0.0],
                size: [1.0, 1.0, 1.0],
                color: [163, 162, 165],
            }],
            selected: Some(0),
            rotation: 0.0,
            last_frame: std::time::Instant::now(),
            status: "Готов к работе".into(),
        }
    }
}

impl Roblender {
    fn apply_theme(ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = theme::BG_BASE;
        style.visuals.window_fill = theme::BG_PANEL;
        style.visuals.extreme_bg_color = theme::BG_VIEWPORT;
        style.visuals.override_text_color = Some(theme::TEXT);
        style.visuals.widgets.inactive.bg_fill = theme::BG_ELEVATED;
        style.visuals.widgets.inactive.rounding = Rounding::same(12.0);
        style.visuals.widgets.hovered.bg_fill = theme::BG_ELEVATED;
        style.visuals.widgets.hovered.rounding = Rounding::same(12.0);
        style.visuals.widgets.active.bg_fill = theme::ACCENT;
        style.visuals.widgets.active.rounding = Rounding::same(12.0);
        style.visuals.selection.bg_fill = theme::ACCENT.linear_multiply(0.3);
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(16.0, 10.0);
        ctx.set_style(style);
    }

    fn project(&self, p: [f32; 3], rect: Rect) -> Pos2 {
        let (s, c) = self.rotation.sin_cos();
        let x = p[0] * c - p[2] * s;
        let z = p[0] * s + p[2] * c;
        let y = p[1];

        let fov = 3.0;
        let z_eye = (z + 5.0).max(0.1);
        let scale = fov / z_eye;

        Pos2::new(
            rect.center().x + x * scale * 100.0,
            rect.center().y - y * scale * 100.0,
        )
    }

    fn export_rbxlx(&self) -> Result<String, String> {
        use rbx_dom_weak::{InstanceBuilder, WeakDom};
        use rbx_types::{CFrame, Color3uint8, Material, Matrix3, Vector3};

        let mut dom = WeakDom::new(InstanceBuilder::new("DataModel"));
        let workspace = dom.create(dom.root().id(), InstanceBuilder::new("Workspace"));
        let model = dom.create(
            workspace,
            InstanceBuilder::new("Model").with_name("RoblenderExport"),
        );

        for obj in &self.objects {
            dom.create(
                model,
                InstanceBuilder::new("Part")
                    .with_name(obj.name.clone())
                    .with_property("Size", Vector3::new(obj.size[0], obj.size[1], obj.size[2]))
                    .with_property(
                        "CFrame",
                        CFrame::new(
                            Vector3::new(obj.pos[0], obj.pos[1], obj.pos[2]),
                            Matrix3::identity(),
                        ),
                    )
                    .with_property(
                        "Color3uint8",
                        Color3uint8::new(obj.color[0], obj.color[1], obj.color[2]),
                    )
                    .with_property("Material", Material::Plastic)
                    .with_property("Anchored", true)
                    .with_property("CanCollide", true),
            );
        }

        let path = std::env::temp_dir().join("roblender_export.rbxlx");
        let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        let mut writer = std::io::BufWriter::new(file);
        rbx_xml::to_writer_default(&mut writer, &dom, rbx_xml::EncodeOptions::default())
            .map_err(|e| e.to_string())?;

        Ok(path.display().to_string())
    }
}

impl eframe::App for Roblender {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = std::time::Instant::now();
        let dt = (now - self.last_frame).as_secs_f32();
        self.last_frame = now;
        self.rotation += dt * 0.5;
        ctx.request_repaint();

        egui::TopBottomPanel::top("top")
            .frame(egui::Frame::none().fill(theme::BG_PANEL).inner_margin(12.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("◉ Roblender")
                            .size(20.0)
                            .color(theme::ACCENT)
                            .strong(),
                    );
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            if ui.button("↥ Экспорт").clicked() {
                                match self.export_rbxlx() {
                                    Ok(p) => self.status = format!("Сохранено: {}", p),
                                    Err(e) => self.status = format!("Ошибка: {}", e),
                                }
                            }
                        },
                    );
                });
            });

        egui::TopBottomPanel::bottom("bottom")
            .frame(egui::Frame::none().fill(theme::BG_PANEL).inner_margin(12.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("＋ Куб").clicked() {
                        let n = self.objects.len();
                        self.objects.push(Object {
                            name: format!("Cube{}", n),
                            pos: [n as f32 * 1.5, 0.5, 0.0],
                            size: [1.0, 1.0, 1.0],
                            color: [163, 162, 165],
                        });
                        self.selected = Some(n);
                        self.status = format!("Добавлен Cube{}", n);
                    }
                    if ui.button("🗑 Удалить").clicked() {
                        if let Some(i) = self.selected {
                            self.objects.remove(i);
                            self.selected = None;
                            self.status = "Удалено".into();
                        }
                    }
                });
                ui.label(
                    egui::RichText::new(&self.status)
                        .size(12.0)
                        .color(theme::TEXT_DIM),
                );
            });

        egui::SidePanel::left("objects")
            .frame(egui::Frame::none().fill(theme::BG_PANEL).inner_margin(8.0))
            .exact_width(110.0)
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("Объекты")
                        .size(13.0)
                        .color(theme::TEXT_DIM),
                );
                for (i, obj) in self.objects.iter().enumerate() {
                    let selected = self.selected == Some(i);
                    let btn = egui::Button::new(egui::RichText::new(&obj.name).color(
                        if selected { theme::BG_BASE } else { theme::TEXT },
                    ))
                    .fill(if selected { theme::ACCENT } else { theme::BG_ELEVATED })
                    .rounding(Rounding::same(8.0))
                    .min_size(Vec2::new(95.0, 30.0));
                    if ui.add(btn).clicked() {
                        self.selected = Some(i);
                    }
                }
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(theme::BG_VIEWPORT))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let painter = ui.painter();

                let center = rect.center();
                for i in 1..10 {
                    let r = i as f32 * 30.0;
                    let alpha = ((1.0 - i as f32 / 10.0) * 40.0) as u8;
                    painter.circle_stroke(
                        center,
                        r,
                        Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(0x8B, 0xFF, 0x4A, alpha),
                        ),
                    );
                }

                for (i, obj) in self.objects.iter().enumerate() {
                    let selected = self.selected == Some(i);
                    let stroke = if selected {
                        Stroke::new(2.5, theme::ACCENT)
                    } else {
                        Stroke::new(
                            1.5,
                            Color32::from_rgb(obj.color[0], obj.color[1], obj.color[2]),
                        )
                    };

                    let hx = obj.size[0] / 2.0;
                    let hy = obj.size[1] / 2.0;
                    let hz = obj.size[2] / 2.0;
                    let corners = [
                        [obj.pos[0] - hx, obj.pos[1] - hy, obj.pos[2] - hz],
                        [obj.pos[0] + hx, obj.pos[1] - hy, obj.pos[2] - hz],
                        [obj.pos[0] + hx, obj.pos[1] + hy, obj.pos[2] - hz],
                        [obj.pos[0] - hx, obj.pos[1] + hy, obj.pos[2] - hz],
                        [obj.pos[0] - hx, obj.pos[1] - hy, obj.pos[2] + hz],
                        [obj.pos[0] + hx, obj.pos[1] - hy, obj.pos[2] + hz],
                        [obj.pos[0] + hx, obj.pos[1] + hy, obj.pos[2] + hz],
                        [obj.pos[0] - hx, obj.pos[1] + hy, obj.pos[2] + hz],
                    ];
                    let p: Vec<Pos2> = corners.iter().map(|c| self.project(*c, rect)).collect();

                    let edges = [
                        (0, 1), (1, 2), (2, 3), (3, 0),
                        (4, 5), (5, 6), (6, 7), (7, 4),
                        (0, 4), (1, 5), (2, 6), (3, 7),
                    ];
                    for (a, b) in edges {
                        painter.line_segment([p[a], p[b]], stroke);
                    }
                    for pos in &p {
                        painter.circle_filled(
                            *pos,
                            if selected { 4.0 } else { 2.5 },
                            if selected { theme::ACCENT } else { Color32::WHITE },
                        );
                    }
                }

                let ax = Pos2::new(rect.right() - 40.0, rect.bottom() - 40.0);
                painter.line_segment([ax, ax + Vec2::new(20.0, 0.0)], Stroke::new(2.0, theme::AXIS_X));
                painter.line_segment([ax, ax + Vec2::new(0.0, -20.0)], Stroke::new(2.0, theme::AXIS_Y));
                painter.line_segment([ax, ax + Vec2::new(-14.0, 14.0)], Stroke::new(2.0, theme::AXIS_Z));
            });
    }
}

// Заменяем старую fn main() на это:
#[cfg(not(target_os = "android"))]
fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([360.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Roblender",
        options,
        Box::new(|cc| {
            Roblender::apply_theme(&cc.egui_ctx);
            Ok(Box::new(Roblender::default()))
        }),
    );
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Roblender",
        options,
        Box::new(|cc| {
            Roblender::apply_theme(&cc.egui_ctx);
            Ok(Box::new(Roblender::default()))
        }),
    );
}
