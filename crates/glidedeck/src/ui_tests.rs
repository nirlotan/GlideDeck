//! End-to-end UI tests: the real app driven through egui_kittest with a real
//! wgpu device, so clicks and drags go through the same code paths as a user.
//!
//! Set `GLIDEDECK_SNAPSHOTS=<dir>` to also write screenshots for review.

use crate::app::{Tool, GlideDeckApp};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use glide_core::{Document, ElementKind};

fn harness(doc: Option<Document>) -> Harness<'static, GlideDeckApp> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1480.0, 920.0))
        .with_pixels_per_point(1.0)
        .wgpu()
        .build_eframe(move |cc| {
            let mut app = GlideDeckApp::new(cc, None).expect("app starts");
            if let Some(doc) = doc {
                app.doc = doc;
                app.history.reset(&app.doc);
                app.current_step = None;
            }
            app
        });
    h.ctx.set_theme(egui::ThemePreference::Light);
    h.run_steps(4);
    h
}

fn snapshot(h: &mut Harness<'_, GlideDeckApp>, name: &str) {
    let Some(dir) = std::env::var_os("GLIDEDECK_SNAPSHOTS") else { return };
    h.run_steps(3);
    let img = h.render().expect("render");
    let path = std::path::Path::new(&dir).join(format!("{name}.png"));
    img.save(&path).expect("save snapshot");
}

fn drag(h: &mut Harness<'_, GlideDeckApp>, from: Pos2, to: Pos2) {
    h.event(Event::PointerMoved(from));
    h.step();
    h.event(Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    let steps = 8;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        h.event(Event::PointerMoved(from + (to - from) * t));
        h.step();
    }
    h.event(Event::PointerButton { pos: to, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.step();
    h.step();
}

fn click(h: &mut Harness<'_, GlideDeckApp>, at: Pos2) {
    h.event(Event::PointerMoved(at));
    h.step();
    h.event(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    h.event(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.step();
    h.step();
}

fn canvas_center(h: &Harness<'_, GlideDeckApp>) -> Pos2 {
    h.state().canvas_rect.center()
}

#[test]
fn drawing_shapes_by_drag_and_click() {
    let mut h = harness(Some(Document::new("Shapes")));
    // Pick the rectangle tool from the tool rail, then drag it out.
    h.get_by_label("Rectangle").click();
    h.run_steps(2);
    assert_eq!(h.state().tool, Tool::Rect);

    let c = canvas_center(&h);
    drag(&mut h, c + egui::vec2(-300.0, -100.0), c + egui::vec2(-100.0, 20.0));
    let doc = &h.state().doc;
    assert_eq!(doc.elements.len(), 1, "drag should create a rectangle");
    let el = &doc.elements[0];
    let ElementKind::Rect(r) = &el.kind else { panic!("expected rect, got {:?}", el.kind) };
    let on_screen = egui::vec2((r.width * el.transform.scale * h.state().camera.zoom) as f32, (r.height * el.transform.scale * h.state().camera.zoom) as f32);
    assert!((on_screen.x - 200.0).abs() < 2.0 && (on_screen.y - 120.0).abs() < 2.0, "drawn size {on_screen:?}");
    assert_eq!(h.state().tool, Tool::Select, "tool returns to Select after drawing");

    // Ellipse by click (default size), via keyboard shortcut.
    h.key_press(Key::O);
    h.run_steps(2);
    click(&mut h, c + egui::vec2(200.0, 50.0));
    assert!(h.state().doc.elements.iter().any(|e| matches!(e.kind, ElementKind::Ellipse(_))));

    // Both actually render (drawn by the GPU renderer, not culled).
    h.run_steps(2);
    assert_eq!(h.state().stats.drawn, 2);
    snapshot(&mut h, "shapes");
}

#[test]
fn frames_become_slides_and_present() {
    let mut h = harness(Some(Document::new("Frames")));
    let c = canvas_center(&h);
    // Two frames: one drawn, one from the current view.
    h.key_press(Key::F);
    h.run_steps(2);
    drag(&mut h, c + egui::vec2(-320.0, -160.0), c + egui::vec2(-20.0, 10.0));
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
    h.run_steps(3);
    {
        let app = h.state();
        assert_eq!(app.doc.path.len(), 2, "each frame becomes a slide");
        let frame = app.doc.step_frame(0).expect("first slide has a frame");
        let ElementKind::Frame(f) = &frame.kind else { unreachable!() };
        assert!(f.is_invisible(), "frames are invisible by default");
        assert!((f.width / f.height - 16.0 / 9.0).abs() < 1e-6, "frames default to 16:9");
    }
    // Invisible frames are not drawn by the renderer.
    assert_eq!(h.state().stats.drawn, 0);
    snapshot(&mut h, "frames");

    // Present, advance, and exit.
    h.key_press(Key::F5);
    h.run_steps(3);
    assert!(h.state().presenting.is_some());
    h.key_press(Key::ArrowRight);
    for _ in 0..120 {
        h.step();
    }
    let step = h.state().presenting.as_ref().map(|p| p.step);
    assert_eq!(step, Some(1));
    snapshot(&mut h, "presenting");
    h.key_press(Key::Escape);
    h.run_steps(2);
    assert!(h.state().presenting.is_none());
    assert_eq!(h.state().current_step, Some(1));
}

#[test]
fn paste_text_and_import_image() {
    let mut h = harness(Some(Document::new("Media")));
    h.event(Event::Paste("Pasted from another app".into()));
    h.run_steps(3);
    assert!(h.state().doc.elements.iter().any(|e| matches!(&e.kind, ElementKind::Text(t) if t.content == "Pasted from another app")));

    // Import an image file: it is copied into assets/ and referenced relatively.
    let dir = std::env::temp_dir().join(format!("zc-ui-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("gradient.png");
    let img = image::RgbaImage::from_fn(320, 180, |x, y| image::Rgba([(x * 255 / 320) as u8, (y * 255 / 180) as u8, 200, 255]));
    img.save(&src).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().import_image_files(&ctx, &[src.clone()], None);
    h.run_steps(2);
    // Wait for the background decode.
    for _ in 0..200 {
        h.step();
        if h.state_mut().renderer.poll_images() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        } else {
            break;
        }
    }
    h.run_steps(2);
    let app = h.state();
    let img_el = app.doc.elements.iter().find(|e| matches!(e.kind, ElementKind::Image(_))).expect("image element");
    let ElementKind::Image(m) = &img_el.kind else { unreachable!() };
    assert!(m.path.starts_with("assets/"), "media is referenced relatively: {}", m.path);
    assert!(glide_core::assets::resolve(Some(&app.base_dir()), &m.path).exists());
    let json = app.doc.to_json();
    assert!(!json.contains("base64") && json.len() < 4000, "the JSON holds no media bytes");
    snapshot(&mut h, "media");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn demo_overview_snapshot() {
    let mut h = harness(None);
    h.run_steps(6);
    snapshot(&mut h, "editor");
    h.get_by_label("Slide").click();
    h.run_steps(2);
    h.state_mut().go_to_step(6);
    for _ in 0..90 {
        h.step();
    }
    snapshot(&mut h, "editor-slide");
    h.state_mut().selection = vec!["frame-sticker".into()];
    let ctx = h.ctx.clone();
    ctx.set_theme(egui::ThemePreference::Dark);
    h.run_steps(4);
    snapshot(&mut h, "editor-dark");
}

#[test]
fn icon_library_inserts_vector_icons() {
    let mut h = harness(Some(Document::new("Icons")));
    h.get_by_label("Icons").click();
    h.run_steps(3);
    assert!(h.state().icon_picker.open);
    h.state_mut().icon_picker.query = "rocket".into();
    h.state_mut().icon_picker.style = glide_core::IconStyle::Fill;
    h.run_steps(3);
    snapshot(&mut h, "icon-picker");
    h.get_by_label("Icon rocket-launch").click();
    h.run_steps(3);
    let icon = h.state().doc.elements.iter().find_map(|e| match &e.kind {
        ElementKind::Icon(i) => Some(i.clone()),
        _ => None,
    });
    let icon = icon.expect("icon inserted");
    assert_eq!(icon.name, "rocket-launch");
    assert_eq!(icon.style, glide_core::IconStyle::Fill);
    h.run_steps(2);
    assert_eq!(h.state().stats.drawn, 1, "icon renders as a vector mesh");
}

#[test]
fn layouts_themes_and_templates() {
    let mut h = harness(Some(Document::new("Design")));
    // Insert a layout: it becomes a frame + content and a new slide.
    h.get_by_label("Add a slide").click();
    h.run_steps(4);
    snapshot(&mut h, "layout-gallery");
    h.get_by_label("Insert layout Three points").click();
    for _ in 0..80 {
        h.step();
    }
    assert_eq!(h.state().doc.path.len(), 1);
    assert!(h.state().doc.elements.iter().any(|e| matches!(e.kind, ElementKind::Icon(_))));
    snapshot(&mut h, "layout-inserted");

    // A non-linear layout from further down the gallery.
    h.get_by_label("Add a slide").click();
    h.run_steps(4);
    h.get_by_label("Insert layout Venn").scroll_to_me();
    h.run_steps(4);
    h.get_by_label("Insert layout Venn").click();
    for _ in 0..80 {
        h.step();
    }
    assert_eq!(h.state().doc.path.len(), 2);
    assert_eq!(h.state().doc.elements.iter().filter(|e| matches!(e.name.as_str(), "Set 1" | "Set 2" | "Set 3")).count(), 3, "three Venn sets");

    // Switch theme from the Design tab (deck design shows with nothing selected).
    h.state_mut().selection.clear();
    h.get_by_label("Design").click();
    h.run_steps(2);
    h.get_by_label("Theme Midnight").click();
    h.run_steps(4);
    let doc = &h.state().doc;
    assert_eq!(doc.theme.as_ref().map(|t| t.name.as_str()), Some("Midnight"));
    assert!(doc.background_to.is_some(), "Midnight has a gradient background");
    snapshot(&mut h, "theme-midnight");

    // Start from a template.
    h.get_by_label("File").click();
    h.run_steps(2);
    h.get_by_label_contains("New from template").click();
    h.run_steps(6);
    snapshot(&mut h, "template-gallery");
    h.get_by_label("Use template Pitch deck").click();
    h.run_steps(6);
    let doc = &h.state().doc;
    assert_eq!(doc.title, "Pitch deck");
    assert!(doc.path.len() >= 6);
    snapshot(&mut h, "template-pitch");

    // One of the structural templates.
    h.get_by_label("File").click();
    h.run_steps(2);
    h.get_by_label_contains("New from template").click();
    h.run_steps(6);
    h.get_by_label("Use template Carousel").click();
    h.run_steps(6);
    let doc = &h.state().doc;
    assert_eq!(doc.title, "Carousel");
    assert_eq!(doc.theme.as_ref().map(|t| t.name.as_str()), Some("Dusk"));
    assert!(doc.elements.iter().filter(|e| e.parallax != 0.0).count() > 10, "a parallax backdrop");
    assert!(doc.path.iter().filter(|s| !s.builds.is_empty()).count() >= 6, "every slide builds in");
    snapshot(&mut h, "template-carousel");
}

#[test]
fn smart_guides_snap_while_dragging() {
    let mut doc = Document::new("Guides");
    for (id, x, y) in [("a", 0.0, 0.0), ("b", 300.0, 200.0)] {
        let mut el = glide_core::Element::new(ElementKind::Rect(glide_core::RectShape { width: 100.0, height: 100.0, fill: Some(glide_core::Color::rgb(90, 80, 230)), ..Default::default() }))
            .with_transform(glide_core::Transform { x, y, scale: 1.0, rotation: 0.0 });
        el.id = id.into();
        doc.add(el);
    }
    let mut h = harness(Some(doc));
    h.state_mut().camera = glide_core::Camera::default();
    h.run_steps(2);
    let vp = h.state().viewport();
    let rect = h.state().canvas_rect;
    let to_screen = |w: glam::DVec2| rect.min + egui::vec2(((w.x - 0.0) + vp.x / 2.0) as f32, ((w.y - 0.0) + vp.y / 2.0) as f32);
    // Drag b left so its x lands 4 px away from a's x: it should snap exactly.
    let from = to_screen(glam::DVec2::new(300.0, 200.0));
    let to = to_screen(glam::DVec2::new(4.0, 200.0));
    drag(&mut h, from, to);
    let b = h.state().doc.get("b").unwrap().transform;
    assert!((b.x - 0.0).abs() < 1e-6, "snapped to x=0, got {}", b.x);
    assert!((b.y - 200.0).abs() < 1e-6);
}

fn screen_of(h: &Harness<'_, GlideDeckApp>, world: glam::DVec2) -> Pos2 {
    let app = h.state();
    let s = app.camera.world_to_screen(world, app.viewport());
    app.canvas_rect.min + egui::vec2(s.x as f32, s.y as f32)
}

fn one_element(kind: ElementKind, id: &str) -> Document {
    let mut doc = Document::new("t");
    let mut el = zui_el(kind);
    el.id = id.into();
    doc.add(el);
    doc
}

fn zui_el(kind: ElementKind) -> glide_core::Element {
    glide_core::Element::new(kind)
}

#[test]
fn corner_handles_resize_uniformly_and_knob_rotates() {
    let icon = ElementKind::Icon(glide_core::Icon { name: "star".into(), style: glide_core::IconStyle::Fill, size: 100.0, color: glide_core::Color::rgb(240, 160, 30) });
    let mut h = harness(Some(one_element(icon, "i")));
    h.state_mut().camera = glide_core::Camera::default();
    h.state_mut().selection = vec!["i".into()];
    h.run_steps(2);
    // Drag the bottom-right corner (50, 50) out to (150, 150): scale doubles, top-left stays.
    let from = screen_of(&h, glam::DVec2::new(50.0, 50.0));
    let to = screen_of(&h, glam::DVec2::new(150.0, 150.0));
    drag(&mut h, from, to);
    let t = h.state().doc.get("i").unwrap().transform;
    assert!((t.scale - 2.0).abs() < 0.02, "scale {}", t.scale);
    assert!((t.x - 50.0).abs() < 1.0 && (t.y - 50.0).abs() < 1.0, "anchored at the opposite corner: {t:?}");
    // Rotate with the knob above the top edge, snapping with Shift is optional; free rotate here.
    h.state_mut().doc.get_mut("i").unwrap().transform = glide_core::Transform::default();
    h.run_steps(2);
    let knob = screen_of(&h, glam::DVec2::new(0.0, -50.0)) + egui::vec2(0.0, -26.0);
    let right = screen_of(&h, glam::DVec2::new(120.0, 0.0));
    drag(&mut h, knob, right);
    let r = h.state().doc.get("i").unwrap().transform.rotation;
    assert!((r - 90.0).abs() < 2.0, "rotated a quarter turn, got {r}");
}

#[test]
fn in_place_editing_types_hebrew_and_bullets() {
    let theme = glide_core::theme::default_theme();
    let mut t = theme.text_style(glide_core::TextRole::Body);
    t.content = "Hello".into();
    let mut h = harness(Some(one_element(ElementKind::Text(t), "t")));
    h.state_mut().camera = glide_core::Camera::default();
    h.run_steps(2);
    // Select it and press Enter to edit in place (everything selected), then type Hebrew.
    h.state_mut().selection = vec!["t".into()];
    h.run_steps(1);
    h.key_press(Key::Enter);
    h.run_steps(2);
    assert!(h.state().text_edit.is_some(), "editing started");
    h.event(Event::Text("שלום".into()));
    h.run_steps(1);
    h.key_press(Key::Enter);
    h.event(Event::Text("עולם".into()));
    h.run_steps(2);
    let content = match &h.state().doc.get("t").unwrap().kind {
        ElementKind::Text(t) => t.content.clone(),
        _ => unreachable!(),
    };
    assert_eq!(content, "שלום\nעולם");
    snapshot(&mut h, "editing-hebrew");
    h.key_press(Key::Escape);
    h.run_steps(2);
    assert!(h.state().text_edit.is_none());
    // Bullets, with the text box's properties showing in the Design tab.
    h.state_mut().selection = vec!["t".into()];
    h.run_steps(2);
    let ctx = h.ctx.clone();
    h.state_mut().perform(&ctx, crate::app::Action::Duplicate);
    let id = h.state().selection[0].clone();
    if let Some(ElementKind::Text(t)) = h.state_mut().doc.get_mut(&id).map(|e| &mut e.kind) {
        t.list = glide_core::ListStyle::Bullet;
    }
    h.run_steps(3);
    snapshot(&mut h, "bullets");
}

#[test]
fn svg_and_video_import_and_play() {
    let dir = std::env::temp_dir().join(format!("gd-media-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let svg = dir.join("logo.svg");
    std::fs::write(&svg, r##"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120"><defs><radialGradient id="g"><stop offset="0" stop-color="#ffd166"/><stop offset="1" stop-color="#ef476f"/></radialGradient></defs><circle cx="60" cy="60" r="56" fill="url(#g)"/><path d="M35 62 L54 80 L88 40" fill="none" stroke="#fff" stroke-width="10" stroke-linecap="round" stroke-linejoin="round"/></svg>"##).unwrap();
    let mut h = harness(Some(Document::new("Media")));
    let ctx = h.ctx.clone();
    h.state_mut().import_image_files(&ctx, &[svg], None);
    h.run_steps(3);
    assert!(h.state().doc.elements.iter().any(|e| matches!(e.kind, ElementKind::Svg(_))));
    assert_eq!(h.state().stats.drawn, 1, "svg renders as a vector mesh");

    let Some(ffmpeg) = glide_render::video::ffmpeg_path() else {
        eprintln!("FFmpeg not installed; skipping video playback");
        return;
    };
    let clip = dir.join("clip.mp4");
    let ok = std::process::Command::new(ffmpeg)
        .args(["-v", "error", "-y", "-f", "lavfi", "-i", "testsrc2=size=320x180:rate=30:duration=3", "-f", "lavfi", "-i", "sine=frequency=440:duration=3", "-shortest", "-pix_fmt", "yuv420p"])
        .arg(&clip)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    assert!(ok, "generate test clip");
    h.state_mut().import_video_files(&ctx, &[clip], None);
    let id = h.state().selection[0].clone();
    let path = match &h.state().doc.get(&id).unwrap().kind {
        ElementKind::Video(m) => m.path.clone(),
        _ => unreachable!(),
    };
    for _ in 0..300 {
        h.step();
        if matches!(h.state_mut().renderer.video_status(&path), glide_render::VideoStatus::Ready { .. }) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(matches!(h.state_mut().renderer.video_status(&path), glide_render::VideoStatus::Ready { .. }));
    assert!(h.state_mut().toggle_video(&id), "playback starts");
    for _ in 0..60 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    let position = match h.state_mut().renderer.video_status(&path) {
        glide_render::VideoStatus::Ready { position, .. } => position,
        other => panic!("{other:?}"),
    };
    assert!(position > 0.3, "video advanced to {position}s");
    snapshot(&mut h, "video");
    h.state_mut().renderer.pause_all_videos();
    std::fs::remove_dir_all(&dir).ok();
}

/// Regenerates the README screenshots:
/// `GLIDEDECK_SCREENSHOTS=docs/screenshots cargo test -p glidedeck readme_screenshots -- --ignored`
#[test]
#[ignore = "writes README screenshots; run explicitly"]
fn readme_screenshots() {
    let Some(dir) = std::env::var_os("GLIDEDECK_SCREENSHOTS") else { return };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |h: &mut Harness<'_, GlideDeckApp>, name: &str| {
        h.run_steps(4);
        h.render().expect("render").save(dir.join(format!("{name}.png"))).expect("save");
    };
    let build = |doc: Option<Document>| {
        let mut h = Harness::builder()
            .with_size(egui::vec2(1600.0, 960.0))
            .with_pixels_per_point(1.25)
            .wgpu()
            .build_eframe(move |cc| {
                let mut app = GlideDeckApp::new(cc, None).expect("app starts");
                if let Some(doc) = doc {
                    app.doc = doc;
                    app.history.reset(&app.doc);
                    app.current_step = Some(0);
                    app.pending_fit = true;
                }
                app
            });
        h.ctx.set_theme(egui::ThemePreference::Light);
        h.run_steps(6);
        h
    };
    let settle = |h: &mut Harness<'_, GlideDeckApp>| {
        for _ in 0..120 {
            h.step();
        }
    };

    // 1. The editor with the welcome canvas.
    let mut h = build(None);
    shot(&mut h, "editor");

    // 2. Design tab + a themed template in dark mode.
    let mut h = build(Some(crate::design::build_template(crate::design::Template::PitchDeck)));
    h.ctx.set_theme(egui::ThemePreference::Dark);
    h.state_mut().go_to_step(2);
    settle(&mut h);
    h.state_mut().selection.clear();
    h.state_mut().side_tab = crate::app::SideTab::Design;
    shot(&mut h, "design-dark");

    // 3. Template gallery.
    let mut h = build(None);
    h.state_mut().show_templates = true;
    for _ in 0..3 {
        shot(&mut h, "templates");
    }

    // 4. Slide layouts.
    let mut h = build(Some(crate::design::build_template(crate::design::Template::Blank)));
    h.state_mut().show_layouts = true;
    for _ in 0..3 {
        shot(&mut h, "layouts");
    }

    // 5. Icon library.
    let mut h = build(Some(crate::design::build_template(crate::design::Template::Blank)));
    h.state_mut().icon_picker.open = true;
    h.state_mut().icon_picker.query = "chart".into();
    h.state_mut().icon_picker.style = glide_core::IconStyle::Fill;
    shot(&mut h, "icons");

    // 6. Editing text in place, with numbering.
    let theme = glide_core::theme::theme_named(glide_core::theme::HOUSE_DARK).unwrap();
    let mut doc = Document::new("Launch plan");
    glide_core::theme::apply_theme(&mut doc, &theme);
    let mut heading = theme.text_style(glide_core::TextRole::Heading);
    heading.content = "Launch plan".into();
    heading.weight = 800;
    let mut h1 = glide_core::Element::new(ElementKind::Text(heading)).with_transform(glide_core::Transform { x: 0.0, y: -120.0, scale: 1.0, rotation: 0.0 });
    h1.id = "h".into();
    doc.add(h1);
    let mut body = theme.text_style(glide_core::TextRole::Body);
    body.content = "Vision and goals\nTimeline and milestones\nTeam and budget".into();
    body.list = glide_core::ListStyle::Numbered;
    body.font_size = 40.0;
    let mut b1 = glide_core::Element::new(ElementKind::Text(body)).with_transform(glide_core::Transform { x: 0.0, y: 40.0, scale: 1.0, rotation: 0.0 });
    b1.id = "b".into();
    doc.add(b1);
    let mut h = build(Some(doc));
    h.state_mut().selection = vec!["b".into()];
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(2);
    h.key_press_modifiers(Modifiers::COMMAND, Key::End);
    shot(&mut h, "text-editing");

    // 7. Presenting (fullscreen show, mid-path).
    let mut h = build(Some(crate::design::build_template(crate::design::Template::MindMap)));
    let ctx = h.ctx.clone();
    h.state_mut().start_presenting(&ctx, 2, Some(false));
    settle(&mut h);
    shot(&mut h, "present");

    // 8. Design check.
    let mut doc = crate::design::build_template(crate::design::Template::Journey);
    if let Some(ElementKind::Text(t)) = doc.elements.iter_mut().find(|e| matches!(e.kind, ElementKind::Text(_))).map(|e| &mut e.kind) {
        t.color = glide_core::Color::rgb(0xFF, 0xE8, 0xE0);
    }
    let mut h = build(Some(doc));
    h.state_mut().side_tab = crate::app::SideTab::Design;
    h.state_mut().design_check.open = true;
    shot(&mut h, "design-check");

    // 9. The Carousel template in the show, mid-path over its parallax backdrop.
    let mut h = build(Some(crate::design::build_template(crate::design::Template::Carousel)));
    let ctx = h.ctx.clone();
    h.state_mut().start_presenting(&ctx, 2, Some(false));
    settle(&mut h);
    // Mid-glide to the next slide: the layers drift at their own speeds.
    h.key_press(Key::ArrowRight);
    shot(&mut h, "carousel");

    // 10. The Animate tab, with click-order badges on an auto-animated slide.
    let mut doc = crate::design::build_template(crate::design::Template::PitchDeck);
    doc.path[2].builds = crate::anim::auto_builds(&doc, 2, &mut glide_render::TextEngine::new());
    let mut h = build(Some(doc));
    h.state_mut().side_tab = crate::app::SideTab::Animate;
    h.state_mut().go_to_step(2);
    settle(&mut h);
    shot(&mut h, "animate");

    // 11. Presenter view with speaker notes.
    let mut doc = crate::design::build_template(crate::design::Template::PitchDeck);
    doc.path[1].notes = "# Open strong
- Thank the hosts
- **One** number to remember: 87%
- Pause for questions".into();
    let mut h = build(Some(doc));
    let ctx = h.ctx.clone();
    h.state_mut().start_presenting(&ctx, 1, Some(true));
    settle(&mut h);
    shot(&mut h, "presenter");

    // 12. A PowerPoint deck, imported and arranged as a carousel.
    let pptx = std::env::temp_dir().join(format!("glidedeck-shot-{}.pptx", std::process::id()));
    std::fs::write(&pptx, include_bytes!("testdata/sample.pptx")).unwrap();
    let mut h = build(Some(Document::new("x")));
    let ctx = h.ctx.clone();
    h.state_mut().import_pptx(&ctx, &pptx);
    h.run_steps(3);
    let opts = crate::arrange::ArrangeOptions { tilt: false, ..Default::default() };
    crate::arrange::arrange(&mut h.state_mut().doc, crate::arrange::Arrangement::Carousel, &opts).unwrap();
    h.state_mut().fit_all(false);
    settle(&mut h);
    shot(&mut h, "pptx-carousel");
    std::fs::remove_file(&pptx).ok();
}

#[test]
fn delete_works_after_dragging_and_clicking_buttons() {
    let rect = |w| ElementKind::Rect(glide_core::RectShape { width: w, height: 100.0, fill: Some(glide_core::Color::rgb(90, 80, 230)), ..Default::default() });
    let mut doc = one_element(rect(100.0), "a");
    let mut b = zui_el(rect(100.0));
    b.id = "b".into();
    b.transform.x = 300.0;
    doc.add(b);
    let mut h = harness(Some(doc));
    h.state_mut().camera = glide_core::Camera::default();
    h.run_steps(2);
    // Move an object by dragging it, then press Delete.
    let a = screen_of(&h, glam::DVec2::ZERO);
    drag(&mut h, a, a + egui::vec2(40.0, 0.0));
    assert_eq!(h.state().selection, vec!["a".to_string()]);
    h.key_press(Key::Delete);
    h.run_steps(2);
    assert!(h.state().doc.get("a").is_none(), "Delete removes the dragged object");
    // Click a panel button (it keeps keyboard focus), select on the canvas, press Backspace.
    let at = screen_of(&h, glam::DVec2::new(300.0, 0.0));
    click(&mut h, at);
    let button = h.get_by_label_contains("Bring to front").rect();
    click(&mut h, button.center());
    assert_eq!(h.state().selection, vec!["b".to_string()]);
    h.key_press(Key::Backspace);
    h.run_steps(2);
    assert!(h.state().doc.get("b").is_none(), "Backspace removes it after a button click");

    // Edit a field in Properties, then go back to the canvas and press Delete.
    let mut c = zui_el(rect(100.0));
    c.id = "c".into();
    h.state_mut().doc.add(c);
    let at = screen_of(&h, glam::DVec2::ZERO);
    click(&mut h, at);
    assert_eq!(h.state().selection, vec!["c".to_string()]);
    let fields: Vec<_> = h.query_all(egui_kittest::kittest::By::new().role(egui::accesskit::Role::TextInput)).map(|n| n.rect()).collect();
    let field = fields[0];
    click(&mut h, field.center());
    h.event(Event::Text("x".into()));
    h.run_steps(2);
    let at = screen_of(&h, glam::DVec2::ZERO);
    click(&mut h, at);
    h.key_press(Key::Delete);
    h.run_steps(2);
    assert!(h.state().doc.get("c").is_none(), "Delete works after editing a Properties field");

    // Edit text in place on the canvas, finish, then delete another object.
    let mut t = zui_el(ElementKind::Text(glide_core::TextBlock::new("Hello")));
    t.id = "t".into();
    t.transform.y = 200.0;
    h.state_mut().doc.add(t);
    let mut d = zui_el(rect(100.0));
    d.id = "d".into();
    h.state_mut().doc.add(d);
    h.run_steps(2);
    h.state_mut().selection = vec!["t".into()];
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(2);
    assert!(h.state().text_edit.is_some(), "editing in place");
    h.event(Event::Text("!".into()));
    h.run_steps(2);
    h.key_press(Key::Escape);
    h.run_steps(2);
    assert!(h.state().text_edit.is_none());
    let at = screen_of(&h, glam::DVec2::ZERO);
    click(&mut h, at);
    assert_eq!(h.state().selection, vec!["d".to_string()]);
    h.key_press(Key::Delete);
    h.run_steps(2);
    assert!(h.state().doc.get("d").is_none(), "Delete works after editing text in place");
}

fn cursor_at(h: &mut Harness<'_, GlideDeckApp>, at: Pos2) -> egui::CursorIcon {
    h.event(Event::PointerMoved(at));
    h.run_steps(2);
    h.output().platform_output.cursor_icon
}

#[test]
fn resize_cursors_follow_each_corner_and_side() {
    let rect = ElementKind::Rect(glide_core::RectShape { width: 200.0, height: 120.0, fill: Some(glide_core::Color::rgb(90, 80, 230)), ..Default::default() });
    let mut h = harness(Some(one_element(rect, "r")));
    h.state_mut().camera = glide_core::Camera::default();
    h.state_mut().selection = vec!["r".into()];
    h.run_steps(2);
    let at = |h: &Harness<'_, GlideDeckApp>, x, y| screen_of(h, glam::DVec2::new(x, y));
    use egui::CursorIcon as C;
    let p = at(&h, -100.0, -60.0);
    assert_eq!(cursor_at(&mut h, p), C::ResizeNwSe, "top-left");
    let p = at(&h, 100.0, -60.0);
    assert_eq!(cursor_at(&mut h, p), C::ResizeNeSw, "top-right");
    let p = at(&h, 100.0, 60.0);
    assert_eq!(cursor_at(&mut h, p), C::ResizeNwSe, "bottom-right");
    let p = at(&h, -100.0, 60.0);
    assert_eq!(cursor_at(&mut h, p), C::ResizeNeSw, "bottom-left");
    let p = at(&h, 100.0, 0.0);
    assert_eq!(cursor_at(&mut h, p), C::ResizeHorizontal, "right side");
    let p = at(&h, 0.0, 60.0);
    assert_eq!(cursor_at(&mut h, p), C::ResizeVertical, "bottom side");

    // Dragging the bottom side stretches the height only; the top edge stays.
    let from = at(&h, 0.0, 60.0);
    let to = at(&h, 0.0, 160.0);
    drag(&mut h, from, to);
    let el = h.state().doc.get("r").unwrap().clone();
    let ElementKind::Rect(r) = &el.kind else { unreachable!() };
    assert!((r.width - 200.0).abs() < 1e-6 && (r.height - 220.0).abs() < 1.0, "{} × {}", r.width, r.height);
    assert!((el.transform.y - r.height / 2.0 - -60.0).abs() < 1.0, "top edge fixed at -60");
}

#[test]
fn text_side_handles_change_the_wrap_width() {
    let mut t = glide_core::TextBlock::new("A long sentence that will wrap onto several lines");
    t.font_size = 30.0;
    let mut h = harness(Some(one_element(ElementKind::Text(t), "t")));
    h.state_mut().camera = glide_core::Camera::default();
    h.state_mut().selection = vec!["t".into()];
    h.run_steps(2);
    let el0 = h.state().doc.get("t").unwrap().clone();
    let size0 = h.state_mut().renderer.local_size(&el0);
    let top0 = h.state().doc.get("t").unwrap().transform.y - size0.y / 2.0;
    let left0 = h.state().doc.get("t").unwrap().transform.x - size0.x / 2.0;
    // Drag the right side in to about a third of the width.
    let from = screen_of(&h, glam::DVec2::new(left0 + size0.x, top0 + size0.y / 2.0));
    let to = screen_of(&h, glam::DVec2::new(left0 + size0.x / 3.0, top0 + size0.y / 2.0));
    assert_eq!(cursor_at(&mut h, from), egui::CursorIcon::ResizeHorizontal);
    drag(&mut h, from, to);
    let el = h.state().doc.get("t").unwrap().clone();
    let ElementKind::Text(t) = &el.kind else { unreachable!() };
    let w = t.max_width.expect("a wrap width is set");
    assert!((w - size0.x / 3.0).abs() < 2.0, "width {w} vs {}", size0.x / 3.0);
    assert!((t.font_size - 30.0).abs() < 1e-9 && (el.transform.scale - 1.0).abs() < 1e-9, "the font is not scaled");
    let size1 = h.state_mut().renderer.local_size(&el);
    assert!(size1.y > size0.y * 2.0, "text reflowed onto more lines: {} → {}", size0.y, size1.y);
    assert!((el.transform.y - size1.y / 2.0 - top0).abs() < 1.0, "top edge stays put");
    assert!((el.transform.x - size1.x / 2.0 - left0).abs() < 1.0, "left edge stays put");
    snapshot(&mut h, "text-wrap-handles");
}

#[test]
fn drawing_a_frame_keeps_its_start_corner() {
    let mut h = harness(Some(Document::new("t")));
    h.state_mut().camera = glide_core::Camera::default();
    h.state_mut().tool = Tool::Frame;
    h.run_steps(2);
    let start = screen_of(&h, glam::DVec2::new(-200.0, -100.0));
    // A tall drag: the 16:9 frame must grow away from the start point, not around the middle.
    let end = screen_of(&h, glam::DVec2::new(-150.0, 150.0));
    drag(&mut h, start, end);
    let f = h.state().doc.elements.iter().find(|e| e.kind.is_frame()).expect("a frame").clone();
    let size = f.kind.intrinsic_size().unwrap() * f.transform.scale;
    let top_left = f.transform.position() - size / 2.0;
    assert!((top_left - glam::DVec2::new(-200.0, -100.0)).length() < 1.5, "start corner fixed: {top_left:?}");
    assert!((size.x / size.y - 16.0 / 9.0).abs() < 1e-6);
    // Dragging up and left grows the frame that way instead.
    h.state_mut().tool = Tool::Frame;
    h.run_steps(1);
    let start = screen_of(&h, glam::DVec2::new(300.0, 300.0));
    let end = screen_of(&h, glam::DVec2::new(100.0, 250.0));
    drag(&mut h, start, end);
    let f = h.state().doc.elements.iter().rfind(|e| e.kind.is_frame()).unwrap().clone();
    let size = f.kind.intrinsic_size().unwrap() * f.transform.scale;
    let bottom_right = f.transform.position() + size / 2.0;
    assert!((bottom_right - glam::DVec2::new(300.0, 300.0)).length() < 1.5, "start corner fixed: {bottom_right:?}");
}

#[test]
fn presenter_view_shows_notes_next_slide_and_controls() {
    let mut doc = crate::design::build_template(crate::design::Template::PitchDeck);
    doc.path[1].notes = "# Open strong\n- Thank the hosts\n- **One** number to remember\n1. Pause for questions".into();
    let mut h = harness(Some(doc));
    let ctx = h.ctx.clone();
    h.state_mut().start_presenting(&ctx, 1, Some(true));
    h.run_steps(6);
    assert!(h.state().presenting.as_ref().is_some_and(|p| p.console.is_some()), "presenter view is on");
    h.get_by_label_contains("Presenter view");
    h.get_by_label_contains("Slide 2 of");
    h.get_by_label_contains("Open strong");
    h.get_by_label_contains("Thank the hosts");
    for _ in 0..60 {
        h.step();
    }
    snapshot(&mut h, "presenter-view");

    // Keys pressed on the console drive the show.
    h.key_press(Key::ArrowRight);
    h.run_steps(2);
    assert_eq!(h.state().presenting.as_ref().unwrap().step, 2);
    h.get_by_label_contains("Slide 3 of");
    h.key_press(Key::B);
    h.run_steps(2);
    assert_eq!(h.state().presenting.as_ref().unwrap().blank, Some(egui::Color32::BLACK));
    h.key_press(Key::ArrowRight);
    h.run_steps(2);
    let p = h.state().presenting.as_ref().unwrap();
    assert_eq!((p.blank, p.step), (None, 2), "the first key after black just reveals the show");
    // Buttons.
    h.get_by_label_contains("Previous").click();
    h.run_steps(2);
    assert_eq!(h.state().presenting.as_ref().unwrap().step, 1);
    h.get_by_label_contains("End show").click();
    h.run_steps(3);
    assert!(h.state().presenting.is_none());
    assert_eq!(h.state().current_step, Some(1), "the editor returns to the last slide shown");
}

#[test]
fn rich_text_formatting_while_editing_in_place() {
    let mut t = glide_core::TextBlock::new("Make this bold");
    t.font_size = 48.0;
    let mut h = harness(Some(one_element(ElementKind::Text(t), "t")));
    h.state_mut().camera = glide_core::Camera::default();
    h.state_mut().selection = vec!["t".into()];
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(2);
    // Select "bold" (the last word) with Shift+⌥+Left (Shift+Ctrl+Left off the Mac), then Ctrl/⌘+B.
    let word = if h.ctx.os() == egui::os::OperatingSystem::Mac { Modifiers::ALT } else { Modifiers::COMMAND };
    h.key_press_modifiers(Modifiers::COMMAND, Key::End);
    h.key_press_modifiers(word | Modifiers::SHIFT, Key::ArrowLeft);
    h.run_steps(2);
    h.key_press_modifiers(Modifiers::COMMAND, Key::B);
    h.run_steps(2);
    let text = |h: &Harness<'_, GlideDeckApp>| match &h.state().doc.get("t").unwrap().kind {
        ElementKind::Text(t) => t.clone(),
        _ => unreachable!(),
    };
    let t = text(&h);
    assert_eq!(t.spans.len(), 1, "{:?}", t.spans);
    assert_eq!(&t.content[t.spans[0].start..t.spans[0].end], "bold");
    assert_eq!(t.spans[0].style.bold, Some(true));
    // The floating format bar shows Bold as on.
    assert!(h.state().current_format_state().unwrap().bold);
    snapshot(&mut h, "format-bar");

    // With no selection, Ctrl+U applies to what is typed next.
    h.key_press_modifiers(Modifiers::COMMAND, Key::End);
    h.run_steps(1);
    h.key_press_modifiers(Modifiers::COMMAND, Key::U);
    h.event(Event::Text(" now".into()));
    h.run_steps(2);
    let t = text(&h);
    assert_eq!(t.content, "Make this bold now");
    let now = t.spans.iter().find(|s| &t.content[s.start..s.end] == " now").expect("typed text is formatted");
    assert!(now.style.underline && now.style.bold == Some(true), "{:?}", t.spans);

    // The floating bar's buttons work on a selection too.
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.run_steps(2);
    h.get_by_label_contains("Italic").click();
    h.run_steps(2);
    let t = text(&h);
    assert!(t.range_all(0..t.content.len(), |s| t.is_italic(s)), "{:?}", t.spans);
    assert!(h.state().text_edit.is_some(), "clicking the bar keeps editing");

    // Properties edits keep formatting attached to its text.
    h.key_press(Key::Escape);
    h.run_steps(2);
    if let Some(ElementKind::Text(t)) = h.state_mut().doc.get_mut("t").map(|e| &mut e.kind) {
        t.set_content("Please make this bold now");
    }
    let t = text(&h);
    let bold: String = t.spans.iter().filter(|s| s.style.bold == Some(true)).map(|s| &t.content[s.start..s.end]).collect();
    assert_eq!(bold, "bold now");
}

#[test]
fn import_powerpoint_export_pdf_and_recent_files() {
    let dir = std::env::temp_dir().join(format!("glidedeck-ui-import-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pptx = dir.join("Quarterly.pptx");
    std::fs::write(&pptx, include_bytes!("testdata/sample.pptx")).unwrap();

    let mut h = harness(Some(Document::new("Before")));
    let ctx = h.ctx.clone();
    h.state_mut().import_pptx(&ctx, &pptx);
    h.run_steps(4);
    let app = h.state();
    assert_eq!(app.doc.path.len(), 5);
    assert!(app.is_dirty(), "an import is unsaved until you save it");
    assert!(app.recent.paths.iter().any(|p| p.ends_with("Quarterly.pptx")), "imports are listed as recent");
    let pic = app.doc.elements.iter().find_map(|e| match &e.kind {
        ElementKind::Image(m) => Some(m.path.clone()),
        _ => None,
    });
    let pic = pic.expect("the picture was imported");
    assert!(glide_core::assets::resolve(Some(&app.base_dir()), &pic).exists(), "pictures are stored with the document: {pic}");

    // File → Open recent lists it.
    h.get_by_label("File").click();
    h.run_steps(2);
    h.get_by_label_contains("Open recent").hover();
    h.run_steps(3);
    let entries = h.query_all(egui_kittest::kittest::By::new().label_contains("Quarterly.pptx").role(egui::accesskit::Role::Button)).count();
    assert_eq!(entries, 1, "one recent-file entry");

    // PDF export renders every slide with the editor's renderer.
    let out = dir.join("deck.pdf");
    let doc = h.state().doc.clone();
    let report = crate::pdf::export(&mut h.state_mut().renderer, &doc, &out, crate::pdf::PdfOptions { width_px: 640, quality: 80 }).unwrap();
    assert_eq!(report.pages, 5);
    let bytes = std::fs::read(&out).unwrap();
    assert!(bytes.starts_with(b"%PDF-1.7") && bytes.len() == report.bytes);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn arrange_slides_dialog_rearranges_an_imported_deck() {
    let dir = std::env::temp_dir().join(format!("glidedeck-ui-arrange-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pptx = dir.join("deck.pptx");
    std::fs::write(&pptx, include_bytes!("testdata/sample.pptx")).unwrap();
    let mut h = harness(Some(Document::new("x")));
    let ctx = h.ctx.clone();
    h.state_mut().import_pptx(&ctx, &pptx);
    h.run_steps(3);
    let before = h.state().doc.clone();

    // Arrange sits on the path strip.
    h.get_by_label("Arrange slides").click();
    h.run_steps(3);
    assert!(h.state().arrange_dialog.is_some());
    h.get_by_label("Arrange as Orbits").click();
    h.run_steps(3);
    snapshot(&mut h, "arrange-dialog");
    h.get_by_label_contains("Arrange 5 slides").click();
    h.run_steps(4);
    let app = h.state();
    assert!(app.arrange_dialog.is_none());
    assert_eq!(app.doc.path.len(), 7, "five slides plus an overview at each end");
    let first = app.doc.step_frame(1).unwrap().transform.position();
    assert!(first.length() < 1.0, "Orbits puts the first slide at the center: {first:?}");
    // One undo restores the import.
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(3);
    assert_eq!(h.state().doc, before);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn animate_tab_adds_builds_previews_and_the_show_plays_them() {
    let doc = crate::design::build_template(crate::design::Template::PitchDeck);
    let mut h = harness(Some(doc));
    h.state_mut().go_to_step(1);
    h.run_steps(90);
    h.get_by_label("Animate").click();
    h.run_steps(2);
    h.get_by_label("Auto-animate").click();
    h.run_steps(3);
    let auto = h.state().doc.path[1].builds.clone();
    assert!(auto.len() >= 2, "the slide's content cascades in: {auto:?}");
    assert_eq!(auto[0].trigger, glide_core::Trigger::AfterPrevious, "and plays on arrival");
    assert!(h.state().anim_preview.is_some(), "auto-animate previews the slide on the canvas");
    snapshot(&mut h, "animate-preview");
    for _ in 0..600 {
        if h.state().anim_preview.is_none() {
            break;
        }
        h.step();
    }
    assert!(h.state().anim_preview.is_none(), "the preview ends by itself");

    // Spotlight the first object on a click, from the Animate tab's menu.
    let target = auto[0].element.clone();
    h.state_mut().selection = vec![target.clone()];
    h.run_steps(2);
    h.get_by_label("Emphasis").click();
    h.run_steps(2);
    h.get_by_label_contains("Spotlight").click();
    h.run_steps(3);
    let builds = h.state().doc.path[1].builds.clone();
    let last = builds.last().unwrap();
    assert_eq!((last.element.as_str(), last.effect, last.trigger), (target.as_str(), glide_core::Effect::Spotlight, glide_core::Trigger::OnClick));
    h.get_by_label_contains("Slide 2 · click 2");
    for _ in 0..600 {
        if h.state().anim_preview.is_none() {
            break;
        }
        h.step();
    }
    snapshot(&mut h, "animate-tab");

    // The show: the cascade plays on arrival, a click plays the spotlight,
    // the next click moves on; going back undoes the spotlight first.
    let ctx = h.ctx.clone();
    h.state_mut().start_presenting(&ctx, 1, Some(false));
    let settle = |h: &mut Harness<'_, GlideDeckApp>| {
        for _ in 0..600 {
            h.step();
            let app = h.state();
            let p = app.presenting.as_ref().unwrap();
            if !app.nav.is_animating() && !p.builds.running(&app.doc, h.ctx.input(|i| i.time)) {
                break;
            }
        }
    };
    settle(&mut h);
    let starts = |h: &Harness<'_, GlideDeckApp>| h.state().presenting.as_ref().unwrap().builds.starts.clone();
    let s = starts(&h);
    assert!(s[0].is_some() && s.last().unwrap().is_none(), "arrived: cascade played, spotlight waiting: {s:?}");
    h.key_press(Key::ArrowRight);
    h.run_steps(4);
    snapshot(&mut h, "show-spotlight");
    settle(&mut h);
    assert_eq!(h.state().presenting.as_ref().unwrap().step, 1, "the click played the spotlight instead of moving on");
    assert!(starts(&h).iter().all(Option::is_some));
    h.key_press(Key::ArrowLeft);
    h.run_steps(2);
    assert_eq!(h.state().presenting.as_ref().unwrap().step, 1);
    assert!(starts(&h).last().unwrap().is_none(), "back takes the spotlight back");
    h.key_press(Key::ArrowRight);
    h.run_steps(2);
    settle(&mut h);
    h.key_press(Key::ArrowRight);
    h.run_steps(2);
    assert_eq!(h.state().presenting.as_ref().unwrap().step, 2, "then the next click moves on");
    h.key_press(Key::ArrowLeft);
    h.run_steps(2);
    let p = h.state().presenting.as_ref().unwrap();
    assert_eq!(p.step, 1);
    assert!(p.builds.starts.iter().all(Option::is_some), "coming back shows the slide fully built");
    h.key_press(Key::Escape);
    h.run_steps(2);
}

#[test]
fn speaker_notes_panel_about_window_and_single_screen_presenter_view() {
    let doc = crate::design::build_template(crate::design::Template::PitchDeck);
    let mut h = harness(Some(doc));
    h.state_mut().go_to_step(1);
    h.run_steps(8);
    // The Slide tab edits the current slide's notes.
    assert!(h.query_all(egui_kittest::kittest::By::new().label_contains("Speaker notes")).count() >= 1);
    let field = h.query_all(egui_kittest::kittest::By::new().role(egui::accesskit::Role::MultilineTextInput)).map(|n| n.rect()).next_back().expect("notes field");
    click(&mut h, egui::pos2(field.center().x, field.center().y));
    h.event(Event::Text("Stress the 87% number".into()));
    h.run_steps(2);
    assert_eq!(h.state().doc.path[1].notes, "Stress the 87% number");
    h.key_press(Key::Escape);
    h.run_steps(2);
    snapshot(&mut h, "notes-panel");

    // Help → About GlideDeck.
    h.get_by_label("Help").click();
    h.run_steps(2);
    h.get_by_label_contains("About GlideDeck").click();
    h.run_steps(3);
    assert!(h.state().updater.open);
    h.get_by_label_contains(&format!("Version {}", env!("CARGO_PKG_VERSION")));
    h.get_by_label_contains("Check for updates");
    h.get_by_label_contains("GlideDeck on GitHub");
    h.get_by_label_contains("Support GlideDeck");
    snapshot(&mut h, "about");
    h.state_mut().updater.open = false;
    h.run_steps(2);

    // Presenter view on one screen: no audience window over the notes. (With a
    // second display connected, the audience view opens on it straight away.)
    let second_display = crate::displays::list().len() > 1;
    let ctx = h.ctx.clone();
    h.state_mut().start_presenting(&ctx, 1, Some(true));
    h.run_steps(6);
    let console = |h: &Harness<'_, GlideDeckApp>| h.state().presenting.as_ref().and_then(|p| p.console.as_ref()).map(|c| c.audience_open);
    assert_eq!(console(&h), Some(second_display), "on one screen the console shows the live slide itself");
    h.get_by_label_contains("Stress the 87% number");
    if !second_display {
        h.get_by_label_contains("Open audience window").click();
        h.run_steps(3);
        assert_eq!(console(&h), Some(true));
    }
    h.key_press(Key::Escape);
    h.run_steps(2);
    assert!(h.state().presenting.is_none());
}

#[test]
fn clicking_the_slide_in_presenter_view_moves_the_show() {
    let mut doc = crate::design::build_template(crate::design::Template::PitchDeck);
    for s in &mut doc.path {
        s.builds.clear();
    }
    let mut h = harness(Some(doc));
    let ctx = h.ctx.clone();
    h.state_mut().start_presenting(&ctx, 0, Some(true));
    h.run_steps(6);
    let step = |h: &Harness<'_, GlideDeckApp>| h.state().presenting.as_ref().map(|p| p.step);
    // The current slide fills the console's left column.
    let slide = Pos2::new(400.0, 300.0);
    click(&mut h, slide);
    h.run_steps(2);
    assert_eq!(step(&h), Some(1), "a click on the slide moves on");
    h.event(Event::PointerButton { pos: slide, button: PointerButton::Secondary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    h.event(Event::PointerButton { pos: slide, button: PointerButton::Secondary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(3);
    assert_eq!(step(&h), Some(0), "a right-click goes back");
    h.key_press(Key::Escape);
    h.run_steps(2);
    assert!(h.state().presenting.is_none());
}

#[test]
fn font_picker_lists_computer_fonts_and_sets_one() {
    let t = glide_core::TextBlock::new("Hello");
    let mut h = harness(Some(one_element(ElementKind::Text(t), "t")));
    let families = h.state().renderer.text.families();
    let Some(family) = families.iter().find(|f| f.as_str() != "sans-serif").cloned() else { return };
    h.state_mut().camera = glide_core::Camera::default();
    h.state_mut().selection = vec!["t".into()];
    h.run_steps(3);
    h.get_by_label_contains("sans-serif").click();
    h.run_steps(3);
    // The popup's search box is the newest text field.
    snapshot(&mut h, "font-picker-open");
    h.get_all_by_role(egui::accesskit::Role::TextInput).last().unwrap().type_text(&family);
    h.run_steps(3);
    snapshot(&mut h, "font-picker");
    h.get_by_label(&format!("Font {family}")).click();
    h.run_steps(3);
    let ElementKind::Text(t) = &h.state().doc.get("t").unwrap().kind else { unreachable!() };
    assert_eq!(t.font_family, family);
    // The web page export sits next to the other exports.
    h.get_by_label_contains("Export").click();
    h.run_steps(2);
    let _ = h.get_by_label_contains("Web page");
}

#[test]
fn hebrew_in_the_properties_field_edits_in_visual_order() {
    let t = glide_core::TextBlock::new("שלום");
    let mut h = harness(Some(one_element(ElementKind::Text(t), "t")));
    h.state_mut().camera = glide_core::Camera::default();
    h.state_mut().selection = vec!["t".into()];
    h.run_steps(4);
    let field = h.get_all_by_role(egui::accesskit::Role::MultilineTextInput).find(|n| n.value().as_deref() == Some("שלום"));
    let field = field.unwrap_or_else(|| h.get_all_by_role(egui::accesskit::Role::TextInput).find(|n| n.value().as_deref() == Some("שלום")).expect("text field"));
    // The line is right-aligned, so clicking the empty left part lands at the end.
    let r = field.rect();
    h.event(Event::PointerMoved(Pos2::new(r.left() + 12.0, r.top() + 10.0)));
    h.event(Event::PointerButton { pos: Pos2::new(r.left() + 12.0, r.top() + 10.0), button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.event(Event::PointerButton { pos: Pos2::new(r.left() + 12.0, r.top() + 10.0), button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(3);
    h.event(Event::Text("!".into()));
    h.run_steps(2);
    let content = |h: &Harness<'_, GlideDeckApp>| match &h.state().doc.get("t").unwrap().kind {
        ElementKind::Text(t) => t.content.clone(),
        _ => unreachable!(),
    };
    assert_eq!(content(&h), "שלום!");
    // → walks right on screen, which is backwards through Hebrew.
    h.key_press(Key::ArrowRight);
    h.run_steps(1);
    h.key_press(Key::ArrowRight);
    h.run_steps(1);
    h.event(Event::Text("-".into()));
    h.run_steps(2);
    assert_eq!(content(&h), "שלו-ם!");
    snapshot(&mut h, "hebrew-properties");
}

#[test]
fn autosave_writes_the_file_once_changes_settle() {
    let dir = std::env::temp_dir().join(format!("gd-autosave-ui-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("talk.glide.json");
    let doc = Document::new("Talk");
    doc.save(&file).unwrap();
    let mut h = harness(Some(doc.clone()));
    h.state_mut().path = Some(file.clone());
    h.state_mut().saved = doc;
    h.run_steps(2);
    h.state_mut().insert_text_role(glide_core::TextRole::Title);
    h.state_mut().focus_text_editor = false;
    h.run_steps(2);
    assert!(h.state().is_dirty());
    // A quarter of a second per step: give it a few seconds.
    for _ in 0..16 {
        h.run_steps(1);
    }
    assert!(!h.state().is_dirty(), "saved by AutoSave");
    assert_eq!(Document::load(&file).unwrap().elements.len(), 1);

    // Turned off, changes wait for an explicit save.
    h.state_mut().autosave.enabled = false;
    h.state_mut().insert_text_role(glide_core::TextRole::Body);
    h.state_mut().focus_text_editor = false;
    for _ in 0..16 {
        h.run_steps(1);
    }
    assert!(h.state().is_dirty());
    assert_eq!(Document::load(&file).unwrap().elements.len(), 1);
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn web_videos_show_their_poster_and_offer_the_browser() {
    let mut h = harness(Some(Document::new("Web")));
    h.state_mut().camera = glide_core::Camera::default();
    let meta = crate::webvideo::WebVideoMeta { url: "https://youtu.be/dQw4w9WgXcQ".into(), title: "A talk".into(), poster: None, size: (1280.0, 720.0) };
    let id = h.state_mut().add_web_video(meta, None);
    h.run_steps(4);
    let el = h.state().doc.get(&id).unwrap().clone();
    let ElementKind::Video(m) = &el.kind else { panic!("a video") };
    assert_eq!(m.url.as_deref(), Some("https://youtu.be/dQw4w9WgXcQ"));
    assert_eq!(el.name, "A talk");
    assert!(!m.path.is_empty(), "a poster is stored even without a thumbnail");
    // Nothing goes over the network just by showing it.
    assert!(!matches!(h.state_mut().renderer.video_status(m.source()), glide_render::VideoStatus::Loading));
    for _ in 0..20 {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    snapshot(&mut h, "web-video");
}

#[test]
fn unsaved_work_is_kept_and_recovered_after_a_crash() {
    let dir = std::env::temp_dir().join(format!("gd-recovery-ui-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    // A session with unsaved work keeps a recovery copy.
    let mut h = harness(Some(Document::new("Draft")));
    h.state_mut().autosave = crate::autosave::AutoSave::new(Some(dir.clone()));
    h.run_steps(2);
    h.state_mut().insert_text_role(glide_core::TextRole::Title);
    h.state_mut().focus_text_editor = false;
    for _ in 0..28 {
        h.run_steps(1);
    }
    let copies = || std::fs::read_dir(dir.join("recovery")).map(|d| d.count()).unwrap_or(0);
    assert_eq!(copies(), 2, "a copy and its details");
    // Closing normally removes it.
    h.state_mut().autosave.discard_copy();
    assert_eq!(copies(), 0);

    // A copy left behind by a session that crashed is offered on the next start.
    let mut lost = Document::new("Lost talk");
    lost.add(glide_core::Element::new(ElementKind::Text(glide_core::TextBlock::new("Keep me"))));
    let old = crate::autosave::now_unix() - 3600;
    let meta = crate::autosave::Meta { original: None, base_dir: dir.clone(), title: "Lost talk".into(), saved: old, heartbeat: old, pid: 1 };
    crate::autosave::write_copy(&dir, "1-1", &lost, &meta).unwrap();
    let mut h = harness(None);
    h.state_mut().autosave = crate::autosave::AutoSave::new(Some(dir.clone()));
    h.run_steps(3);
    snapshot(&mut h, "recover-dialog");
    h.get_by_label("Recover").click();
    h.run_steps(3);
    assert_eq!(h.state().doc.title, "Lost talk");
    assert!(h.state().is_dirty(), "recovered work is unsaved until saved");
    assert!(h.state().autosave.found.is_empty());
    assert!(h.query_by_label("Recover unsaved work").is_none());
    std::fs::remove_dir_all(dir).ok();
}

/// `GLIDEDECK_WEB_VIDEO=<direct video link> cargo test -p glidedeck web_video_plays -- --ignored`
#[test]
#[ignore = "needs the network and FFmpeg"]
fn web_video_plays_in_the_editor() {
    let Some(url) = std::env::var_os("GLIDEDECK_WEB_VIDEO") else { return };
    let mut h = harness(Some(Document::new("Web")));
    h.state_mut().camera = glide_core::Camera::default();
    let meta = crate::webvideo::WebVideoMeta { url: url.to_string_lossy().into_owned(), title: "Clip".into(), poster: None, size: (640.0, 360.0) };
    let id = h.state_mut().add_web_video(meta, None);
    h.run_steps(2);
    assert!(h.state_mut().toggle_video(&id), "asked to play");
    let source = url.to_string_lossy().into_owned();
    let mut playing = false;
    for _ in 0..100 {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(50));
        if let glide_render::VideoStatus::Ready { playing: true, position, .. } = h.state_mut().renderer.video_status(&source)
            && position > 0.5
        {
            playing = true;
            break;
        }
    }
    snapshot(&mut h, "web-video-playing");
    assert!(playing, "streams and plays");
}

#[test]
fn command_search_finds_commands_and_slides() {
    let doc = crate::design::build_template(crate::design::Template::PitchDeck);
    let mut h = harness(Some(doc));
    h.state_mut().current_step = Some(0);
    h.run_steps(2);
    // Ctrl/Cmd+K opens it; typing narrows the list; Enter runs the first match.
    h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    h.run_steps(3);
    assert!(h.state().palette.open);
    h.event(Event::Text("caro".into()));
    h.run_steps(3);
    h.get_by_label_contains("Run Arrange slides");
    snapshot(&mut h, "command-search");
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert!(!h.state().palette.open, "running a command closes the search");
    assert!(h.state().arrange_dialog.is_some(), "the command ran");
    h.state_mut().arrange_dialog = None;

    // The button in the top bar opens it too, and slides are found by name.
    h.get_by_label("Search or run a command").click();
    h.run_steps(3);
    assert!(h.state().palette.open);
    h.event(Event::Text("slide 3".into()));
    h.run_steps(3);
    h.get_by_label_contains("Run Go to slide 3").click();
    h.run_steps(3);
    assert_eq!(h.state().current_step, Some(2));

    // Escape closes it without running anything.
    h.key_press_modifiers(Modifiers::COMMAND, Key::K);
    h.run_steps(3);
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert!(!h.state().palette.open);
}

/// Records the README animations as PNG frame sequences (one folder each):
/// `GLIDEDECK_GIF_FRAMES=<dir> cargo test -p glidedeck readme_gif_frames -- --ignored`
/// then `docs/make-gifs.sh <dir>` turns them into GIFs with FFmpeg.
#[test]
#[ignore = "writes frames for the README GIFs; run explicitly"]
fn readme_gif_frames() {
    let Some(dir) = std::env::var_os("GLIDEDECK_GIF_FRAMES") else { return };
    let dir = std::path::PathBuf::from(dir);
    let build = |size: egui::Vec2| {
        let mut h = Harness::builder().with_size(size).with_pixels_per_point(1.0).wgpu().build_eframe(move |cc| GlideDeckApp::new(cc, None).expect("app starts"));
        h.ctx.set_theme(egui::ThemePreference::Dark);
        h.run_steps(8);
        h
    };
    /// Captures every fourth step (15 frames a second) for `seconds`.
    struct Recorder {
        dir: std::path::PathBuf,
        n: usize,
    }
    impl Recorder {
        fn new(dir: std::path::PathBuf) -> Self {
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Recorder { dir, n: 0 }
        }
        fn roll(&mut self, h: &mut Harness<'_, GlideDeckApp>, seconds: f32) {
            for _ in 0..(seconds * 15.0).round() as usize {
                for _ in 0..4 {
                    h.step();
                }
                h.render().expect("render").save(self.dir.join(format!("{:04}.png", self.n))).expect("save");
                self.n += 1;
            }
        }
    }

    // 1. The tour: the show flies from the overview into each tilted slab.
    let mut h = build(egui::vec2(960.0, 540.0));
    let ctx = h.ctx.clone();
    h.state_mut().start_presenting(&ctx, 0, Some(false));
    let mut rec = Recorder::new(dir.join("tour"));
    rec.roll(&mut h, 1.2);
    for hold in [2.6, 1.0, 2.4, 2.0, 2.0, 2.0] {
        h.key_press(Key::ArrowRight);
        rec.roll(&mut h, hold);
    }

    // 2. Zooming: into the portal, a million times deeper, and back out.
    let mut h = build(egui::vec2(960.0, 540.0));
    let ctx = h.ctx.clone();
    h.state_mut().start_presenting(&ctx, 7, Some(false));
    for _ in 0..200 {
        h.step();
    }
    let mut rec = Recorder::new(dir.join("zoom"));
    rec.roll(&mut h, 0.6);
    for hold in [2.2, 3.0, 3.0, 3.0, 2.6] {
        h.key_press(Key::ArrowRight);
        rec.roll(&mut h, hold);
    }

    // 3. The editor: pick stops on the path strip, then switch the app between dark and light from the command search.
    let mut h = build(egui::vec2(1200.0, 750.0));
    let mut rec = Recorder::new(dir.join("editor"));
    rec.roll(&mut h, 1.0);
    for stop in ["Slide 3: Infinite canvas", "Slide 9: Portal", "Slide 1: Overview"] {
        let at = h.get_by_label(stop).rect().center();
        click(&mut h, at);
        rec.roll(&mut h, 2.0);
    }
    for query in ["light theme", "dark theme"] {
        h.key_press_modifiers(Modifiers::COMMAND, Key::K);
        rec.roll(&mut h, 0.5);
        for ch in query.chars() {
            h.event(Event::Text(ch.to_string()));
            rec.roll(&mut h, 0.14);
        }
        rec.roll(&mut h, 0.6);
        h.key_press(Key::Enter);
        rec.roll(&mut h, 1.8);
    }
}

// --- 0.3.0: lines, groups, tables and charts, find, preferences, tour -------------------

fn boxed(id: &str, x: f64, y: f64) -> glide_core::Element {
    let mut el = zui_el(ElementKind::Rect(glide_core::RectShape { width: 120.0, height: 80.0, corner_radius: 0.0, fill: Some(glide_core::Color::rgb(60, 90, 200)), gradient: None, stroke: None }));
    el.id = id.into();
    el.transform.x = x;
    el.transform.y = y;
    el
}

fn right_click(h: &mut Harness<'_, GlideDeckApp>, at: Pos2) {
    h.event(Event::PointerMoved(at));
    h.step();
    h.event(Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    h.event(Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(3);
}

#[test]
fn arrows_connect_objects_and_follow_them() {
    let mut doc = Document::new("Lines");
    doc.add(boxed("a", -250.0, 0.0));
    doc.add(boxed("b", 250.0, 0.0));
    let mut h = harness(Some(doc));
    h.get_by_label("Arrow").click();
    h.run_steps(2);
    assert_eq!(h.state().tool, Tool::Arrow);
    let (a, b) = (screen_of(&h, glam::DVec2::new(-250.0, 0.0)), screen_of(&h, glam::DVec2::new(250.0, 0.0)));
    drag(&mut h, a, b);
    h.run_steps(3);
    let line_of = |h: &Harness<'_, GlideDeckApp>| h.state().doc.elements.iter().find(|e| matches!(e.kind, ElementKind::Line(_))).cloned().expect("an arrow was drawn");
    let before = line_of(&h);
    let ElementKind::Line(l) = &before.kind else { unreachable!() };
    assert_eq!((l.from.as_deref(), l.to.as_deref()), (Some("a"), Some("b")), "both ends attach to the boxes they were dropped on");
    assert_eq!(l.end, glide_core::LineEnd::Arrow);
    let world = l.length * before.transform.scale;
    assert!((world - 380.0).abs() < 2.0, "the arrow runs between the boxes' facing edges, got {world}");
    assert_eq!(h.state().tool, Tool::Select);

    // Moving a box takes the arrow's end with it.
    h.state_mut().doc.get_mut("b").unwrap().transform.y = 300.0;
    h.run_steps(3);
    let after = line_of(&h);
    assert!(after.transform.rotation.abs() > 5.0, "the arrow turns towards the moved box");
    assert!(after.transform.y > before.transform.y + 50.0);
    snapshot(&mut h, "connector");

    // A plain line in empty space attaches to nothing.
    h.key_press(Key::L);
    h.run_steps(2);
    assert_eq!(h.state().tool, Tool::Line);
    let c = canvas_center(&h);
    drag(&mut h, c + egui::vec2(-80.0, -260.0), c + egui::vec2(120.0, -220.0));
    let free = h.state().doc.elements.iter().filter_map(|e| if let ElementKind::Line(l) = &e.kind { Some(l.clone()) } else { None }).find(|l| l.from.is_none()).expect("a free line");
    assert_eq!((free.start, free.end, free.to), (glide_core::LineEnd::None, glide_core::LineEnd::None, None));
}

/// The menus are grouped by what they do, and none is a long list of everything.
#[test]
fn menus_are_grouped_by_what_they_do() {
    use crate::app::{Action, Tool};
    use crate::menus::{Item, Menu, menus};
    fn actions(items: &[Item], out: &mut Vec<Action>) {
        for item in items {
            match item {
                Item::Command { action, .. } => out.push(action.clone()),
                Item::Submenu { items, .. } => actions(items, out),
                Item::Separator => {}
            }
        }
    }
    let h = harness(None);
    let titles = |m: &[Menu]| m.iter().map(|m| m.title).collect::<Vec<_>>();
    let window = menus(h.state(), &h.ctx, false);
    assert_eq!(titles(&window), ["File", "Edit", "Insert", "Arrange", "View", "Help"]);
    assert_eq!(titles(&menus(h.state(), &h.ctx, true)), ["File", "Edit", "Insert", "Arrange", "View", "Present", "Help"]);

    for menu in &window {
        let rows = menu.items.iter().filter(|i| !matches!(i, Item::Separator)).count();
        assert!(rows <= 16, "{} holds {rows} rows", menu.title);
    }

    // Everything Edit used to hold is still in a menu.
    let mut all = Vec::new();
    for menu in &window {
        actions(&menu.items, &mut all);
    }
    use crate::design::AlignOp;
    for action in [
        Action::Group,
        Action::Ungroup,
        Action::BringToFront,
        Action::SendToBack,
        Action::Align(AlignOp::Left),
        Action::Align(AlignOp::DistributeV),
        Action::ShowArrange,
        Action::ToggleDesignCheck,
        Action::ShowFind,
        Action::CheckSpelling,
        Action::EditLink,
        Action::CopyStyle,
        Action::PasteStyle,
        Action::ShowPreferences,
        Action::SetTool(Tool::Rect),
        Action::SetTool(Tool::Arrow),
        Action::ShowIcons,
    ] {
        assert!(all.contains(&action), "{action:?} is in a menu");
    }
    let arrange = &window[3];
    let mut held = Vec::new();
    actions(&arrange.items, &mut held);
    assert!(held.contains(&Action::Group) && held.contains(&Action::ShowArrange) && !held.contains(&Action::Cut));
}

/// Options show a tick, a submenu opens beside its row, and both themes draw the same menu.
#[test]
fn view_menu_ticks_options_and_opens_a_submenu() {
    use crate::theme::icon;
    let mut h = harness(None);
    h.ctx.set_theme(egui::ThemePreference::Dark);
    h.run_steps(2);
    let grid = h.state().show_grid;
    h.get_by_label("View").click();
    h.run_steps(2);
    h.get_by_label_contains(&format!("{} Appearance", icon::CIRCLE_HALF)).hover();
    h.run_steps(4);
    snapshot(&mut h, "view-menu-dark");
    assert!(h.query_by_label_contains("Match the system").is_some(), "the submenu is open");
    h.get_by_label_contains(&format!("{} Grid", icon::CHECK)).click();
    h.run_steps(3);
    assert_eq!(h.state().show_grid, !grid, "the option was switched");
    assert!(h.query_by_label_contains("Slide outlines").is_none(), "choosing closes the menu");
}

#[test]
fn group_and_ungroup_from_the_arrange_menu() {
    use crate::theme::icon;
    let mut doc = Document::new("Groups");
    doc.add(boxed("a", -250.0, 0.0));
    doc.add(boxed("b", 0.0, 0.0));
    doc.add(boxed("c", 250.0, 0.0));
    let mut h = harness(Some(doc));
    h.state_mut().selection = vec!["a".into(), "b".into()];
    h.run_steps(2);
    h.get_by_label("Arrange").click();
    h.run_steps(2);
    snapshot(&mut h, "arrange-menu");
    h.get_by_label_contains(&format!("{} Group", icon::SELECTION_PLUS)).click();
    h.run_steps(3);
    let group = h.state().doc.get("a").unwrap().group.clone();
    assert!(group.is_some(), "the two boxes are grouped");
    assert_eq!(h.state().doc.get("b").unwrap().group, group);
    assert_eq!(h.state().doc.get("c").unwrap().group, None);

    // Clicking one member selects the whole group.
    h.state_mut().selection.clear();
    h.run_steps(2);
    let at = screen_of(&h, glam::DVec2::new(-250.0, 0.0));
    click(&mut h, at);
    let mut sel = h.state().selection.clone();
    sel.sort();
    assert_eq!(sel, ["a", "b"]);

    // A copy is a group of its own.
    h.key_press_modifiers(Modifiers::COMMAND, Key::D);
    h.run_steps(3);
    assert_eq!(h.state().doc.elements.len(), 5);
    let copies: Vec<_> = h.state().selection.iter().map(|id| h.state().doc.get(id).unwrap().group.clone()).collect();
    assert_eq!(copies.len(), 2);
    assert!(copies[0].is_some() && copies[0] == copies[1] && copies[0] != group);

    // Ungroup frees the copies and leaves the originals together.
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::G);
    h.run_steps(3);
    assert!(h.state().selection.iter().all(|id| h.state().doc.get(id).unwrap().group.is_none()));
    assert_eq!(h.state().doc.get("a").unwrap().group, group);

    // Right-click selects what is under the pointer and offers what can be done with it.
    h.state_mut().selection.clear();
    h.run_steps(2);
    let at = screen_of(&h, glam::DVec2::new(250.0, 0.0));
    right_click(&mut h, at);
    assert_eq!(h.state().selection, ["c"]);
    snapshot(&mut h, "context-menu");
    h.get_by_label_contains("Copy style").click();
    h.run_steps(3);
    assert!(h.state().style_clip.is_some(), "the menu's command ran");
}

#[test]
fn tables_and_charts_are_built_and_redrawn() {
    let mut h = harness(Some(Document::new("Smart")));
    h.get_by_label("Insert").click();
    h.run_steps(2);
    h.get_by_label_contains("Table…").click();
    h.run_steps(3);
    snapshot(&mut h, "table-dialog");
    h.get_by_label("Insert table").click();
    h.run_steps(4);
    let texts = |h: &Harness<'_, GlideDeckApp>| h.state().doc.elements.iter().filter_map(|e| if let ElementKind::Text(t) = &e.kind { Some(t.content.clone()) } else { None }).collect::<Vec<_>>();
    assert_eq!(h.state().doc.smart.len(), 1);
    assert_eq!(texts(&h).len(), 9, "three rows of three cells");
    assert_eq!(texts(&h)[0], "Column 1");
    let group = h.state().doc.smart[0].group.clone();
    assert!(h.state().doc.elements.iter().all(|e| e.group.as_deref() == Some(group.as_str())));
    assert_eq!(h.state().selection.len(), h.state().doc.elements.len(), "the new table is selected as a whole");

    // A cell typed on the canvas survives a redraw from the dialog.
    let cell = h.state().doc.elements.iter().find(|e| matches!(&e.kind, ElementKind::Text(t) if t.content.is_empty())).unwrap().id.clone();
    if let Some(ElementKind::Text(t)) = h.state_mut().doc.get_mut(&cell).map(|e| &mut e.kind) {
        t.set_content("42".to_owned());
    }
    h.run_steps(2);
    h.get_by_label("Design").click();
    h.run_steps(2);
    h.get_by_label_contains("Edit table").click();
    h.run_steps(3);
    h.get_by_label("Update table").click();
    h.run_steps(4);
    assert_eq!(h.state().doc.smart.len(), 1);
    assert_eq!(texts(&h).len(), 9);
    assert!(texts(&h).contains(&"42".to_owned()));

    // A chart next to it.
    h.get_by_label("Insert").click();
    h.run_steps(2);
    h.get_by_label_contains("Chart…").click();
    h.run_steps(3);
    snapshot(&mut h, "chart-dialog");
    h.get_by_label("Insert chart").click();
    h.run_steps(4);
    assert_eq!(h.state().doc.smart.len(), 2);
    assert!(h.state().doc.elements.iter().any(|e| e.name.starts_with("Bar ")));
    snapshot(&mut h, "table-and-chart");

    // Deleting the chart forgets its data.
    h.key_press(Key::Delete);
    h.run_steps(3);
    assert_eq!(h.state().doc.smart.len(), 1);
}

#[test]
fn find_and_replace_footer_preferences_and_tour() {
    let mut text = glide_core::theme::default_theme().text_style(glide_core::TextRole::Body);
    text.set_content("Hello world, wide world".to_owned());
    let mut h = harness(Some(one_element(ElementKind::Text(text), "t")));
    h.key_press_modifiers(Modifiers::COMMAND, Key::F);
    h.run_steps(3);
    assert!(h.state().find.open);
    h.state_mut().find.query = "WORLD".into();
    h.state_mut().find.replace = "deck".into();
    h.run_steps(2);
    h.get_by_label_contains("1 of 2");
    snapshot(&mut h, "find-and-replace");
    h.get_by_label("Replace all").click();
    h.run_steps(3);
    let ElementKind::Text(t) = &h.state().doc.get("t").unwrap().kind else { unreachable!() };
    assert_eq!(t.content, "Hello deck, wide deck");
    h.state_mut().find.open = false;
    h.run_steps(2);

    // Slide numbers are switched on from the deck's design.
    h.state_mut().selection.clear();
    h.get_by_label("Design").click();
    h.run_steps(2);
    h.get_by_label("Number the slides").click();
    h.run_steps(2);
    assert!(h.state().doc.footer.numbers);

    // Preferences: on Windows and Linux under Edit (a Mac has Settings in the application menu).
    h.get_by_label("Edit").click();
    h.run_steps(2);
    h.get_by_label_contains("Preferences…").click();
    h.run_steps(3);
    assert!(h.state().show_prefs);
    let was = h.state().scroll_pans;
    h.get_by_label("Trackpad mode").click();
    h.run_steps(2);
    assert_eq!(h.state().scroll_pans, !was);
    snapshot(&mut h, "preferences");
    h.state_mut().show_prefs = false;
    h.run_steps(2);

    // The tour, from Help.
    h.get_by_label("Help").click();
    h.run_steps(2);
    h.get_by_label_contains("Take the tour").click();
    h.run_steps(3);
    assert_eq!(h.state().tour, Some(0));
    h.get_by_label("Next").click();
    h.run_steps(3);
    assert_eq!(h.state().tour, Some(1));
    snapshot(&mut h, "tour");
    h.get_by_label("Skip the tour").click();
    h.run_steps(3);
    assert_eq!(h.state().tour, None);
}

#[test]
fn design_tab_names_things_plainly() {
    let mut h = harness(Some(one_element(boxed("a", 0.0, 0.0).kind, "a")));
    h.state_mut().selection = vec!["a".into()];
    h.run_steps(2);
    h.get_by_label("Design").click();
    h.run_steps(3);
    h.get_by_label_contains("Parallax depth");
    h.get_by_label_contains("Advanced");
    assert_eq!(h.query_all(egui_kittest::kittest::By::new().label("Id")).count(), 0, "the id is tucked away under Advanced");
    // The rail says what each tool is.
    for tool in ["Select", "Hand", "Text", "Rectangle", "Ellipse", "Line", "Arrow"] {
        h.get_by_label(tool);
    }
    assert_eq!(h.query_all(egui_kittest::kittest::By::new().label("Templates")).count(), 0);
    snapshot(&mut h, "design-tab");
}

#[test]
fn a_list_becomes_an_infographic_and_changes_style() {
    use crate::infographic::{read, InfographicStyle};
    let mut h = harness(Some(Document::new("Infographics")));
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::B);
    h.run_steps(4);
    assert!(h.state().infographic.is_some(), "the shortcut opens the window");
    snapshot(&mut h, "infographic-empty");
    h.state_mut().infographic.as_mut().unwrap().source = "Better meetings\n- Set a goal: One decision.\n- Invite 7 people: No more.\n- שלום: עולם\n- End with owners".into();
    h.run_steps(4);
    snapshot(&mut h, "infographic-typed");

    // Swap the second icon in the icon library.
    h.get_by_label("Change icon 2").click();
    h.run_steps(3);
    h.state_mut().icon_picker.query = "acorn".into();
    h.run_steps(3);
    h.get_by_label("Icon acorn").click();
    h.run_steps(3);
    assert!(!h.state().icon_picker.open);
    h.get_by_label("Use style Bloom").click();
    h.run_steps(4);
    assert!(h.state().infographic.is_none(), "choosing a style closes the window");
    let frame = h.state().doc.path[0].frame.clone();
    let (style, outline) = read(&h.state().doc, &frame).expect("an infographic slide");
    assert_eq!(style, InfographicStyle::Bloom);
    assert_eq!(outline.title, "Better meetings");
    assert_eq!(outline.bullets.len(), 4);
    assert_eq!(outline.bullets[1].icon.as_deref(), Some("acorn"));
    assert_eq!(h.state().selection, std::slice::from_ref(&frame));

    // Change the style from the side panel, on the same slide.
    h.get_by_label("Design").click();
    h.run_steps(3);
    h.get_by_label("Change infographic…").click();
    h.run_steps(4);
    snapshot(&mut h, "infographic-change");
    h.get_by_label("Use style Skyline").click();
    h.run_steps(4);
    assert_eq!(h.state().doc.path.len(), 1);
    let (style, again) = read(&h.state().doc, &frame).unwrap();
    assert_eq!((style, again), (InfographicStyle::Skyline, outline));
    for _ in 0..90 {
        h.step();
    }
    snapshot(&mut h, "infographic-skyline");

    // One undo goes back to the first style.
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(3);
    assert_eq!(read(&h.state().doc, &frame).unwrap().0, InfographicStyle::Bloom);
}

#[test]
fn a_new_slide_has_one_window_with_two_tabs() {
    let mut h = harness(Some(Document::new("New slide")));
    h.get_by_label("Add a slide").click();
    h.run_steps(4);
    assert!(h.state().show_layouts);

    // The other tab, and back: the list typed there is kept.
    h.get_by_label_contains("Infographic from a list").click();
    h.run_steps(4);
    assert!(h.state().infographic.is_some() && !h.state().show_layouts);
    h.state_mut().infographic.as_mut().unwrap().source = "- One\n- Two\n- Three".into();
    h.run_steps(3);
    h.get_by_label_contains("Layouts").click();
    h.run_steps(4);
    assert!(h.state().infographic.is_none() && h.state().show_layouts);
    h.get_by_label_contains("Infographic from a list").click();
    h.run_steps(4);
    assert_eq!(h.state().infographic.as_ref().unwrap().source, "- One\n- Two\n- Three");

    // An empty slide from either tab closes the window.
    h.get_by_label_contains("From this view").click();
    h.run_steps(4);
    assert_eq!(h.state().doc.path.len(), 1);
    assert!(h.state().infographic.is_none() && !h.state().show_layouts);
    h.get_by_label("Add a slide").click();
    h.run_steps(4);
    h.get_by_label_contains("Draw it").click();
    h.run_steps(3);
    assert_eq!(h.state().tool, crate::app::Tool::Frame);
    assert!(!h.state().show_layouts);
}

#[test]
fn a_text_box_turns_into_an_infographic() {
    use crate::infographic::{read, InfographicStyle};
    let mut doc = Document::new("Convert");
    let theme = glide_core::theme::default_theme();
    let frame = doc.add(zui_el(ElementKind::Frame(glide_core::Frame::widescreen(1600.0))));
    doc.path.push(glide_core::Step::new(&frame));
    let list = doc.add(zui_el(crate::layouts::bullets(&theme, "Fast: ships daily\nSafe: tested\nLoved: by 40 teams", 40.0, 900.0)));
    let mut h = harness(Some(doc));
    h.state_mut().selection = vec![list.clone()];
    h.run_steps(3);
    h.get_by_label("Design").click();
    h.run_steps(3);
    h.get_by_label("Turn into infographic…").click();
    h.run_steps(4);
    snapshot(&mut h, "infographic-convert");
    // Metro line is offered for three bullets; a list of one is not.
    h.get_by_label("Use style Number wall").click();
    h.run_steps(4);
    assert_eq!(h.state().doc.path.len(), 1, "the slide was redrawn, not added");
    assert!(h.state().doc.get(&list).is_none());
    assert_eq!(read(&h.state().doc, &frame).unwrap().0, InfographicStyle::NumberWall);

    // Styles that can't hold a list say why and can't be chosen.
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::B);
    h.run_steps(3);
    h.state_mut().infographic.as_mut().unwrap().source = (1..=8).map(|i| format!("- Point {i}\n")).collect();
    h.run_steps(4);
    snapshot(&mut h, "infographic-dimmed");
    h.get_by_label("Use style Skyline").click();
    h.run_steps(3);
    assert!(h.state().infographic.is_some(), "a dimmed style does nothing");
    assert_eq!(h.state().doc.path.len(), 1);
    h.get_by_label("Use style Poster").click();
    h.run_steps(4);
    assert_eq!(h.state().doc.path.len(), 2);
}
