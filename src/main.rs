use std::thread::spawn;
use bevy::prelude::*;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::window::PrimaryWindow;
use bevy::window::CursorGrabMode;
use bevy::window::WindowFocused;
use bevy::input::common_conditions::input_just_released;
use rand::SeedableRng;

// Left off at 34:01 https://www.youtube.com/watch?v=nE76GGICofU
const SPEED: f32 = 50.;

const GRAVITY: Vec3 = Vec3::new(0., -9.81, 0.);

#[derive(Resource)]
struct PlayerSpeed(f32);

#[derive(Event)]
struct BallSpawn {
    position: Vec3,
    velocity: Vec3,
}

#[derive(Component)]
struct Player;

#[derive(Event, Deref)]
struct GrabEvent(bool);

#[derive(Component, Deref, DerefMut)]
struct Velocity(Vec3);

#[derive(Resource)]
struct BallData {
    mesh: Handle<Mesh>,
    materials: Vec<Handle<StandardMaterial>>,
    rng: std::sync::Mutex<rand::rngs::StdRng>,
}
impl BallData {
    fn mesh(&self) -> Handle<Mesh> {
        self.mesh.clone()
    }
    fn materials(&self) -> Handle<StandardMaterial> {
        use rand::seq::SliceRandom;
        let mut rng = self.rng.lock().unwrap();
        self.materials.choose(&mut *rng).unwrap().clone()
    }
}
impl FromWorld for BallData {
    fn from_world(world: &mut World) -> Self {
        let mesh = world.resource_mut::<Assets<Mesh>>()
            .add(Sphere::new(1.));
        let mut materials: Vec::<Handle<StandardMaterial>> = Vec::new();
        let mut mat_assets = world
            .resource_mut::<Assets<StandardMaterial>>();
        for i in 0..36 {
            let color = Color::hsl((i * 10) as f32, 1., 0.5);
            materials.push(mat_assets.add(StandardMaterial {
                base_color: color,
                ..Default::default()
            }));
        }
        let seed  = 5u64;
        BallData {
            mesh,
            materials,
            rng: std::sync::Mutex::new(rand::rngs::StdRng::seed_from_u64(seed)),
        }
    }
}


fn main() {
    let mut app =App::new();
        app.add_plugins(DefaultPlugins);
        app.add_systems(Startup, (setup_cam, spawn_map));
        app.insert_resource(Time::<Fixed>::from_hz(30.));
        app.add_systems(FixedUpdate,(
            apply_velocity,
            apply_gravity.before(apply_velocity),
            bounce.before(apply_gravity)
        ));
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
        app.init_resource::<BallData>();
        app.run();
}

fn spawn_ball(
    mut events: EventReader<BallSpawn>,
    mut commands: Commands,
    ball_data: Res<BallData>,
) {
    for spawn in events.read() {
        commands.spawn((
            Transform::from_translation(spawn.position),
            Mesh3d(ball_data.mesh()),
            MeshMaterial3d(ball_data.materials()),
            Velocity(spawn.velocity)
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
        velocity: player.forward().as_vec3() *15.
    });
}

fn apply_gravity(mut objects: Query<&mut Velocity>, time: Res<Time>) {
    let g = GRAVITY * time.delta_secs();
    for mut velocity in &mut objects {
        **velocity += g;
    }
}

fn apply_velocity(
    mut objects: Query<(&mut Transform, &Velocity)>,
    time : Res<Time>,
) {
    for (mut transform, velocity) in &mut objects {
        transform.translation += velocity.0 * time.delta_secs();
    }
}

fn bounce(
    mut balls: Query<(&Transform, &mut Velocity)>,
) {
    for (transform, mut velocity) in &mut balls {
        if transform.translation.y < 0. && velocity.y <0. {
            velocity.y *= -1.;
        }
    }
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
    ball_data: Res<BallData>,
){
   commands.spawn(DirectionalLight::default());
    for h in 0..ball_data.materials.len() {
        commands.spawn((
            Transform::from_translation(Vec3::new(-8.0 + h as f32 * 2.0, 0.0, -75.0)),
            Mesh3d(ball_data.mesh()),
            MeshMaterial3d(ball_data.materials[h].clone()),
            ));
    }

}