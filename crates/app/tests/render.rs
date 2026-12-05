//! Tests of the 3D view's renderer, without a window.
//!
//! The tests draw made-up scenes and check pixels.

use eframe::egui_wgpu::wgpu;
use glovebox::render::{icons::Icons, Fog, Frame, Renderer};
use glovebox_core::model::{self as gm, AlphaMode, Wrap};
use glovebox_editor::camera::Camera;
use glovebox_editor::scene::{self, Geometry, LineMode, Lines, Material, Prefab, Scene, Sprite, Texture};
use std::sync::{Arc, OnceLock};

/// One device for all tests: making one takes a while on a software renderer.
fn gpu() -> &'static (wgpu::Device, wgpu::Queue) {
    static GPU: OnceLock<(wgpu::Device, wgpu::Queue)> = OnceLock::new();
    GPU.get_or_init(|| {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).expect("no graphics adapter");
        let info = adapter.get_info();
        println!("adapter: {} ({:?})", info.name, info.backend);
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("no device")
    })
}

fn renderer() -> Renderer {
    let (device, queue) = gpu();
    Renderer::new(device, queue)
}

fn px(img: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
    let o = ((y * w + x) * 4) as usize;
    [img[o], img[o + 1], img[o + 2], img[o + 3]]
}

fn near(a: [u8; 4], b: [u8; 4], tol: i32) -> bool {
    (0..4).all(|i| (i32::from(a[i]) - i32::from(b[i])).abs() <= tol)
}

fn srgb(c: f64) -> u8 {
    let v = if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (v * 255.0).round().clamp(0.0, 255.0) as u8
}

/// What a lit, untextured face shows: Lambert's albedo / pi under the ambient light and the sun.
fn lit(color: [f64; 3], ambient: [f64; 3], n_dot_sun: f64) -> [u8; 4] {
    let lin = |c: f64| glovebox::render::srgb_to_linear(c);
    let f = |i: usize| srgb(color[i] / std::f64::consts::PI * (lin(ambient[i]) * 0.8 + 1.4 * n_dot_sun.max(0.0)));
    [f(0), f(1), f(2), 255]
}

fn camera(w: u32, h: u32, pos: [f64; 3], target: [f64; 3]) -> Camera {
    let mut c = Camera::new(55.0, 1.0, 60000.0);
    (c.width, c.height, c.pos) = (f64::from(w), f64::from(h), pos);
    c.look_at(target);
    c
}

/// A 2 by 2 picture: red and green on top, blue and white below.
fn four_colors() -> Arc<Texture> {
    let px = [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 255]];
    let mut rgba = Vec::new();
    for y in 0..32 {
        for x in 0..32 {
            rgba.extend_from_slice(&px[(y / 16) * 2 + x / 16]);
        }
    }
    Arc::new(Texture::new(32, 32, rgba).unwrap())
}

/// A square in the XY plane that faces +z, 2 units across, with the texture's top-left corner at its top left.
fn square() -> Geometry {
    let pos = vec![[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [1.0, 1.0, 0.0], [-1.0, 1.0, 0.0]];
    let uv = vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    Geometry::new(pos, Some(vec![[0, 1, 2], [0, 2, 3]])).with(Some(vec![[0.0, 0.0, 1.0]; 4]), Some(uv), None)
}

#[test]
fn a_made_up_scene() {
    let (w, h) = (400u32, 300u32);
    let mut s = Scene::new();
    let world = s.node("world");
    // A lit, textured square in the middle, facing the camera
    let tex = four_colors();
    let textured = Arc::new(Material { texture: Some(tex), ..Material::default() });
    let sq = s.mesh_node(Arc::new(square()), textured);
    s[sq].scale = [40.0; 3];
    s.add(world, sq);
    // A lit gray box to its right, turned so that three faces show
    let gray = Arc::new(Material::color([0.5, 0.5, 0.5]));
    let bx = s.mesh_node(Arc::new(scene::box_geometry(50.0, 50.0, 50.0)), gray);
    s[bx].pos = [110.0, 0.0, 0.0];
    s.add(world, bx);
    // A translucent, unlit volume in front of the square's lower half, with its outline
    let glass = Arc::new(Material { color: [1.0, 1.0, 1.0], lit: false, transparent: true, opacity: 0.5, depth_write: false, ..Material::default() });
    let vol = s.mesh_node(Arc::new(scene::box_geometry(120.0, 30.0, 10.0)), glass);
    s[vol].pos = [0.0, -20.0, 30.0];
    s.add(world, vol);
    // A sprite to the left, and one hidden behind the square
    let mut icons = Icons::new();
    let icon = icons.texture("●", "#ff0000");
    let sp = s.sprite_node(Sprite::new(icon.clone(), 60.0));
    s[sp].pos = [-110.0, 0.0, 0.0];
    s.add(world, sp);
    let behind = s.sprite_node(Sprite::new(icon, 30.0));
    s[behind].pos = [20.0, 20.0, -50.0];
    s.add(world, behind);
    // A line across the top, a dashed line below it, and a line behind the square that ignores depth
    let top = s.lines_node(Lines::from_f64(&[[-150.0, 80.0, 0.0], [150.0, 80.0, 0.0]], [1.0, 1.0, 0.0], LineMode::Strip));
    s.add(world, top);
    let mut dashed = Lines::from_f64(&[[-150.0, 65.0, 0.0], [150.0, 65.0, 0.0]], [0.0, 1.0, 1.0], LineMode::Strip);
    dashed.dash = Some((20.0, 20.0));
    let dashed = s.lines_node(dashed);
    s.add(world, dashed);
    let mut through = Lines::from_f64(&[[-30.0, 20.0, -20.0], [-10.0, 20.0, -20.0]], [1.0, 0.0, 1.0], LineMode::Strip);
    through.depth_test = false;
    let through = s.lines_node(through);
    s.add(world, through);

    let cam = camera(w, h, [0.0, 0.0, 300.0], [0.0, 0.0, 0.0]);
    let mut r = renderer();
    r.background = [0.2, 0.3, 0.4];
    r.resize(w, h);
    let roots = [world];
    r.draw(&Frame::new(&s, &roots, &cam));
    let img = r.read_pixels().unwrap();
    assert_eq!(img.len(), (w * h * 4) as usize);
    let at = |p: [f64; 3], dx: i32, dy: i32| {
        let q = cam.to_pixels(p);
        px(&img, w, (q[0].round() as i32 + dx) as u32, (q[1].round() as i32 + dy) as u32)
    };
    // The background is written as it is
    assert!(near(px(&img, w, 5, 5), [51, 77, 102, 255], 1));
    // The textured square: red top left, green top right; lit from the sun (0.4, 1, 0.3) on a face along +z
    let n_dot = 0.3 / (0.4f64 * 0.4 + 1.0 + 0.3 * 0.3).sqrt();
    assert!(near(at([-20.0, 20.0, 0.0], -8, -8), lit([1.0, 0.0, 0.0], [1.0; 3], n_dot), 2), "{:?}", at([-20.0, 20.0, 0.0], -8, -8));
    assert!(near(at([20.0, 20.0, 0.0], 8, -8), lit([0.0, 1.0, 0.0], [1.0; 3], n_dot), 2));
    // Its lower half is behind the white volume at half opacity: blue on the left, white on the right
    // The volume's front and back faces both blend over it: a quarter of the color is left
    let blend = |c: [u8; 4]| [(c[0] / 4 + 191), (c[1] / 4 + 191), (c[2] / 4 + 191), 255];
    assert!(near(at([-20.0, -20.0, 0.0], 0, 0), blend(lit([0.0, 0.0, 1.0], [1.0; 3], n_dot)), 3), "{:?}", at([-20.0, -20.0, 0.0], 0, 0));
    assert!(near(at([20.0, -20.0, 0.0], 0, 0), blend(lit([1.0, 1.0, 1.0], [1.0; 3], n_dot)), 3));
    // The gray box shows its front face
    assert!(near(at([110.0, 0.0, 25.0], 0, 0), lit([0.5; 3], [1.0; 3], n_dot), 2), "{:?}", at([110.0, 0.0, 25.0], 0, 0));
    // The sprite: the icon's red disk with the dark dot in the middle and a black rim. The sprite's shader writes
    // the texel as sampled (linear): 255 stays 255, the glyph's 17 becomes 1.
    assert!(near(at([-110.0, 18.0, 0.0], 0, 0), [255, 0, 0, 255], 2), "{:?}", at([-110.0, 18.0, 0.0], 0, 0));
    assert!(near(at([-110.0, 0.0, 0.0], 0, 0), [1, 1, 1, 255], 2));
    assert!(near(at([-110.0, 24.5, 0.0], 0, 0), [0, 0, 0, 255], 2));
    // Its corner is clear: the background shows
    assert!(near(at([-110.0, 0.0, 0.0], -24, -24), [51, 77, 102, 255], 1));
    // The sprite behind the square is hidden
    assert!(near(at([20.0, 20.0, 0.0], 0, 0), lit([0.0, 1.0, 0.0], [1.0; 3], n_dot), 2));
    // The lines: some pixel of the row is the line's color (multisampling may split it over two rows)
    let row_has = |p: [f64; 3], c: [u8; 3]| (-1..=1).any(|dy| (0..3).all(|k| (i32::from(at(p, 0, dy)[k]) - i32::from(c[k])).abs() <= 140) && at(p, 0, dy)[..3] != [51, 77, 102]);
    assert!(row_has([100.0, 80.0, 0.0], [255, 255, 0]));
    // The dashed line is drawn for 20 units and left out for 20
    assert!(row_has([-140.0, 65.0, 0.0], [0, 255, 255]));
    assert!((-2..=2).all(|dy| near(at([-120.0, 65.0, 0.0], 0, dy), [51, 77, 102, 255], 1)));
    // The line behind the square shows through it
    assert!((-1..=1).any(|dy| { let c = at([-20.0, 20.0, -20.0], 0, dy); c[2] > 100 && c[0] > 150 }));
    assert_eq!(r.stats.draw_calls, 8);

    // Batches draw the same picture with fewer calls
    let (batches, held) = scene::make_batches(&s, &roots, &|_, _| false);
    assert_eq!((batches.len(), held.len()), (2, 2));
    r.draw(&Frame { batches: &batches, batched: Some(&held), ..Frame::new(&s, &roots, &cam) });
    assert_eq!(r.read_pixels().unwrap(), img);
    // Fog takes a far mesh and leaves a near one
    r.fog = Some(Fog { color: [0.2, 0.3, 0.4], near: 100.0, far: 250.0 });
    r.draw(&Frame::new(&s, &roots, &cam));
    let fogged = r.read_pixels().unwrap();
    assert!(near(px(&fogged, w, 200 - 20, 150 - 20), [51, 77, 102, 255], 1));
    // A hidden root draws nothing, and the picture can be drawn at another size
    s[world].visible = false;
    let small = r.render_image(&Frame::new(&s, &roots, &cam), 64, 48).unwrap();
    assert!(small.chunks(4).all(|p| near([p[0], p[1], p[2], p[3]], [51, 77, 102, 255], 1)));
    assert_eq!(r.size(), Some((w, h)));
    // GPU copies are freed when nothing holds them
    assert!(r.gpu_copies().0 >= 3);
    r.collect(&s, &[], &[]);
    assert_eq!((r.gpu_copies().0, r.gpu_copies().1), (0, 0));
}

#[test]
fn textures_wrap_and_cut_out() {
    let (w, h) = (300u32, 100u32);
    let mut s = Scene::new();
    let world = s.node("world");
    let tex = four_colors();
    // Three squares whose texture coordinates run from -1 to 2: repeated, mirrored and clamped
    for (i, wrap) in [Wrap::Repeat, Wrap::Mirror, Wrap::Clamp].into_iter().enumerate() {
        let mut g = square();
        g.uvs = Some(vec![[-1.0, 2.0], [2.0, 2.0], [2.0, -1.0], [-1.0, -1.0]]);
        let mat = Arc::new(Material { texture: Some(tex.clone()), lit: false, wrap: (wrap, wrap), ..Material::default() });
        let n = s.mesh_node(Arc::new(g), mat);
        s[n].pos = [-100.0 + 100.0 * i as f64, 0.0, 0.0];
        s[n].scale = [45.0; 3];
        s.add(world, n);
    }
    let mut cam = Camera::new(30.0, 1.0, 5000.0);
    (cam.width, cam.height, cam.pos) = (f64::from(w), f64::from(h), [0.0, 0.0, 187.0]);
    cam.look_at([0.0; 3]);
    let mut r = renderer();
    r.resize(w, h);
    let roots = [world];
    r.draw(&Frame::new(&s, &roots, &cam));
    let img = r.read_pixels().unwrap();
    // The texel at the top left of each square (u, v just above -1): red is the picture's top left
    let at = |i: usize, fx: f64, fy: f64| {
        let q = cam.to_pixels([-100.0 + 100.0 * i as f64 + 45.0 * fx, 45.0 * fy, 0.0]);
        px(&img, w, q[0].round() as u32, q[1].round() as u32)
    };
    let (red, green, blue, white) = ([255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 255]);
    // u = -0.75, v = -0.75. Repeat reads (0.25, 0.25): red. Mirror reads (0.75, 0.75): white. Clamp reads (0, 0): red.
    assert_eq!([at(0, -0.83, 0.83), at(1, -0.83, 0.83), at(2, -0.83, 0.83)], [red, white, red]);
    // u = 1.75, v = -0.75. Repeat: (0.75, 0.25) green. Mirror: (0.25, 0.75) blue. Clamp: (1, 0) green.
    assert_eq!([at(0, 0.83, 0.83), at(1, 0.83, 0.83), at(2, 0.83, 0.83)], [green, blue, green]);
    // The middle of each square reads the picture as it is: the bottom right quarter is white
    assert_eq!([at(0, 0.17, -0.17), at(1, 0.17, -0.17), at(2, 0.17, -0.17)], [white, white, white]);
    assert_eq!(at(2, -0.83, -0.83), blue);

    // A cut-out: texels under the alpha test aren't drawn, and vertex colors tint the rest
    let mut s = Scene::new();
    let world = s.node("world");
    let mut rgba = Vec::new();
    for _y in 0..8 {
        for x in 0..8 {
            rgba.extend_from_slice(&[255, 255, 255, if x < 4 { 255 } else { 40 }]);
        }
    }
    let holes = Arc::new(Texture::new(8, 8, rgba).unwrap());
    let g = square().with(None, Some(vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]), Some(vec![[1.0, 0.5, 0.0, 1.0]; 4]));
    let mat = Arc::new(Material { texture: Some(holes), lit: false, alpha_test: 0.3, vertex_colors: true, wrap: (Wrap::Clamp, Wrap::Clamp), ..Material::default() });
    let n = s.mesh_node(Arc::new(g), mat);
    s[n].scale = [45.0; 3];
    s.add(world, n);
    let roots = [world];
    r.background = [0.0, 0.0, 1.0];
    r.draw(&Frame::new(&s, &roots, &cam));
    let img = r.read_pixels().unwrap();
    assert!(near(px(&img, w, 150 - 20, 50), [255, srgb(0.5), 0, 255], 1), "{:?}", px(&img, w, 130, 50));
    assert!(near(px(&img, w, 150 + 20, 50), [0, 0, 255, 255], 1));
}

fn triangle_model() -> gm::Model {
    let prim = gm::Primitive {
        material: 0,
        positions: vec![[-10.0, 0.0, -10.0], [10.0, 0.0, 10.0], [10.0, 0.0, -10.0], [-10.0, 0.0, -10.0], [-10.0, 0.0, 10.0], [10.0, 0.0, 10.0]],
        indices: vec![0, 1, 2, 3, 4, 5],
        ..gm::Primitive::default()
    };
    let material = gm::Material {
        texture: None,
        base_color: [1.0, 0.5, 0.25, 1.0],
        alpha_mode: AlphaMode::Opaque,
        alpha_cutoff: 0.5,
        double_sided: false,
        unlit: false,
        wrap_s: Wrap::Repeat,
        wrap_t: Wrap::Repeat,
    };
    let mut root = gm::Node::new("root".into());
    root.children = vec![1];
    let mut a = gm::Node::new("a".into());
    (a.parent, a.mesh) = (Some(0), Some(0));
    gm::Model { nodes: vec![root, a], meshes: vec![gm::Mesh { name: "m".into(), primitives: vec![prim], billboard: false }], materials: vec![material] }
}

#[test]
fn a_thumbnail_keeps_its_shape() {
    let model = triangle_model();
    let prefab = Prefab::from_model(&model, &mut |_| None);
    let mut r = renderer();
    r.background = [1.0, 0.0, 0.0];
    r.fog = Some(Fog { color: [1.0; 3], near: 0.0, far: 1.0 });
    let img = r.render_thumbnail(&prefab, 64).unwrap();
    assert_eq!(img.len(), 64 * 64 * 4);
    // Clear around the model, the lit color in the middle: the flat square faces up, toward the sun
    assert_eq!(px(&img, 64, 1, 1), [0, 0, 0, 0]);
    let d = [0.4f64, 1.0, 0.3];
    let n_dot = 1.0 / (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    assert!(near(px(&img, 64, 32, 32), lit([1.0, 0.5, 0.25], [1.0; 3], n_dot), 2), "{:?}", px(&img, 64, 32, 32));
    // The model fills the picture and leaves a margin
    let cover = img.chunks(4).filter(|p| p[3] == 255).count();
    assert!((400..3000).contains(&cover), "{cover}");
    // The view's own settings are put back
    assert_eq!((r.background, r.fog.is_some()), ([1.0, 0.0, 0.0], true));
    assert!(r.render_thumbnail(&Prefab::from_model(&gm::Model::default(), &mut |_| None), 64).is_none());
}

/// A window that shows the renderer's picture as an egui image.
struct Shows {
    texture: egui::TextureId,
    pixels: Vec<u8>,
}

impl eframe::App for Shows {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().frame(egui::Frame::NONE).show_inside(ui, |ui| {
            ui.image((self.texture, egui::vec2(200.0, 200.0)));
        });
    }
}

/// The picture reaches the window with the colors the renderer wrote (through egui-wgpu, on eframe's own device).
#[test]
fn egui_shows_the_picture() {
    use egui_kittest::Harness;
    let mut h = Harness::builder().with_size(egui::vec2(200.0, 200.0)).wgpu().build_eframe(|cc| {
        let rs = cc.wgpu_render_state.as_ref().expect("the harness draws with wgpu");
        let mut r = Renderer::new(&rs.device, &rs.queue);
        r.background = [0.2, 0.3, 0.4];
        r.resize(200, 200);
        let mut s = Scene::new();
        let mat = Arc::new(Material { color: [0.8, 0.5, 0.1], lit: false, ..Material::default() });
        let n = s.mesh_node(Arc::new(square()), mat);
        s[n].scale = [20.0; 3];
        let cam = camera(200, 200, [0.0, 0.0, 100.0], [0.0; 3]);
        let roots = [n];
        r.draw(&Frame::new(&s, &roots, &cam));
        let pixels = r.read_pixels().unwrap();
        let texture = rs.renderer.write().register_native_texture(&rs.device, r.view().unwrap(), wgpu::FilterMode::Linear);
        Shows { texture, pixels }
    });
    h.run();
    let img = h.render().unwrap();
    let ours = h.state().pixels.clone();
    for (x, y, want) in [(5u32, 5u32, [51, 77, 102, 255]), (100, 100, [204, 128, 26, 255])] {
        let shown = img.get_pixel(x, y).0;
        assert!(near(px(&ours, 200, x, y), want, 1), "{:?}", px(&ours, 200, x, y));
        assert!(near(shown, want, 2), "the window shows {shown:?} at {x} {y}");
    }
}
