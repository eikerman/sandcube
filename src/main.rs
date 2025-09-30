use std::thread::spawn;
use bevy::prelude::*;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::window::PrimaryWindow;
use bevy::window::CursorGrabMode;
use bevy::window::WindowFocused;
use bevy::input::common_conditions::input_just_released;
// Left off at 22:34 https://www.youtube.com/watch?v=nE76GGICofU
const SPEED: f32 = 50.;

#[derive(Resource)]
struct PlayerSpeed(f32);

#[derive(Event)]
struct BallSpawn {
    position: Vec3,
}

#[derive(Component)]
struct Player;

#[derive(Event, Deref)]
struct GrabEvent(bool);

fn main() {
    let mut app =App::new();
        app.add_plugins(DefaultPlugins);
        app.add_systems(Startup, (setup_cam, spawn_map));
        app.add_systems(Update,
                        (player_look,
                         player_move.after(player_look),
                         focus_events,
                         spawn_ball,
                         shoot_ball.before(spawn_ball).before(focus_events),
                         toggle_grab.run_if(input_just_released(KeyCode::Escape))
                        ));
        app.add_observer(apply_grab);
        app.add_event::<BallSpawn>();
        app.run();
}

fn spawn_ball(
    mut events: EventReader<BallSpawn>,
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<StandardMaterial>>,
) {
    for spawn in events.read() {
        commands.spawn((
            Transform::from_translation(spawn.position),
            Mesh3d(mesh_assets.add(Sphere::new(1.))),
            MeshMaterial3d(material_assets.add(StandardMaterial::default())),
            ));
    }

}

fn shoot_ball(
    inputs: Res<ButtonInput<MouseButton>>,
    player: Single<&Transform, With<Player>>,
    mut spawner: EventWriter<BallSpawn>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
    if window.cursor_options.visible {
        return;
    }
    if !inputs.just_pressed(MouseButton::Left) {
        return;
    }
    spawner.write(BallSpawn {
        position: player.translation,
    });
}


fn focus_events(
    mut events: EventReader<WindowFocused>,
    mut commands: Commands,
) {
    if let Some(event) = events.read().last() {
        commands.trigger(GrabEvent(event.focused));
    }
}

fn toggle_grab(
    mut window : Single<&mut Window, With<PrimaryWindow>>,
    mut commands: Commands,
) {
    window.focused = !window.focused;
    commands.trigger(GrabEvent(window.focused));
}
fn apply_grab(
    grab: Trigger<GrabEvent>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
){
    if **grab {
        window.cursor_options.visible = false;
        window.cursor_options.grab_mode = CursorGrabMode::Locked;
    } else {
        window.cursor_options.visible = true;
        window.cursor_options.grab_mode = CursorGrabMode::None;
    }
}

fn player_move(
    mut player : Single<&mut Transform, With<Player>>,
    input: Res<ButtonInput<KeyCode>>,
    time : Res<Time>,
) {
    let mut delta = Vec3::ZERO;
    if input.pressed(KeyCode::KeyA) {
        delta.x -= 1.0;
    }
    if input.pressed(KeyCode::KeyD) {
        delta.x += 1.0;
    }
    if input.pressed(KeyCode::KeyW) {
        delta.z += 1.0;
    }
    if input.pressed(KeyCode::KeyS) {
        delta.z -= 1.0;
    }
    let forward = player.forward().as_vec3() * delta.z;
    let right = player.right().as_vec3() * delta.x;
    let mut to_move = forward + right;
    to_move.y = 0.0;
    to_move = to_move.normalize_or_zero();
    player.translation += to_move * SPEED * time.delta_secs();
}
fn player_look(
    mut player: Single<&mut Transform, With<Player>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    window: Single<&Window, With<PrimaryWindow>>,
    time : Res<Time>
) {
    if !window.focused {
        return;
    }
    let dt = time.delta_secs();
    let sensitivity = 100. / window.width().min(window.height());
    let (mut yaw, mut pitch, _) = player.rotation.to_euler(EulerRot::YXZ);
    pitch -= mouse_motion.delta.y * sensitivity * dt;
    yaw -= mouse_motion.delta.x * sensitivity * dt;
    pitch = pitch.clamp(-std::f32::consts::PI / 2.0, std::f32::consts::PI / 2.0);
    player.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
}

fn setup_cam(
    mut commands: Commands,
) {
    // Spawn a camera
    commands.spawn((Camera3d::default(), Player));
}

fn spawn_map(
    mut commands: Commands,
    mut mesh_assets: ResMut<Assets<Mesh>>,
    mut material_assets: ResMut<Assets<StandardMaterial>>,
) {
   commands.spawn(DirectionalLight::default());
    let ball_mesh = mesh_assets.add(Sphere::new(1.));
    let number_of_balls = 16;
    for h in 0..number_of_balls {
        let color = Color::hsl(
            (h as f32 / number_of_balls as f32) * 360.0, 1.0, 0.5
        );
        let ball_material = material_assets.add(StandardMaterial {
            base_color: color,
            ..Default::default()
        });
        commands.spawn((
            Transform::from_translation(Vec3::new(-8.0 + h as f32 * 2.0, 0.0, -75.0)),
            Mesh3d(ball_mesh.clone()),
            MeshMaterial3d(ball_material)
            ));
    }

}