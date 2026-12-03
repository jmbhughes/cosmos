//! The interactive Bevy viewer.
//!
//! Controls:
//!
//! | Input | Action |
//! |---|---|
//! | Space | Pause or resume |
//! | N | Step one generation while paused |
//! | `-` / `=` | Slower / faster |
//! | Left click or drag | Turn cells on (or off, if you start on an on cell) |
//! | Right click or drag | Turn cells off |
//! | Mouse wheel | Zoom |
//! | Middle drag, arrows or WASD | Pan |
//! | R | Reset to the starting pattern |
//! | C | Clear every cell |
//! | G | Start or stop recording a GIF |
//! | H | Hide or show the help text |

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::PrimaryWindow;

use cosmos::gif_export::{GifOptions, GifRecorder};
use cosmos::grid::Bounds;
use cosmos::{Automaton, CellShade};

/// World units (screen pixels at zoom 1) per cell side.
const CELL_SIZE: f32 = 5.0;
/// Cells always shown around the origin, matching the original 200 by 200 grid.
const HOME_RADIUS: i64 = 100;
const BACKGROUND: [u8; 4] = [26, 26, 26, 255];
const ALIVE: [u8; 4] = [64, 64, 191, 255];
const COOLING_HOT: [u8; 4] = [150, 90, 200, 255];
const MIN_STEP_MS: u64 = 5;
const MAX_STEP_MS: u64 = 2000;

type Factory = Box<dyn Fn() -> Box<dyn Automaton> + Send + Sync>;

#[derive(Resource)]
struct Sim {
    automaton: Box<dyn Automaton>,
    reset: Factory,
    paused: bool,
    step_ms: u64,
    timer: Timer,
    /// Whether the board image needs redrawing.
    dirty: bool,
    recorder: Option<GifRecorder>,
    show_help: bool,
    message: String,
    /// What a left drag paints: `Some(true)` turns cells on, `Some(false)` off.
    painting: Option<bool>,
}

impl Sim {
    fn set_speed(&mut self, step_ms: u64) {
        self.step_ms = step_ms.clamp(MIN_STEP_MS, MAX_STEP_MS);
        self.timer = Timer::new(Duration::from_millis(self.step_ms), TimerMode::Repeating);
    }

    fn advance(&mut self) {
        self.automaton.step();
        if let Some(recorder) = &mut self.recorder {
            recorder.capture(self.automaton.as_ref());
        }
        self.dirty = true;
    }
}

#[derive(Component)]
struct Board {
    image: Handle<Image>,
}

#[derive(Component)]
struct Hud;

/// Opens the viewer window and runs until it is closed.
pub fn run(automaton: Box<dyn Automaton>, reset: Factory, step_ms: u64) {
    let window_size = (2 * HOME_RADIUS) as u32 * CELL_SIZE as u32;
    let mut sim = Sim {
        automaton,
        reset,
        paused: false,
        step_ms,
        timer: Timer::default(),
        dirty: true,
        recorder: None,
        show_help: true,
        message: String::new(),
        painting: None,
    };
    sim.set_speed(step_ms);

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Cosmos".into(),
                resolution: (window_size, window_size).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb_u8(
            BACKGROUND[0],
            BACKGROUND[1],
            BACKGROUND[2],
        )))
        .insert_resource(sim)
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                keyboard_controls,
                camera_controls,
                mouse_painting,
                step_automaton,
                draw_board,
                update_hud,
            )
                .chain(),
        )
        .run();
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn(Camera2d);

    let mut image = Image::new_fill(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &BACKGROUND,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    let handle = images.add(image);
    commands.spawn((Sprite::from_image(handle.clone()), Board { image: handle }));

    commands.spawn((
        Hud,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(14.0),
            ..default()
        },
        TextColor(Color::srgb(0.85, 0.85, 0.85)),
        Node {
            position_type: PositionType::Absolute,
            top: px(8.0),
            left: px(8.0),
            ..default()
        },
    ));
}

fn keyboard_controls(keys: Res<ButtonInput<KeyCode>>, mut sim: ResMut<Sim>) {
    if keys.just_pressed(KeyCode::Space) {
        sim.paused = !sim.paused;
    }
    if keys.just_pressed(KeyCode::KeyN) && sim.paused {
        sim.advance();
    }
    if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd) {
        let faster = sim.step_ms * 2 / 3;
        sim.set_speed(faster);
    }
    if keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract) {
        let slower = sim.step_ms * 3 / 2 + 1;
        sim.set_speed(slower);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        sim.automaton = (sim.reset)();
        sim.dirty = true;
        sim.message = "Reset".into();
    }
    if keys.just_pressed(KeyCode::KeyC) {
        sim.automaton.clear();
        sim.dirty = true;
        sim.message = "Cleared".into();
    }
    if keys.just_pressed(KeyCode::KeyH) {
        sim.show_help = !sim.show_help;
    }
    if keys.just_pressed(KeyCode::KeyG) {
        toggle_recording(&mut sim);
    }
}

fn toggle_recording(sim: &mut Sim) {
    match sim.recorder.take() {
        None => {
            let mut recorder = GifRecorder::new();
            recorder.capture(sim.automaton.as_ref());
            sim.recorder = Some(recorder);
            sim.message = "Recording GIF, press G to save".into();
        }
        Some(recorder) => {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let path = format!("cosmos-{stamp}.gif");
            let options = GifOptions {
                frame_delay_ms: sim.step_ms.min(u32::MAX as u64) as u32,
                ..default()
            };
            sim.message = match recorder.save(&path, options) {
                Ok(()) => format!("Saved {} frames to {path}", recorder.len()),
                Err(e) => format!("Could not save GIF: {e}"),
            };
        }
    }
}

fn camera_controls(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let (mut transform, mut projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = projection.as_mut() else {
        return;
    };

    let notches = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
    };
    if notches != 0.0 {
        ortho.scale = (ortho.scale * 0.9f32.powf(notches)).clamp(0.05, 50.0);
    }

    let mut direction = Vec2::ZERO;
    if keys.any_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]) {
        direction.x -= 1.0;
    }
    if keys.any_pressed([KeyCode::ArrowRight, KeyCode::KeyD]) {
        direction.x += 1.0;
    }
    if keys.any_pressed([KeyCode::ArrowUp, KeyCode::KeyW]) {
        direction.y += 1.0;
    }
    if keys.any_pressed([KeyCode::ArrowDown, KeyCode::KeyS]) {
        direction.y -= 1.0;
    }
    let pan = direction * 500.0 * ortho.scale * time.delta_secs();
    transform.translation += pan.extend(0.0);

    if mouse.pressed(MouseButton::Middle) {
        let drag = motion.delta * ortho.scale;
        transform.translation += Vec3::new(-drag.x, drag.y, 0.0);
    }
}

fn mouse_painting(
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera2d>>,
    mut sim: ResMut<Sim>,
) {
    let (camera, camera_transform) = *camera;
    let Some(world) = window
        .cursor_position()
        .and_then(|cursor| camera.viewport_to_world_2d(camera_transform, cursor).ok())
    else {
        return;
    };
    let x = (world.x / CELL_SIZE).round() as i64;
    let y = (-world.y / CELL_SIZE).round() as i64;

    if mouse.just_pressed(MouseButton::Left) {
        let paint = !sim.automaton.is_alive(x, y);
        sim.painting = Some(paint);
    }
    if mouse.just_released(MouseButton::Left) {
        sim.painting = None;
    }
    let paint = if mouse.pressed(MouseButton::Right) {
        Some(false)
    } else if mouse.pressed(MouseButton::Left) {
        sim.painting
    } else {
        None
    };
    if let Some(alive) = paint
        && sim.automaton.is_alive(x, y) != alive
    {
        sim.automaton.set_alive(x, y, alive);
        sim.dirty = true;
    }
}

fn step_automaton(time: Res<Time>, mut sim: ResMut<Sim>) {
    if sim.paused {
        return;
    }
    sim.timer.tick(time.delta());
    // Catch up if frames are slower than the requested speed, but never by more
    // than a few generations a frame so the window stays responsive.
    let due = sim.timer.times_finished_this_tick().min(8);
    for _ in 0..due {
        sim.advance();
    }
}

/// The area drawn on screen: the pattern plus the home area around the origin.
fn view_bounds(automaton: &dyn Automaton) -> Bounds {
    let home = Bounds {
        min_x: -HOME_RADIUS,
        min_y: -HOME_RADIUS,
        max_x: HOME_RADIUS - 1,
        max_y: HOME_RADIUS - 1,
    };
    match automaton.bounds() {
        Some(b) => home.union(&b.expand(2)),
        None => home,
    }
}

fn shade_color(shade: CellShade) -> [u8; 4] {
    match shade {
        CellShade::Empty => BACKGROUND,
        CellShade::Alive => ALIVE,
        CellShade::Cooling(remaining) => {
            let t = remaining.clamp(0.0, 1.0) * 0.8;
            let mut color = BACKGROUND;
            for c in 0..3 {
                color[c] = (BACKGROUND[c] as f32
                    + (COOLING_HOT[c] as f32 - BACKGROUND[c] as f32) * t)
                    .round() as u8;
            }
            color
        }
    }
}

fn draw_board(
    mut sim: ResMut<Sim>,
    mut images: ResMut<Assets<Image>>,
    board: Single<(&Board, &mut Sprite, &mut Transform)>,
) {
    if !sim.dirty {
        return;
    }
    sim.dirty = false;
    let (board, mut sprite, mut transform) = board.into_inner();
    let view = view_bounds(sim.automaton.as_ref());
    let (width, height) = (view.width() as u32, view.height() as u32);
    let Some(mut image) = images.get_mut(&board.image) else {
        return;
    };

    let size = Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    if image.texture_descriptor.size != size {
        image.resize(size);
    }
    let data = image.data.get_or_insert_with(Vec::new);
    data.resize((width * height * 4) as usize, 0);
    for (row, y) in (view.min_y..=view.max_y).enumerate() {
        for (col, x) in (view.min_x..=view.max_x).enumerate() {
            let i = (row * width as usize + col) * 4;
            data[i..i + 4].copy_from_slice(&shade_color(sim.automaton.shade(x, y)));
        }
    }

    sprite.custom_size = Some(Vec2::new(
        width as f32 * CELL_SIZE,
        height as f32 * CELL_SIZE,
    ));
    // Cell (x, y) is centred at world (x, -y) * CELL_SIZE, with y growing downwards like image rows.
    let center_x = (view.min_x + view.max_x) as f32 / 2.0;
    let center_y = (view.min_y + view.max_y) as f32 / 2.0;
    transform.translation = Vec3::new(center_x * CELL_SIZE, -center_y * CELL_SIZE, 0.0);
}

fn update_hud(sim: Res<Sim>, mut text: Single<&mut Text, With<Hud>>) {
    let mut lines = vec![
        sim.automaton.name(),
        format!(
            "generation {}  |  {} on  |  {} ms/step{}{}",
            sim.automaton.generation(),
            sim.automaton.population(),
            sim.step_ms,
            if sim.paused { "  |  PAUSED" } else { "" },
            match &sim.recorder {
                Some(r) => format!("  |  REC {} frames", r.len()),
                None => String::new(),
            }
        ),
    ];
    if !sim.message.is_empty() {
        lines.push(sim.message.clone());
    }
    if sim.show_help {
        lines.push(String::new());
        lines.push("space pause | N step | -/= speed | left drag draw | right drag erase".into());
        lines.push("wheel zoom | middle drag/arrows/WASD pan | R reset | C clear | G record GIF | H hide help".into());
    }
    let joined = lines.join("\n");
    if text.0 != joined {
        text.0 = joined;
    }
}
