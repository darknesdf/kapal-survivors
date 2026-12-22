//! Kapal Survivors - Bullet Heaven / Survivors-like bertema kapal laut (pixel art 2D).
//!
//! Kapal menembak otomatis. Kamu cuma menggeser joystick (sentuh di mana saja),
//! kumpulkan mutiara, naik level, pilih upgrade. Kalahkan Kraken untuk menang.

use bevy::{
    camera::ScalingMode,
    prelude::*,
    text::FontSize,
    window::PrimaryWindow,
};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

// ------------------------------------------------------------------ pengaturan
const VIEW_H: f32 = 180.0; // tinggi layar dalam "piksel game" (lebar ikut rasio layar)
const TILE: f32 = 32.0;
const BG_W: i32 = 18;
const BG_H: i32 = 9;
const SEPARATION: f32 = 0.6; // seberapa renggang musuh saling menjauh (0 = boleh menumpuk, 1 = tidak boleh bersentuhan)
const PAUSE_BTN: f32 = 40.0; // ukuran tombol jeda, piksel layar
const JOY_R: f32 = 64.0; // jari-jari joystick, piksel layar
const JOY_DEAD: f32 = 0.12; // di bawah ini dianggap diam
const JOY_FULL: f32 = 0.75; // segini sudah kecepatan penuh
const BOOST_TIME: f32 = 1.0; // lama boost lari, detik
const BOOST_CD: f32 = 4.5; // jeda sampai boost bisa dipakai lagi (dihitung sejak boost mulai)
const BOOST_MULT: f32 = 1.7; // pengali kecepatan saat boost
const BOOST_BTN: f32 = 76.0; // ukuran tombol LARI, piksel layar
const MAX_ENEMIES: usize = 200;
const HEART_CHANCE: f32 = 0.018; // peluang tiap musuh mati menjatuhkan hati (nyawa)
const HEART_HEAL: f32 = 25.0;
const BOSS_TIME: f32 = 210.0; // detik sampai Kraken muncul
const KRAKEN_HP: f32 = 1800.0;
const SWARMS: [f32; 2] = [100.0, 170.0]; // detik munculnya gelombang hiu mengepung
const W_MAX: u8 = 6; // level maksimal senjata
const P_MAX: u8 = 5; // level maksimal pasif

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
enum GameState {
    #[default]
    Playing,
    LevelUp,
    Paused,
    GameOver,
    Victory,
}

// ------------------------------------------------------------------ resource
#[derive(Resource)]
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// 0.0 .. 1.0
    fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(88172645463325252)
        | 1
}

#[derive(Resource)]
struct Run {
    time: f32,
    level: u32,
    xp: u32,
    xp_next: u32,
    kills: u32,
    spawn_cd: f32,
    boss_spawned: bool,
    cannon_cd: f32,
    meteor_cd: f32,
    nova_cd: f32,
    frost_cd: f32,
    harpoon_cd: f32,
    whirl_cd: f32,
    bolt_cd: f32,
    mine_cd: f32,
    sword_cd: f32,
    boost: f32,    // sisa detik boost yang sedang jalan
    boost_cd: f32, // sisa detik sampai boost siap
    swarm: u8,   // gelombang hiu yang sudah lewat
    warn: f32,   // sisa detik peringatan gelombang di HUD
    shake: f32,  // sisa detik layar bergetar
    choices: Vec<Upgrade>,
    end_timer: f32,
}

fn xp_needed(level: u32) -> u32 {
    let l = level as f32;
    (3.0 + 1.7 * l * (1.0 + l * 0.11)) as u32
}

impl Default for Run {
    fn default() -> Self {
        Self {
            time: 0.0,
            level: 1,
            xp: 0,
            xp_next: xp_needed(1),
            kills: 0,
            spawn_cd: 0.3,
            boss_spawned: false,
            cannon_cd: 0.0,
            meteor_cd: 0.5,
            nova_cd: 0.5,
            frost_cd: 0.5,
            harpoon_cd: 1.0,
            whirl_cd: 1.0,
            bolt_cd: 1.0,
            mine_cd: 1.5,
            sword_cd: 1.0,
            boost: 0.0,
            boost_cd: 0.0,
            swarm: 0,
            warn: 0.0,
            shake: 0.0,
            choices: Vec::new(),
            end_timer: 0.0,
        }
    }
}

/// Level senjata dan pasif yang sedang dipakai.
#[derive(Resource)]
struct Build {
    cannon: u8,
    harpoon: u8,
    anchor: u8,
    whirl: u8,
    bolt: u8,
    mine: u8,
    sword: u8,
    meteor: u8,
    nova: u8,
    frost: u8,
    sail: u8,
    hull: u8,
    net: u8,
}

impl Default for Build {
    fn default() -> Self {
        Self { cannon: 1, harpoon: 0, anchor: 0, whirl: 0, bolt: 0, mine: 0, sword: 0, meteor: 0, nova: 0, frost: 0, sail: 0, hull: 0, net: 0 }
    }
}

impl Build {
    fn max_hp(&self) -> f32 {
        100.0 + 20.0 * self.hull as f32
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Upgrade {
    Cannon,
    Harpoon,
    Anchor,
    Whirl,
    Sail,
    Hull,
    Net,
    Bolt,
    Mine,
    Sword,
    Meteor,
    Nova,
    Frost,
}

impl Upgrade {
    const ALL: [Upgrade; 13] = [
        Upgrade::Cannon,
        Upgrade::Harpoon,
        Upgrade::Anchor,
        Upgrade::Whirl,
        Upgrade::Sail,
        Upgrade::Hull,
        Upgrade::Net,
        Upgrade::Bolt,
        Upgrade::Mine,
        Upgrade::Sword,
        Upgrade::Meteor,
        Upgrade::Nova,
        Upgrade::Frost,
    ];

    fn index(self) -> usize {
        Self::ALL.iter().position(|u| *u == self).unwrap_or(0)
    }
    fn name(self) -> &'static str {
        match self {
            Upgrade::Cannon => "Meriam",
            Upgrade::Harpoon => "Harpun",
            Upgrade::Anchor => "Jangkar",
            Upgrade::Whirl => "Pusaran",
            Upgrade::Sail => "Layar",
            Upgrade::Hull => "Lambung",
            Upgrade::Net => "Jaring",
            Upgrade::Bolt => "Petir",
            Upgrade::Mine => "Ranjau",
            Upgrade::Sword => "Pedang",
            Upgrade::Meteor => "Meteor",
            Upgrade::Nova => "Nova Api",
            Upgrade::Frost => "Badai Es",
        }
    }
    fn desc(self) -> &'static str {
        match self {
            Upgrade::Cannon => "Tembak lebih cepat dan lebih banyak peluru",
            Upgrade::Harpoon => "Tombak menembus banyak musuh sekaligus",
            Upgrade::Anchor => "Jangkar berputar menghantam musuh di dekatmu",
            Upgrade::Whirl => "Pusaran air melukai musuh di area",
            Upgrade::Sail => "Kapal berlayar lebih cepat",
            Upgrade::Hull => "Nyawa maksimal naik dan sedikit pulih",
            Upgrade::Net => "Tarik mutiara dari jarak lebih jauh",
            Upgrade::Bolt => "Petir menyambar musuh acak di sekitarmu",
            Upgrade::Mine => "Ranjau ditebar di belakang kapal dan meledak saat musuh lewat",
            Upgrade::Sword => "Pedang mengibas dan melepas ombak yang menembus musuh",
            Upgrade::Meteor => "Meteor jatuh dan meledakkan gerombolan musuh",
            Upgrade::Nova => "Cincin api meledak di sekeliling kapal",
            Upgrade::Frost => "Hawa beku melukai dan memperlambat musuh",
        }
    }
    fn max(self) -> u8 {
        match self {
            Upgrade::Sail | Upgrade::Hull | Upgrade::Net => P_MAX,
            _ => W_MAX,
        }
    }
    fn level(self, b: &Build) -> u8 {
        match self {
            Upgrade::Cannon => b.cannon,
            Upgrade::Harpoon => b.harpoon,
            Upgrade::Anchor => b.anchor,
            Upgrade::Whirl => b.whirl,
            Upgrade::Sail => b.sail,
            Upgrade::Hull => b.hull,
            Upgrade::Net => b.net,
            Upgrade::Bolt => b.bolt,
            Upgrade::Mine => b.mine,
            Upgrade::Sword => b.sword,
            Upgrade::Meteor => b.meteor,
            Upgrade::Nova => b.nova,
            Upgrade::Frost => b.frost,
        }
    }
    fn apply(self, b: &mut Build) {
        match self {
            Upgrade::Cannon => b.cannon += 1,
            Upgrade::Harpoon => b.harpoon += 1,
            Upgrade::Anchor => b.anchor += 1,
            Upgrade::Whirl => b.whirl += 1,
            Upgrade::Sail => b.sail += 1,
            Upgrade::Hull => b.hull += 1,
            Upgrade::Net => b.net += 1,
            Upgrade::Bolt => b.bolt += 1,
            Upgrade::Mine => b.mine += 1,
            Upgrade::Sword => b.sword += 1,
            Upgrade::Meteor => b.meteor += 1,
            Upgrade::Nova => b.nova += 1,
            Upgrade::Frost => b.frost += 1,
        }
    }
}

#[derive(Resource, Default)]
struct Joystick {
    id: Option<u64>,
    origin: Vec2,  // piksel layar
    current: Vec2, // piksel layar
    dir: Vec2,     // -1..1, y ke atas
}

/// Semua gambar. Ganti file di assets/sprites/ kalau mau tampilan lain.
#[derive(Resource)]
struct Art {
    ship: Handle<Image>,
    shark: Handle<Image>,
    jelly: Handle<Image>,
    pirate: Handle<Image>,
    kraken: Handle<Image>,
    crab: Handle<Image>,
    bolt: Handle<Image>,
    boom: Handle<Image>,
    mine: Handle<Image>,
    wave: Handle<Image>,
    slash: Handle<Image>,
    ball: Handle<Image>,
    harpoon: Handle<Image>,
    anchor: Handle<Image>,
    whirl: Handle<Image>,
    pearl: Handle<Image>,
    water: Vec<Handle<Image>>,
    joy_base: Handle<Image>,
    joy_knob: Handle<Image>,
    icons: Vec<Handle<Image>>, // urutan sama dengan Upgrade::ALL
}

impl FromWorld for Art {
    fn from_world(world: &mut World) -> Self {
        let a = world.resource::<AssetServer>();
        let ld = |p: &'static str| -> Handle<Image> { a.load(p) };
        Art {
            ship: ld("sprites/ship.png"),
            shark: ld("sprites/shark.png"),
            jelly: ld("sprites/jelly.png"),
            pirate: ld("sprites/pirate.png"),
            kraken: ld("sprites/kraken.png"),
            crab: ld("sprites/crab.png"),
            bolt: ld("sprites/bolt.png"),
            boom: ld("sprites/boom.png"),
            mine: ld("sprites/mine.png"),
            wave: ld("sprites/wave.png"),
            slash: ld("sprites/slash.png"),
            ball: ld("sprites/ball.png"),
            harpoon: ld("sprites/harpoon.png"),
            anchor: ld("sprites/anchor.png"),
            whirl: ld("sprites/whirl.png"),
            pearl: ld("sprites/pearl.png"),
            water: vec![
                ld("sprites/water0.png"),
                ld("sprites/water1.png"),
                ld("sprites/water2.png"),
                ld("sprites/water3.png"),
            ],
            joy_base: ld("sprites/joy_base.png"),
            joy_knob: ld("sprites/joy_knob.png"),
            icons: vec![
                ld("sprites/icon_cannon.png"),
                ld("sprites/icon_harpoon.png"),
                ld("sprites/icon_anchor.png"),
                ld("sprites/icon_whirl.png"),
                ld("sprites/icon_sail.png"),
                ld("sprites/icon_hull.png"),
                ld("sprites/icon_net.png"),
                ld("sprites/icon_bolt.png"),
                ld("sprites/icon_mine.png"),
                ld("sprites/icon_sword.png"),
                ld("sprites/icon_meteor.png"),
                ld("sprites/icon_nova.png"),
                ld("sprites/icon_frost.png"),
            ],
        }
    }
}

// ------------------------------------------------------------------ komponen
#[derive(Component)]
struct GameEntity; // semua yang dihapus saat main ulang

#[derive(Component)]
struct GameCamera;

#[derive(Component)]
struct Player {
    hp: f32,
    hurt: f32,
    vel: Vec2,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Jelly,
    Shark,
    Pirate,
    Crab,
    Kraken,
}

#[derive(Component)]
struct Enemy {
    kind: Kind,
    hp: f32,
    speed: f32,
    dmg: f32,
    radius: f32,
    xp: u32,
    flash: f32,
    hit_cd: f32,
    phase: f32,
}

#[derive(Component)]
struct Bullet {
    vel: Vec2,
    dmg: f32,
    life: f32,
    pierce: i32,
    radius: f32,
    hit: Vec<Entity>,
}

#[derive(Component)]
struct Gem {
    xp: u32,
    heal: f32, // > 0 berarti ini hati (pulihkan nyawa), bukan mutiara
    pulled: bool,
}

#[derive(Component)]
struct Anchor {
    idx: usize,
}

#[derive(Component)]
struct Whirl {
    life: f32,
    tick: f32,
    radius: f32,
    dmg: f32,
}

/// Jenis efek suara. Sistem game cukup memasukkannya ke SfxQueue; yang memutar ada di mod sound.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Snd {
    Shoot,
    Harpoon,
    Whirl,
    Bolt,
    Boom,
    Sword,
    Kill,
    Pickup,
    Heal,
    Hurt,
    LevelUp,
    Boost,
    Click,
    Win,
    Lose,
}

#[cfg_attr(not(feature = "sound"), allow(dead_code))]
impl Snd {
    const ALL: [Snd; 15] = [
        Snd::Shoot,
        Snd::Harpoon,
        Snd::Whirl,
        Snd::Bolt,
        Snd::Boom,
        Snd::Sword,
        Snd::Kill,
        Snd::Pickup,
        Snd::Heal,
        Snd::Hurt,
        Snd::LevelUp,
        Snd::Boost,
        Snd::Click,
        Snd::Win,
        Snd::Lose,
    ];
    /// nama file di assets/sfx/ (tanpa .wav)
    fn file(self) -> &'static str {
        match self {
            Snd::Shoot => "shoot",
            Snd::Harpoon => "harpoon",
            Snd::Whirl => "whirl",
            Snd::Bolt => "bolt",
            Snd::Boom => "boom",
            Snd::Sword => "sword",
            Snd::Kill => "kill",
            Snd::Pickup => "pickup",
            Snd::Heal => "heal",
            Snd::Hurt => "hurt",
            Snd::LevelUp => "levelup",
            Snd::Boost => "boost",
            Snd::Click => "click",
            Snd::Win => "win",
            Snd::Lose => "lose",
        }
    }
    /// (volume, jeda minimum antar bunyi sejenis dalam detik)
    fn tune(self) -> (f32, f32) {
        match self {
            Snd::Shoot => (0.30, 0.07),
            Snd::Harpoon => (0.40, 0.10),
            Snd::Whirl => (0.35, 0.15),
            Snd::Bolt => (0.45, 0.10),
            Snd::Boom => (0.55, 0.08),
            Snd::Sword => (0.45, 0.10),
            Snd::Kill => (0.22, 0.06),
            Snd::Pickup => (0.20, 0.05),
            Snd::Heal => (0.45, 0.10),
            Snd::Hurt => (0.60, 0.15),
            Snd::LevelUp => (0.55, 0.20),
            Snd::Boost => (0.45, 0.20),
            Snd::Click => (0.40, 0.05),
            Snd::Win => (0.60, 0.50),
            Snd::Lose => (0.60, 0.50),
        }
    }
}

#[derive(Resource, Default)]
struct SfxQueue(Vec<Snd>);

#[derive(Component)]
struct PauseUi;
#[derive(Component)]
struct BoostBtn;
#[derive(Component)]
struct BoostCool;
#[derive(Component)]
struct BoostText;
#[derive(Component)]
struct LoadoutRoot;
#[derive(Component)]
struct BossRoot;
#[derive(Component)]
struct BossFill;

#[derive(Component)]
struct Mine {
    life: f32,
    arm: f32,
}

/// Kilatan singkat (sambaran petir), hilang sendiri.
#[derive(Component)]
struct Flash {
    life: f32,
    max: f32,
}

#[derive(Component)]
struct BgTile {
    i: i32,
    j: i32,
}

#[derive(Component)]
struct JoyBase;
#[derive(Component)]
struct JoyKnob;
#[derive(Component)]
struct HudText;
#[derive(Component)]
struct HpFill;
#[derive(Component)]
struct XpFill;
#[derive(Component)]
struct LevelUpUi;
#[derive(Component)]
struct EndUi;

// ------------------------------------------------------------------ main
fn game_window() -> Window {
    #[cfg(target_os = "android")]
    {
        Window {
            resizable: false,
            mode: bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Primary),
            ..default()
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        Window { title: "Kapal Survivors".into(), resolution: (960u32, 432u32).into(), ..default() }
    }
}

// Makro ini membuat titik masuk khusus Android.
#[bevy_main]
pub fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(ImagePlugin::default_nearest()) // pixel art tetap tajam
            .set(WindowPlugin { primary_window: Some(game_window()), ..default() }),
    );
    add_game(&mut app);
    app.run();
}

/// Semua resource dan sistem game. Dipisah dari main() supaya bisa dites tanpa layar.
pub fn add_game(app: &mut App) {
    app.insert_resource(ClearColor(Color::srgb(0.07, 0.30, 0.45)))
        .insert_resource(Rng(seed()))
        .init_resource::<Run>()
        .init_resource::<Build>()
        .init_resource::<Joystick>()
        .init_resource::<Art>()
        .init_resource::<SfxQueue>()
        .init_state::<GameState>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                input_system,
                move_player,
                camera_follow,
                update_bg,
                spawn_enemies,
                enemy_move,
                weapons,
                anchors,
                bullets,
                whirls,
                bolts,
                mines,
                sword,
                new_weapons,
                contact_damage,
                reap_enemies,
                gems,
                level_check,
                hud,
                boss_bar,
            )
                .chain()
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(Update, (joystick_visual, boost_ui, loadout_ui, sea_theme, wake))
        .add_systems(Update, flash_fx.run_if(in_state(GameState::Playing)))
        .add_systems(
            Update,
            pause_input.run_if(|s: Res<State<GameState>>| {
                matches!(s.get(), GameState::Playing | GameState::Paused)
            }),
        )
        .add_systems(OnEnter(GameState::Paused), pause_enter)
        .add_systems(OnExit(GameState::Paused), pause_exit)
        .add_systems(OnEnter(GameState::LevelUp), levelup_enter)
        .add_systems(Update, levelup_input.run_if(in_state(GameState::LevelUp)))
        .add_systems(OnEnter(GameState::GameOver), game_over_screen)
        .add_systems(OnEnter(GameState::Victory), victory_screen)
        .add_systems(
            Update,
            end_input.run_if(|s: Res<State<GameState>>| {
                matches!(s.get(), GameState::GameOver | GameState::Victory)
            }),
        );
    sound::plugin(app);
}

fn font(size: f32) -> TextFont {
    TextFont { font_size: FontSize::Px(size), ..default() }
}

fn dt(time: &Time) -> f32 {
    time.delta_secs().min(0.05)
}

// ------------------------------------------------------------------ setup
fn setup(mut commands: Commands, art: Res<Art>) {
    commands.spawn((
        Camera2d,
        // MSAA bikin layar hitam di sebagian HP Android, dan tidak perlu untuk pixel art
        Msaa::Off,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical { viewport_height: VIEW_H },
            ..OrthographicProjection::default_2d()
        }),
        GameCamera,
    ));

    // Joystick digambar lewat UI supaya selalu di atas semua sprite.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(JOY_R * 2.0),
            height: Val::Px(JOY_R * 2.0),
            ..default()
        },
        ImageNode::new(art.joy_base.clone()),
        Visibility::Hidden,
        GlobalZIndex(50),
        JoyBase,
    ));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(JOY_R * 0.8),
            height: Val::Px(JOY_R * 0.8),
            ..default()
        },
        ImageNode::new(art.joy_knob.clone()),
        Visibility::Hidden,
        GlobalZIndex(51),
        JoyKnob,
    ));

    for j in -(BG_H / 2)..=(BG_H / 2) {
        for i in -(BG_W / 2)..(BG_W / 2) {
            commands.spawn((
                Sprite::from_image(art.water[0].clone()),
                Transform::from_xyz(0.0, 0.0, 0.0),
                BgTile { i, j },
            ));
        }
    }

    spawn_player(&mut commands, &art);
    spawn_hud(&mut commands);
}

fn spawn_player(commands: &mut Commands, art: &Art) {
    commands.spawn((
        Sprite::from_image(art.ship.clone()),
        Transform::from_xyz(0.0, 0.0, 6.0),
        Player { hp: 100.0, hurt: 0.0, vel: Vec2::ZERO },
        GameEntity,
    ));
}

fn spawn_hud(commands: &mut Commands) {
    // bar XP (atas layar)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Px(8.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
        ))
        .with_children(|p| {
            p.spawn((
                Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() },
                BackgroundColor(Color::srgb(0.95, 0.80, 0.25)),
                XpFill,
            ));
        });

    // bar nyawa
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(10.0),
                top: Val::Px(16.0),
                width: Val::Px(200.0),
                height: Val::Px(12.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
        ))
        .with_children(|p| {
            p.spawn((
                Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                BackgroundColor(Color::srgb(0.88, 0.23, 0.23)),
                HpFill,
            ));
        });

    commands.spawn((
        Text::new(""),
        font(18.0),
        TextColor(Color::WHITE),
        Node { position_type: PositionType::Absolute, left: Val::Px(10.0), top: Val::Px(32.0), ..default() },
        HudText,
    ));

    // tombol jeda (pojok kanan atas)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(10.0),
                top: Val::Px(16.0),
                width: Val::Px(PAUSE_BTN),
                height: Val::Px(PAUSE_BTN),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
        ))
        .with_children(|b| {
            b.spawn((Text::new("II"), font(20.0), TextColor(Color::WHITE)));
        });

    // tombol LARI (pojok kanan bawah)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(36.0),
                bottom: Val::Px(36.0),
                width: Val::Px(BOOST_BTN),
                height: Val::Px(BOOST_BTN),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.10, 0.45, 0.70, 0.75)),
            BoostBtn,
        ))
        .with_children(|b| {
            // penutup gelap yang menyusut sampai boost siap lagi
            b.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(0.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                BoostCool,
            ));
            b.spawn((Text::new("LARI"), font(22.0), TextColor(Color::WHITE), BoostText));
        });

    // ikon senjata yang sedang dipakai (diisi loadout_ui)
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(60.0),
            top: Val::Px(16.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(6.0),
            ..default()
        },
        LoadoutRoot,
    ));

    // bar nyawa Kraken (tersembunyi sampai bos muncul)
    commands
        .spawn((
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Percent(30.0),
                top: Val::Px(16.0),
                width: Val::Percent(40.0),
                height: Val::Px(12.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
            BossRoot,
        ))
        .with_children(|p| {
            p.spawn((
                Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                BackgroundColor(Color::srgb(0.65, 0.25, 0.85)),
                BossFill,
            ));
        });
}

// ------------------------------------------------------------------ input
/// Apakah titik sentuh ada di area tombol jeda (pojok kanan atas)?
fn on_pause_btn(pos: Vec2, win_w: f32) -> bool {
    pos.x > win_w - PAUSE_BTN - 24.0 && pos.y < PAUSE_BTN + 32.0
}

/// Apakah titik sentuh ada di tombol LARI (pojok kanan bawah)?
fn on_boost_btn(pos: Vec2, win: Vec2) -> bool {
    pos.x > win.x - BOOST_BTN - 48.0 && pos.y > win.y - BOOST_BTN - 48.0
}

fn input_system(
    time: Res<Time>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut joy: ResMut<Joystick>,
    mut run: ResMut<Run>,
    mut sfx: ResMut<SfxQueue>,
) {
    let win = windows.single().map(|w| Vec2::new(w.width(), w.height())).unwrap_or(Vec2::splat(f32::MAX));
    let win_w = win.x;
    let ui_btn = |p: Vec2| on_pause_btn(p, win_w) || on_boost_btn(p, win);

    // boost lari: tombol LARI di layar, atau Shift di PC
    let d = dt(&time);
    run.boost = (run.boost - d).max(0.0);
    run.boost_cd = (run.boost_cd - d).max(0.0);
    let want_boost = keys.just_pressed(KeyCode::ShiftLeft)
        || keys.just_pressed(KeyCode::ShiftRight)
        || touches.iter_just_pressed().any(|t| on_boost_btn(t.position(), win));
    if want_boost && run.boost_cd <= 0.0 {
        run.boost = BOOST_TIME;
        run.boost_cd = BOOST_CD;
        sfx.0.push(Snd::Boost);
    }
    if let Some(id) = joy.id {
        if let Some(t) = touches.get_pressed(id) {
            joy.current = t.position();
        } else {
            joy.id = None;
        }
    }
    if joy.id.is_none() {
        // jari baru, atau jari yang masih menempel dari layar sebelumnya (mis. habis pilih kartu)
        let t = touches
            .iter_just_pressed()
            .find(|t| !ui_btn(t.position()))
            .or_else(|| touches.iter().find(|t| !ui_btn(t.position())));
        if let Some(t) = t {
            joy.id = Some(t.id());
            joy.origin = t.position();
            joy.current = t.position();
        }
    }

    let mut dir = Vec2::ZERO;
    if joy.id.is_some() {
        // joystick diam di titik sentuh pertama; jari melewati lingkaran = arah tetap, kecepatan penuh
        let d = joy.current - joy.origin;
        let m = (((d.length() / JOY_R) - JOY_DEAD) / (JOY_FULL - JOY_DEAD)).clamp(0.0, 1.0);
        if m > 0.0 {
            dir = Vec2::new(d.x, -d.y).normalize() * m;
        }
    }
    // keyboard (buat coba di PC)
    let mut k = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        k.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        k.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        k.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        k.x += 1.0;
    }
    if k != Vec2::ZERO {
        dir = k.normalize();
    }
    joy.dir = dir;
}

fn joystick_visual(
    joy: Res<Joystick>,
    state: Res<State<GameState>>,
    mut base: Query<(&mut Node, &mut Visibility), (With<JoyBase>, Without<JoyKnob>)>,
    mut knob: Query<(&mut Node, &mut Visibility), (With<JoyKnob>, Without<JoyBase>)>,
) {
    let (Ok((mut bn, mut bv)), Ok((mut kn, mut kv))) = (base.single_mut(), knob.single_mut()) else {
        return;
    };
    if joy.id.is_none() || *state.get() != GameState::Playing {
        *bv = Visibility::Hidden;
        *kv = Visibility::Hidden;
        return;
    }
    let kr = JOY_R * 0.4;
    let off = (joy.current - joy.origin).clamp_length_max(JOY_R);
    bn.left = Val::Px(joy.origin.x - JOY_R);
    bn.top = Val::Px(joy.origin.y - JOY_R);
    kn.left = Val::Px(joy.origin.x + off.x - kr);
    kn.top = Val::Px(joy.origin.y + off.y - kr);
    *bv = Visibility::Visible;
    *kv = Visibility::Visible;
}

// ------------------------------------------------------------------ pemain & kamera
fn move_player(
    time: Res<Time>,
    joy: Res<Joystick>,
    build: Res<Build>,
    run: Res<Run>,
    art: Res<Art>,
    mut commands: Commands,
    mut q: Query<(&mut Transform, &mut Player, &mut Sprite)>,
) {
    let Ok((mut tf, mut p, mut sprite)) = q.single_mut() else { return };
    let d = dt(&time);
    let mut speed = 62.0 * (1.0 + 0.1 * build.sail as f32);
    let boosting = run.boost > 0.0;
    let mut target = joy.dir * speed;
    if boosting {
        // boost: kecepatan penuh ke arah joystick, atau lurus ke depan kalau joystick diam
        speed *= BOOST_MULT;
        let dir = if joy.dir != Vec2::ZERO { joy.dir.normalize() } else { (tf.rotation * Vec3::Y).truncate() };
        target = dir * speed;
        // buih di belakang kapal
        let back = tf.translation.truncate() - dir * 7.0;
        commands.spawn((
            Sprite { image: art.pearl.clone(), ..default() },
            Transform::from_xyz(back.x, back.y, 0.8).with_scale(Vec3::splat(1.5)),
            Flash { life: 0.35, max: 0.35 },
            GameEntity,
        ));
    }
    // kecepatan dikejar pelan-pelan: belok dan berhenti terasa seperti kapal, bukan mobil-mobilan
    let k = 1.0 - (-(if boosting { 18.0 } else { 9.0 }) * d).exp();
    let dv = (target - p.vel) * k;
    p.vel += dv;
    tf.translation += (p.vel * d).extend(0.0);
    if p.vel.length() > 8.0 {
        let aim = Quat::from_rotation_z(p.vel.y.atan2(p.vel.x) - PI / 2.0);
        tf.rotation = tf.rotation.slerp(aim, 1.0 - (-10.0 * d).exp());
    }
    p.hurt = (p.hurt - d).max(0.0);
    sprite.color = if p.hurt > 0.0 && ((p.hurt * 20.0) as i32) % 2 == 0 {
        Color::srgb(1.0, 0.35, 0.35)
    } else {
        Color::WHITE
    };
}

fn camera_follow(
    time: Res<Time>,
    mut run: ResMut<Run>,
    player: Query<&Transform, (With<Player>, Without<GameCamera>)>,
    mut cam: Query<&mut Transform, With<GameCamera>>,
) {
    let (Ok(p), Ok(mut c)) = (player.single(), cam.single_mut()) else { return };
    let k = 1.0 - (-10.0 * dt(&time)).exp();
    c.translation.x += (p.translation.x - c.translation.x) * k;
    c.translation.y += (p.translation.y - c.translation.y) * k;
    if run.shake > 0.0 {
        run.shake = (run.shake - dt(&time)).max(0.0);
        let t = run.time * 60.0;
        c.translation.x += (t * 1.7).sin() * run.shake * 12.0;
        c.translation.y += (t * 2.3).cos() * run.shake * 12.0;
    }
}

fn update_bg(
    art: Res<Art>,
    cam: Query<&Transform, (With<GameCamera>, Without<BgTile>)>,
    mut tiles: Query<(&BgTile, &mut Transform, &mut Sprite)>,
) {
    let Ok(c) = cam.single() else { return };
    let bx = (c.translation.x / TILE).floor() as i32;
    let by = (c.translation.y / TILE).floor() as i32;
    for (t, mut tf, mut sp) in &mut tiles {
        let cx = bx + t.i;
        let cy = by + t.j;
        tf.translation.x = cx as f32 * TILE + TILE * 0.5;
        tf.translation.y = cy as f32 * TILE + TILE * 0.5;
        let h = (cx.wrapping_mul(73856093) ^ cy.wrapping_mul(19349663)) as u32;
        let v = match (h >> 3) % 8 {
            0..=3 => 0,
            4 | 5 => 1,
            6 => 2,
            _ => 3,
        };
        if sp.image != art.water[v] {
            sp.image = art.water[v].clone();
        }
    }
}

// ------------------------------------------------------------------ musuh
fn spawn_enemy(commands: &mut Commands, art: &Art, kind: Kind, pos: Vec2, t: f32, rng: &mut Rng) {
    let scale = 1.0 + t / 150.0;
    let (img, hp, speed, dmg, radius, xp, z) = match kind {
        Kind::Jelly => (art.jelly.clone(), 12.0 * scale, 20.0, 8.0, 6.0, 1, 3.0),
        Kind::Shark => (art.shark.clone(), 10.0 * scale, 48.0, 10.0, 6.0, 2, 3.2),
        Kind::Pirate => (art.pirate.clone(), 45.0 * scale, 28.0, 15.0, 9.0, 5, 3.4),
        Kind::Crab => (art.crab.clone(), 24.0 * scale, 42.0, 12.0, 7.0, 3, 3.1),
        Kind::Kraken => (art.kraken.clone(), KRAKEN_HP, 24.0, 25.0, 22.0, 60, 4.0),
    };
    commands.spawn((
        Sprite::from_image(img),
        Transform::from_xyz(pos.x, pos.y, z),
        Enemy { kind, hp, speed, dmg: dmg * 0.65, radius, xp, flash: 0.0, hit_cd: 0.0, phase: rng.range(0.0, TAU) },
        GameEntity,
    ));
}

fn spawn_enemies(
    time: Res<Time>,
    mut run: ResMut<Run>,
    art: Res<Art>,
    mut rng: ResMut<Rng>,
    mut commands: Commands,
    player: Query<&Transform, With<Player>>,
    enemies: Query<(), With<Enemy>>,
) {
    let Ok(ptf) = player.single() else { return };
    let pp = ptf.translation.truncate();
    let d = dt(&time);
    run.time += d;
    run.warn = (run.warn - d).max(0.0);
    let t = run.time;

    if !run.boss_spawned && t >= BOSS_TIME {
        run.boss_spawned = true;
        let a = rng.range(0.0, TAU);
        let pos = pp + Vec2::from_angle(a) * 280.0;
        spawn_enemy(&mut commands, &art, Kind::Kraken, pos, t, &mut rng);
    }

    // gelombang hiu: cincin hiu mengepung, ada satu celah buat kabur
    if (run.swarm as usize) < SWARMS.len() && t >= SWARMS[run.swarm as usize] {
        run.swarm += 1;
        run.warn = 3.0;
        let gap = rng.range(0.0, TAU);
        for k in 0..18 {
            let a = k as f32 / 18.0 * TAU;
            let da = ((a - gap + PI).rem_euclid(TAU) - PI).abs();
            if da < 0.45 {
                continue;
            }
            spawn_enemy(&mut commands, &art, Kind::Shark, pp + Vec2::from_angle(a) * 230.0, t, &mut rng);
        }
    }

    run.spawn_cd -= d;
    if run.spawn_cd > 0.0 {
        return;
    }
    // saat Kraken muncul, musuh biasa dikurangi supaya pertarungan bos bisa dimenangkan
    let boss = run.boss_spawned;
    run.spawn_cd = (0.92 - t * 0.0029).max(0.30) * if boss { 1.8 } else { 1.0 };
    let count = enemies.iter().count();
    if count >= if boss { 60 } else { MAX_ENEMIES } {
        return;
    }
    let n = (1 + (t / 80.0) as usize).min(3);
    for _ in 0..n {
        let r = rng.f();
        let kind = if t > 70.0 && r < 0.14 {
            Kind::Pirate
        } else if t > 45.0 && r < 0.30 {
            Kind::Crab
        } else if t > 25.0 && r < 0.55 {
            Kind::Shark
        } else {
            Kind::Jelly
        };
        let a = rng.range(0.0, TAU);
        let dist = rng.range(250.0, 290.0);
        spawn_enemy(&mut commands, &art, kind, pp + Vec2::from_angle(a) * dist, t, &mut rng);
    }
}

fn enemy_move(
    time: Res<Time>,
    run: Res<Run>,
    player: Query<&Transform, With<Player>>,
    mut enemies: Query<(&mut Transform, &mut Enemy, &mut Sprite), Without<Player>>,
) {
    let Ok(ptf) = player.single() else { return };
    let pp = ptf.translation.truncate();
    let d = dt(&time);

    // saling tolak: musuh tidak menumpuk jadi satu titik (Kraken tidak ikut)
    let items: Vec<(Vec2, f32, bool)> = enemies
        .iter()
        .map(|(t, e, _)| (t.translation.truncate(), e.radius, e.kind == Kind::Kraken))
        .collect();
    let cell = |p: Vec2| ((p.x / 20.0).floor() as i32, (p.y / 20.0).floor() as i32);
    let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, (p, _, boss)) in items.iter().enumerate() {
        if !*boss {
            grid.entry(cell(*p)).or_default().push(i);
        }
    }
    let mut pushes = vec![Vec2::ZERO; items.len()];
    for (i, (p, r, boss)) in items.iter().enumerate() {
        if *boss {
            continue;
        }
        let (cx, cy) = cell(*p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                let Some(list) = grid.get(&(cx + dx, cy + dy)) else { continue };
                for &j in list {
                    if j == i {
                        continue;
                    }
                    let (q, r2, _) = items[j];
                    let delta = *p - q;
                    let dist = delta.length();
                    let min = (*r + r2) * SEPARATION;
                    if dist < min {
                        let n = if dist > 0.001 { delta / dist } else { Vec2::from_angle(i as f32 * 2.399) };
                        pushes[i] += n * (min - dist);
                    }
                }
            }
        }
    }
    let ease = (12.0 * d).min(1.0) * 0.35;

    for (idx, (mut tf, mut e, mut sprite)) in (&mut enemies).into_iter().enumerate() {
        let pos = tf.translation.truncate();
        tf.translation += (pushes[idx] * ease).extend(0.0);
        let mut dir = (pp - pos).normalize_or_zero();
        if e.kind == Kind::Crab {
            // kepiting berjalan zig-zag
            dir = Vec2::from_angle(dir.to_angle() + (run.time * 3.0 + e.phase).sin() * 0.9);
        }
        tf.translation += (dir * e.speed * d).extend(0.0);
        e.flash = (e.flash - d).max(0.0);
        e.hit_cd = (e.hit_cd - d).max(0.0);
        sprite.color = if e.flash > 0.0 { Color::srgb(2.0, 2.0, 2.0) } else { Color::WHITE };
        match e.kind {
            Kind::Shark | Kind::Pirate => {
                let target = Quat::from_rotation_z(dir.y.atan2(dir.x) - PI / 2.0);
                tf.rotation = tf.rotation.slerp(target, 1.0 - (-8.0 * d).exp());
            }
            Kind::Jelly | Kind::Crab | Kind::Kraken => {
                let s = (run.time * 5.0 + e.phase).sin() * 0.08;
                tf.scale = Vec3::new(1.0 + s, 1.0 - s, 1.0);
            }
        }
    }
}

// ------------------------------------------------------------------ senjata
fn spawn_bullet(
    commands: &mut Commands,
    img: Handle<Image>,
    pos: Vec2,
    vel: Vec2,
    dmg: f32,
    life: f32,
    pierce: i32,
    radius: f32,
) {
    let ang = vel.y.atan2(vel.x) - PI / 2.0;
    commands.spawn((
        Sprite::from_image(img),
        Transform::from_xyz(pos.x, pos.y, 5.0).with_rotation(Quat::from_rotation_z(ang)),
        Bullet { vel, dmg, life, pierce, radius, hit: Vec::new() },
        GameEntity,
    ));
}

fn weapons(
    time: Res<Time>,
    mut run: ResMut<Run>,
    build: Res<Build>,
    art: Res<Art>,
    mut rng: ResMut<Rng>,
    mut sfx: ResMut<SfxQueue>,
    mut commands: Commands,
    player: Query<&Transform, With<Player>>,
    enemies: Query<(&Transform, &Enemy), Without<Player>>,
) {
    let Ok(ptf) = player.single() else { return };
    let pp = ptf.translation.truncate();
    let facing = (ptf.rotation * Vec3::Y).truncate();
    let d = dt(&time);
    run.cannon_cd -= d;
    run.harpoon_cd -= d;
    run.whirl_cd -= d;

    let nearest = |maxr: f32| -> Option<Vec2> {
        // Kraken jadi prioritas: kalau sudah dekat, semua tembakan diarahkan ke dia
        let boss = enemies
            .iter()
            .find(|(_, e)| e.kind == Kind::Kraken)
            .map(|(t, _)| t.translation.truncate())
            .filter(|p| p.distance(pp) <= maxr + 40.0);
        if boss.is_some() {
            return boss;
        }
        enemies
            .iter()
            .map(|(t, _)| t.translation.truncate())
            .filter(|p| p.distance(pp) <= maxr)
            .min_by(|a, b| a.distance_squared(pp).partial_cmp(&b.distance_squared(pp)).unwrap())
    };

    // Meriam: tembak musuh terdekat
    if build.cannon > 0 && run.cannon_cd <= 0.0 {
        if let Some(t) = nearest(170.0) {
            let lvl = build.cannon as f32;
            run.cannon_cd = 1.1 - 0.1 * lvl;
            let shots = 1 + (build.cannon as i32 - 1) / 2;
            sfx.0.push(Snd::Shoot);
            let base = (t - pp).normalize_or_zero();
            for k in 0..shots {
                let off = (k as f32 - (shots - 1) as f32 / 2.0) * 0.16;
                let dir = Vec2::from_angle(base.to_angle() + off);
                spawn_bullet(&mut commands, art.ball.clone(), pp, dir * 200.0, 9.0 + 3.0 * lvl, 1.0, 0, 3.0);
            }
        }
    }

    // Harpun: menembus banyak musuh
    if build.harpoon > 0 && run.harpoon_cd <= 0.0 {
        let lvl = build.harpoon as f32;
        run.harpoon_cd = 2.2 - 0.18 * lvl;
        let dir = match nearest(220.0) {
            Some(t) => (t - pp).normalize_or_zero(),
            None => facing,
        };
        sfx.0.push(Snd::Harpoon);
        let pierce = 2 + build.harpoon as i32 / 2;
        spawn_bullet(&mut commands, art.harpoon.clone(), pp, dir * 280.0, 22.0 + 8.0 * lvl, 0.8, pierce, 4.0);
    }

    // Pusaran: muncul di dekat musuh
    if build.whirl > 0 && run.whirl_cd <= 0.0 {
        let cands: Vec<Vec2> = enemies
            .iter()
            .map(|(t, _)| t.translation.truncate())
            .filter(|p| p.distance(pp) <= 150.0)
            .collect();
        if !cands.is_empty() {
            let lvl = build.whirl as f32;
            run.whirl_cd = 4.2 - 0.35 * lvl;
            sfx.0.push(Snd::Whirl);
            let c = cands[rng.below(cands.len())];
            let radius = 26.0 + 4.0 * lvl;
            commands.spawn((
                Sprite {
                    image: art.whirl.clone(),
                    custom_size: Some(Vec2::splat(radius * 2.0)),
                    ..default()
                },
                Transform::from_xyz(c.x, c.y, 2.0),
                Whirl { life: 2.6, tick: 0.0, radius, dmg: 6.0 + 2.5 * lvl },
                GameEntity,
            ));
        }
    }
}

fn anchors(
    time: Res<Time>,
    run: Res<Run>,
    build: Res<Build>,
    art: Res<Art>,
    mut commands: Commands,
    player: Query<&Transform, With<Player>>,
    mut anchors: Query<(Entity, &Anchor, &mut Transform), (Without<Player>, Without<Enemy>)>,
    mut enemies: Query<(&Transform, &mut Enemy), (Without<Anchor>, Without<Player>)>,
) {
    let Ok(ptf) = player.single() else { return };
    let pp = ptf.translation.truncate();
    let want = if build.anchor == 0 { 0 } else { 1 + build.anchor as usize / 2 };
    let have = anchors.iter().count();
    if have != want {
        for (e, _, _) in &anchors {
            commands.entity(e).despawn();
        }
        for idx in 0..want {
            commands.spawn((
                Sprite::from_image(art.anchor.clone()),
                Transform::from_xyz(pp.x, pp.y, 5.5),
                Anchor { idx },
                GameEntity,
            ));
        }
        return;
    }
    let _ = dt(&time);
    let lvl = build.anchor as f32;
    let speed = 2.2 + 0.25 * lvl;
    let radius = 34.0 + 2.0 * lvl;
    let dmg = 10.0 + 4.0 * lvl;
    for (_, a, mut tf) in &mut anchors {
        let ang = run.time * speed + a.idx as f32 * TAU / want as f32;
        let pos = pp + Vec2::from_angle(ang) * radius;
        tf.translation.x = pos.x;
        tf.translation.y = pos.y;
        tf.rotation = Quat::from_rotation_z(ang + PI / 2.0);
        for (et, mut e) in &mut enemies {
            if e.hit_cd <= 0.0 && et.translation.truncate().distance(pos) < e.radius + 6.0 {
                e.hp -= dmg;
                e.flash = 0.08;
                e.hit_cd = 0.45;
            }
        }
    }
}

fn bullets(
    time: Res<Time>,
    mut commands: Commands,
    mut bullets: Query<(Entity, &mut Transform, &mut Bullet), Without<Enemy>>,
    mut enemies: Query<(Entity, &Transform, &mut Enemy), Without<Bullet>>,
) {
    let d = dt(&time);
    for (be, mut bt, mut b) in &mut bullets {
        bt.translation += (b.vel * d).extend(0.0);
        b.life -= d;
        if b.life <= 0.0 {
            commands.entity(be).despawn();
            continue;
        }
        let bp = bt.translation.truncate();
        for (ee, et, mut e) in &mut enemies {
            if b.hit.contains(&ee) {
                continue;
            }
            if et.translation.truncate().distance(bp) < b.radius + e.radius {
                e.hp -= b.dmg;
                e.flash = 0.08;
                b.hit.push(ee);
                b.pierce -= 1;
                if b.pierce < 0 {
                    commands.entity(be).despawn();
                    break;
                }
            }
        }
    }
}

fn whirls(
    time: Res<Time>,
    mut commands: Commands,
    mut ws: Query<(Entity, &mut Transform, &mut Whirl), (Without<Enemy>, Without<Player>)>,
    mut enemies: Query<(&Transform, &mut Enemy), (Without<Whirl>, Without<Player>)>,
) {
    let d = dt(&time);
    for (e, mut tf, mut w) in &mut ws {
        w.life -= d;
        if w.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        tf.rotate_z(4.0 * d);
        w.tick -= d;
        if w.tick <= 0.0 {
            w.tick = 0.3;
            let c = tf.translation.truncate();
            for (et, mut en) in &mut enemies {
                if et.translation.truncate().distance(c) < w.radius + en.radius {
                    en.hp -= w.dmg;
                    en.flash = 0.06;
                }
            }
        }
    }
}

fn bolts(
    time: Res<Time>,
    mut run: ResMut<Run>,
    build: Res<Build>,
    art: Res<Art>,
    mut rng: ResMut<Rng>,
    mut sfx: ResMut<SfxQueue>,
    mut commands: Commands,
    player: Query<&Transform, With<Player>>,
    mut enemies: Query<(Entity, &Transform, &mut Enemy), Without<Player>>,
) {
    if build.bolt == 0 {
        return;
    }
    let Ok(ptf) = player.single() else { return };
    let pp = ptf.translation.truncate();
    run.bolt_cd -= dt(&time);
    if run.bolt_cd > 0.0 {
        return;
    }
    let mut cands: Vec<Entity> = enemies
        .iter()
        .filter(|(_, t, _)| t.translation.truncate().distance(pp) <= 180.0)
        .map(|(e, _, _)| e)
        .collect();
    if cands.is_empty() {
        return; // tunggu sampai ada musuh dekat
    }
    let lvl = build.bolt as f32;
    sfx.0.push(Snd::Bolt);
    run.bolt_cd = 3.2 - 0.35 * lvl;
    for i in (1..cands.len()).rev() {
        let j = rng.below(i + 1);
        cands.swap(i, j);
    }
    let n = 1 + build.bolt as usize / 2;
    for e in cands.into_iter().take(n) {
        if let Ok((_, tf, mut en)) = enemies.get_mut(e) {
            en.hp -= 18.0 + 7.0 * lvl;
            en.flash = 0.1;
            let p = tf.translation.truncate();
            commands.spawn((
                Sprite::from_image(art.bolt.clone()),
                Transform::from_xyz(p.x, p.y + 22.0, 6.0),
                Flash { life: 0.2, max: 0.2 },
                GameEntity,
            ));
        }
    }
}

fn mines(
    time: Res<Time>,
    mut run: ResMut<Run>,
    build: Res<Build>,
    art: Res<Art>,
    mut sfx: ResMut<SfxQueue>,
    mut commands: Commands,
    player: Query<&Transform, With<Player>>,
    mut mine_q: Query<(Entity, &Transform, &mut Mine)>,
    mut enemies: Query<(&Transform, &mut Enemy), (Without<Player>, Without<Mine>)>,
) {
    if build.mine == 0 {
        return;
    }
    let Ok(ptf) = player.single() else { return };
    let d = dt(&time);
    let lvl = build.mine as f32;
    // tebar ranjau baru (jumlah di laut dibatasi)
    run.mine_cd -= d;
    if run.mine_cd <= 0.0 && mine_q.iter().count() < 3 + build.mine as usize {
        run.mine_cd = 3.4 - 0.3 * lvl;
        commands.spawn((
            Sprite::from_image(art.mine.clone()),
            Transform::from_xyz(ptf.translation.x, ptf.translation.y, 1.5),
            Mine { life: 14.0, arm: 0.6 },
            GameEntity,
        ));
    }
    let blast = 30.0 + 4.0 * lvl;
    let dmg = 28.0 + 9.0 * lvl;
    for (e, tf, mut m) in &mut mine_q {
        m.life -= d;
        m.arm -= d;
        if m.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        if m.arm > 0.0 {
            continue;
        }
        let mp = tf.translation.truncate();
        let hit = enemies.iter().any(|(t, en)| t.translation.truncate().distance(mp) < en.radius + 10.0);
        if !hit {
            continue;
        }
        for (t, mut en) in &mut enemies {
            if t.translation.truncate().distance(mp) < blast + en.radius {
                en.hp -= dmg;
                en.flash = 0.1;
            }
        }
        sfx.0.push(Snd::Boom);
        commands.spawn((
            Sprite {
                image: art.boom.clone(),
                custom_size: Some(Vec2::splat(blast * 2.0)),
                ..default()
            },
            Transform::from_xyz(mp.x, mp.y, 6.0),
            Flash { life: 0.25, max: 0.25 },
            GameEntity,
        ));
        commands.entity(e).despawn();
    }
}

/// Meteor, Nova Api, dan Badai Es.
fn new_weapons(
    time: Res<Time>,
    mut run: ResMut<Run>,
    build: Res<Build>,
    art: Res<Art>,
    mut rng: ResMut<Rng>,
    mut sfx: ResMut<SfxQueue>,
    mut commands: Commands,
    player: Query<&Transform, With<Player>>,
    mut enemies: Query<(&Transform, &mut Enemy), Without<Player>>,
) {
    let Ok(ptf) = player.single() else { return };
    let pp = ptf.translation.truncate();
    let d = dt(&time);
    let mut blasts: Vec<(Vec2, f32, f32, Upgrade)> = Vec::new();
    if build.meteor > 0 {
        run.meteor_cd -= d;
        if run.meteor_cd <= 0.0 {
            let l = build.meteor as f32;
            let near: Vec<Vec2> = enemies
                .iter()
                .map(|(t, _)| t.translation.truncate())
                .filter(|p| p.distance(pp) < 160.0)
                .collect();
            if !near.is_empty() {
                run.meteor_cd = 2.6 - 0.2 * l;
                for _ in 0..1 + build.meteor / 2 {
                    let i = (rng.f() * near.len() as f32) as usize % near.len();
                    blasts.push((near[i], 26.0 + 3.0 * l, 35.0 + 12.0 * l, Upgrade::Meteor));
                }
            }
        }
    }
    if build.nova > 0 {
        run.nova_cd -= d;
        if run.nova_cd <= 0.0 {
            let l = build.nova as f32;
            run.nova_cd = 4.0 - 0.3 * l;
            blasts.push((pp, 50.0 + 9.0 * l, 18.0 + 9.0 * l, Upgrade::Nova));
        }
    }
    if build.frost > 0 {
        run.frost_cd -= d;
        if run.frost_cd <= 0.0 {
            let l = build.frost as f32;
            run.frost_cd = 5.0 - 0.3 * l;
            blasts.push((pp, 70.0 + 10.0 * l, 6.0 + 4.0 * l, Upgrade::Frost));
        }
    }
    for (pos, radius, dmg, up) in blasts {
        for (t, mut en) in &mut enemies {
            if t.translation.truncate().distance(pos) < radius + en.radius {
                en.hp -= dmg;
                en.flash = 0.1;
                if up == Upgrade::Frost && en.kind != Kind::Kraken {
                    en.speed = (en.speed * 0.6).max(14.0);
                }
            }
        }
        sfx.0.push(Snd::Boom);
        let image = match up {
            Upgrade::Meteor => art.boom.clone(),
            _ => art.icons[up.index()].clone(),
        };
        commands.spawn((
            Sprite { image, custom_size: Some(Vec2::splat(radius * 2.0)), ..default() },
            Transform::from_xyz(pos.x, pos.y, 6.0),
            Flash { life: 0.35, max: 0.35 },
            GameEntity,
        ));
    }
}

/// Buih di belakang kapal.
fn wake(
    time: Res<Time>,
    state: Res<State<GameState>>,
    art: Res<Art>,
    mut cd: Local<f32>,
    mut last: Local<Vec2>,
    player: Query<&Transform, With<Player>>,
    mut commands: Commands,
) {
    let Ok(ptf) = player.single() else { return };
    *cd -= dt(&time);
    if *state.get() != GameState::Playing || *cd > 0.0 {
        return;
    }
    *cd = 0.06;
    let pos = ptf.translation.truncate();
    if pos.distance(*last) > 1.0 {
        let back = (ptf.rotation * Vec3::Y).truncate() * -9.0;
        commands.spawn((
            Sprite::from_color(Color::WHITE, Vec2::splat(3.0)),
            Transform::from_xyz(pos.x + back.x, pos.y + back.y, 1.0),
            Flash { life: 0.6, max: 0.6 },
            GameEntity,
        ));
    }
    *last = pos;
}

/// Suasana laut berganti tiap 50 detik: siang, senja, malam, badai.
fn sea_theme(run: Res<Run>, time: Res<Time>, mut tiles: Query<&mut Sprite, With<BgTile>>) {
    const SEA: [Vec3; 4] = [
        Vec3::new(1.0, 1.0, 1.0),
        Vec3::new(1.7, 0.8, 0.75),
        Vec3::new(0.45, 0.45, 0.95),
        Vec3::new(0.65, 0.95, 0.7),
    ];
    let target = SEA[(run.time / 50.0) as usize % 4];
    let k = (dt(&time) * 1.5).min(1.0);
    for mut sp in &mut tiles {
        let c = sp.color.to_srgba();
        let v = Vec3::new(c.red, c.green, c.blue).lerp(target, k);
        sp.color = Color::srgb(v.x, v.y, v.z);
    }
}

/// Pedang: mengibas busur di depan kapal, lalu melepas ombak yang menembus musuh.
fn sword(
    time: Res<Time>,
    mut run: ResMut<Run>,
    build: Res<Build>,
    art: Res<Art>,
    mut sfx: ResMut<SfxQueue>,
    mut commands: Commands,
    player: Query<&Transform, With<Player>>,
    mut enemies: Query<(&Transform, &mut Enemy), Without<Player>>,
) {
    if build.sword == 0 {
        return;
    }
    let Ok(ptf) = player.single() else { return };
    let pp = ptf.translation.truncate();
    run.sword_cd -= dt(&time);
    if run.sword_cd > 0.0 {
        return;
    }
    // arah kibasan: musuh terdekat; tidak ada musuh dekat = tunggu
    let target = enemies
        .iter()
        .map(|(t, _)| t.translation.truncate())
        .filter(|p| p.distance(pp) <= 120.0)
        .min_by(|a, b| a.distance_squared(pp).partial_cmp(&b.distance_squared(pp)).unwrap());
    let Some(target) = target else { return };
    let dir = (target - pp).normalize_or_zero();
    if dir == Vec2::ZERO {
        return;
    }
    let lvl = build.sword as f32;
    run.sword_cd = 2.6 - 0.22 * lvl;
    sfx.0.push(Snd::Sword);

    // kibasan: semua musuh di busur depan kapal
    let range = 36.0 + 3.0 * lvl;
    let dmg = 14.0 + 5.0 * lvl;
    for (t, mut en) in &mut enemies {
        let to = t.translation.truncate() - pp;
        if to.length() - en.radius < range && to.normalize_or_zero().dot(dir) > 0.2 {
            en.hp -= dmg;
            en.flash = 0.1;
        }
    }
    let ang = dir.to_angle() - PI / 2.0;
    commands.spawn((
        Sprite {
            image: art.slash.clone(),
            custom_size: Some(Vec2::new(range * 2.0, range)),
            ..default()
        },
        Transform::from_xyz(pp.x + dir.x * range * 0.45, pp.y + dir.y * range * 0.45, 6.0)
            .with_rotation(Quat::from_rotation_z(ang)),
        Flash { life: 0.18, max: 0.18 },
        GameEntity,
    ));

    // ombak: melaju ke depan dan menembus semua musuh di jalurnya (sekali kena per musuh)
    let waves = 1 + build.sword as i32 / 3;
    for k in 0..waves {
        let a = dir.to_angle() + (k as f32 - (waves - 1) as f32 / 2.0) * 0.5;
        let v = Vec2::from_angle(a);
        spawn_bullet(&mut commands, art.wave.clone(), pp + v * 14.0, v * 150.0, 7.0 + 3.0 * lvl, 1.0, 99, 11.0);
    }
    if build.sword >= 4 {
        // level 4 ke atas: ombak juga ke belakang
        let v = -dir;
        spawn_bullet(&mut commands, art.wave.clone(), pp + v * 14.0, v * 150.0, 7.0 + 3.0 * lvl, 1.0, 99, 11.0);
    }
}

fn flash_fx(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Flash, &mut Sprite)>,
) {
    let d = dt(&time);
    for (e, mut f, mut sprite) in &mut q {
        f.life -= d;
        if f.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let a = (f.life / f.max).clamp(0.0, 1.0);
        sprite.color = Color::srgba(1.0, 1.0, 1.0, a);
    }
}

// ------------------------------------------------------------------ kena musuh, mati, mutiara
fn contact_damage(
    mut sfx: ResMut<SfxQueue>,
    mut run: ResMut<Run>,
    mut next: ResMut<NextState<GameState>>,
    mut player: Query<(&Transform, &mut Player), Without<Enemy>>,
    enemies: Query<(&Transform, &Enemy), Without<Player>>,
) {
    let Ok((ptf, mut p)) = player.single_mut() else { return };
    let pp = ptf.translation.truncate();
    if p.hurt <= 0.0 {
        for (et, e) in &enemies {
            if et.translation.truncate().distance(pp) < e.radius + 6.0 {
                p.hp -= e.dmg;
                p.hurt = 0.6;
                run.shake = 0.3;
                sfx.0.push(Snd::Hurt);
                break;
            }
        }
    }
    if p.hp <= 0.0 {
        next.set(GameState::GameOver);
    }
}

fn reap_enemies(
    mut sfx: ResMut<SfxQueue>,
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut rng: ResMut<Rng>,
    mut next: ResMut<NextState<GameState>>,
    player: Query<&Transform, With<Player>>,
    enemies: Query<(Entity, &Transform, &Enemy), Without<Player>>,
) {
    let Ok(ptf) = player.single() else { return };
    let pp = ptf.translation.truncate();
    for (e, tf, en) in &enemies {
        let pos = tf.translation.truncate();
        if en.hp <= 0.0 {
            commands.entity(e).despawn();
            run.kills += 1;
            sfx.0.push(Snd::Kill);
            let big = en.xp >= 5;
            commands.spawn((
                Sprite {
                    image: art.pearl.clone(),
                    color: if big { Color::srgb(1.0, 0.85, 0.3) } else { Color::WHITE },
                    ..default()
                },
                Transform::from_xyz(pos.x, pos.y, 1.0).with_scale(Vec3::splat(if big { 1.6 } else { 1.0 })),
                Gem { xp: en.xp, heal: 0.0, pulled: false },
                GameEntity,
            ));
            if en.kind != Kind::Kraken && rng.f() < HEART_CHANCE {
                commands.spawn((
                    Sprite::from_image(art.icons[Upgrade::Hull.index()].clone()),
                    Transform::from_xyz(pos.x + 5.0, pos.y, 1.1).with_scale(Vec3::splat(0.8)),
                    Gem { xp: 0, heal: HEART_HEAL, pulled: false },
                    GameEntity,
                ));
            }
            if en.kind == Kind::Kraken {
                next.set(GameState::Victory);
            }
        } else if pos.distance(pp) > 700.0 && en.kind != Kind::Kraken {
            commands.entity(e).despawn();
        }
    }
}

fn gems(
    mut sfx: ResMut<SfxQueue>,
    time: Res<Time>,
    build: Res<Build>,
    mut run: ResMut<Run>,
    mut commands: Commands,
    mut player: Query<(&Transform, &mut Player), Without<Gem>>,
    mut gems: Query<(Entity, &mut Transform, &mut Gem), Without<Player>>,
) {
    let Ok((ptf, mut pl)) = player.single_mut() else { return };
    let pp = ptf.translation.truncate();
    let d = dt(&time);
    let magnet = 34.0 + 16.0 * build.net as f32;
    for (e, mut tf, mut g) in &mut gems {
        let to = pp - tf.translation.truncate();
        let dist = to.length();
        if dist < 7.0 {
            run.xp += g.xp;
            if g.heal > 0.0 {
                pl.hp = (pl.hp + g.heal).min(build.max_hp());
                sfx.0.push(Snd::Heal);
            } else {
                sfx.0.push(Snd::Pickup);
            }
            commands.entity(e).despawn();
            continue;
        }
        if dist > 900.0 {
            commands.entity(e).despawn(); // jauh tertinggal, buang supaya HP tidak berat
            continue;
        }
        if dist < magnet {
            g.pulled = true;
        }
        if g.pulled {
            tf.translation += (to.normalize_or_zero() * 150.0 * d).extend(0.0);
        }
    }
}

fn level_check(mut run: ResMut<Run>, mut sfx: ResMut<SfxQueue>, mut next: ResMut<NextState<GameState>>) {
    // jangan menimpa GameOver / Victory yang baru ditetapkan di frame yang sama
    if !matches!(*next, NextState::Unchanged) {
        return;
    }
    if run.xp >= run.xp_next {
        run.xp -= run.xp_next;
        run.level += 1;
        run.xp_next = xp_needed(run.level);
        sfx.0.push(Snd::LevelUp);
        next.set(GameState::LevelUp);
    }
}

// ------------------------------------------------------------------ HUD
fn hud(
    run: Res<Run>,
    build: Res<Build>,
    player: Query<&Player>,
    enemies: Query<&Enemy>,
    mut text: Query<&mut Text, With<HudText>>,
    mut xp_fill: Query<&mut Node, (With<XpFill>, Without<HpFill>)>,
    mut hp_fill: Query<&mut Node, (With<HpFill>, Without<XpFill>)>,
) {
    let Ok(p) = player.single() else { return };
    let max_hp = build.max_hp();
    if let Ok(mut t) = text.single_mut() {
        let secs = run.time as u32;
        let mut s = format!(
            "Lv {}   {:02}:{:02}\nHP {}/{}   Musuh {}   Kill {}",
            run.level,
            secs / 60,
            secs % 60,
            p.hp.max(0.0) as u32,
            max_hp as u32,
            enemies.iter().count(),
            run.kills
        );
        if run.warn > 0.0 {
            s.push_str("\n!! GELOMBANG HIU !!");
        }
        if let Some(k) = enemies.iter().find(|e| e.kind == Kind::Kraken) {
            s.push_str(&format!("\n!! KRAKEN {}% !!", (k.hp / KRAKEN_HP * 100.0).ceil().max(0.0) as u32));
        }
        t.0 = s;
    }
    if let Ok(mut n) = xp_fill.single_mut() {
        n.width = Val::Percent((run.xp as f32 / run.xp_next as f32 * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut n) = hp_fill.single_mut() {
        n.width = Val::Percent((p.hp / max_hp * 100.0).clamp(0.0, 100.0));
    }
}

fn boss_bar(
    enemies: Query<&Enemy>,
    mut root: Query<&mut Node, (With<BossRoot>, Without<BossFill>)>,
    mut fill: Query<&mut Node, (With<BossFill>, Without<BossRoot>)>,
) {
    let kraken = enemies.iter().find(|e| e.kind == Kind::Kraken);
    if let Ok(mut r) = root.single_mut() {
        r.display = if kraken.is_some() { Display::Flex } else { Display::None };
    }
    if let (Some(k), Ok(mut f)) = (kraken, fill.single_mut()) {
        f.width = Val::Percent((k.hp / KRAKEN_HP * 100.0).clamp(0.0, 100.0));
    }
}

fn boost_ui(
    run: Res<Run>,
    mut cool: Query<&mut Node, With<BoostCool>>,
    mut btn: Query<&mut BackgroundColor, With<BoostBtn>>,
    mut text: Query<&mut TextColor, With<BoostText>>,
) {
    if let Ok(mut n) = cool.single_mut() {
        n.height = Val::Percent((run.boost_cd / BOOST_CD * 100.0).clamp(0.0, 100.0));
    }
    let ready = run.boost_cd <= 0.0;
    let active = run.boost > 0.0;
    if let Ok(mut b) = btn.single_mut() {
        b.0 = if active {
            Color::srgba(0.95, 0.75, 0.20, 0.85)
        } else if ready {
            Color::srgba(0.10, 0.45, 0.70, 0.80)
        } else {
            Color::srgba(0.10, 0.25, 0.38, 0.70)
        };
    }
    if let Ok(mut t) = text.single_mut() {
        t.0 = if ready || active { Color::WHITE } else { Color::srgb(0.65, 0.75, 0.85) };
    }
}

/// Deretan ikon senjata dan pasif yang dipakai, lengkap dengan levelnya (kanan atas).
fn loadout_ui(
    build: Res<Build>,
    art: Res<Art>,
    mut commands: Commands,
    root: Query<Entity, With<LoadoutRoot>>,
) {
    if !build.is_changed() {
        return;
    }
    let Ok(root) = root.single() else { return };
    commands.entity(root).despawn_related::<Children>();
    commands.entity(root).with_children(|r| {
        for u in Upgrade::ALL {
            let lvl = u.level(&build);
            if lvl == 0 {
                continue;
            }
            r.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|c| {
                c.spawn((
                    ImageNode::new(art.icons[u.index()].clone()),
                    Node { width: Val::Px(26.0), height: Val::Px(26.0), ..default() },
                ));
                c.spawn((Text::new(format!("{lvl}")), font(14.0), TextColor(Color::WHITE)));
            });
        }
    });
}

// ------------------------------------------------------------------ jeda
fn pause_input(
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    state: Res<State<GameState>>,
    mut sfx: ResMut<SfxQueue>,
    mut next: ResMut<NextState<GameState>>,
) {
    let win_w = windows.single().map(|w| w.width()).unwrap_or(f32::MAX);
    // Escape (PC) dan tombol Back (Android) menjeda / melanjutkan
    let key = keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::BrowserBack);
    let tap = touches.iter_just_pressed().next();
    let on_btn = tap.map(|t| on_pause_btn(t.position(), win_w)).unwrap_or(false);
    match state.get() {
        GameState::Playing => {
            if key || on_btn {
                sfx.0.push(Snd::Click);
                next.set(GameState::Paused);
            }
        }
        GameState::Paused => {
            if key || tap.is_some() || mouse.just_pressed(MouseButton::Left) {
                next.set(GameState::Playing);
            }
        }
        _ => {}
    }
}

fn pause_enter(mut commands: Commands, mut joy: ResMut<Joystick>) {
    *joy = Joystick::default();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.05, 0.12, 0.7)),
            PauseUi,
        ))
        .with_children(|p| {
            p.spawn((Text::new("JEDA"), font(34.0), TextColor(Color::srgb(1.0, 0.9, 0.4))));
            p.spawn((Text::new("Sentuh layar untuk lanjut"), font(18.0), TextColor(Color::WHITE)));
        });
}

fn pause_exit(mut commands: Commands, ui: Query<Entity, With<PauseUi>>) {
    for e in &ui {
        commands.entity(e).despawn();
    }
}

// ------------------------------------------------------------------ naik level
const CARD_LEFT: f32 = 3.0;
const CARD_STEP: f32 = 32.5;
const CARD_W: f32 = 29.0;
const CARD_TOP: f32 = 24.0;
const CARD_H: f32 = 60.0;

fn levelup_enter(
    mut commands: Commands,
    mut run: ResMut<Run>,
    build: Res<Build>,
    mut rng: ResMut<Rng>,
    art: Res<Art>,
    mut next: ResMut<NextState<GameState>>,
    mut player: Query<&mut Player>,
) {
    let mut pool: Vec<Upgrade> =
        Upgrade::ALL.iter().copied().filter(|u| u.level(&build) < u.max()).collect();
    if pool.is_empty() {
        // semua sudah maksimal: pulihkan nyawa saja
        if let Ok(mut p) = player.single_mut() {
            p.hp = build.max_hp();
        }
        next.set(GameState::Playing);
        return;
    }
    for i in (1..pool.len()).rev() {
        let j = rng.below(i + 1);
        pool.swap(i, j);
    }
    pool.truncate(3);
    run.choices = pool.clone();

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.05, 0.12, 0.8)),
            LevelUpUi,
        ))
        .with_children(|root| {
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(7.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|t| {
                t.spawn((
                    Text::new(format!("NAIK LEVEL {}!  Pilih satu", run.level)),
                    font(26.0),
                    TextColor(Color::srgb(1.0, 0.9, 0.4)),
                ));
            });

            for (i, u) in pool.iter().enumerate() {
                let lvl = u.level(&build);
                let passive = matches!(u, Upgrade::Sail | Upgrade::Hull | Upgrade::Net);
                let bar = format!("{}{}", "#".repeat(lvl as usize + 1), "-".repeat((u.max() - lvl - 1) as usize));
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(CARD_LEFT + i as f32 * CARD_STEP),
                        top: Val::Percent(CARD_TOP),
                        width: Val::Percent(CARD_W),
                        height: Val::Percent(CARD_H),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        row_gap: Val::Px(8.0),
                        padding: UiRect::all(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(if passive { Color::srgb(0.12, 0.34, 0.28) } else { Color::srgb(0.12, 0.28, 0.42) }),
                ))
                .with_children(|c| {
                    c.spawn((
                        Text::new(if lvl == 0 { "BARU!" } else { if passive { "PASIF" } else { "SENJATA" } }),
                        font(14.0),
                        TextColor(if lvl == 0 { Color::srgb(1.0, 0.9, 0.3) } else { Color::srgb(0.6, 0.75, 0.85) }),
                    ));
                    c.spawn((
                        ImageNode::new(art.icons[u.index()].clone()),
                        Node { width: Val::Px(48.0), height: Val::Px(48.0), ..default() },
                    ));
                    c.spawn((
                        Text::new(format!("{}  Lv {}", u.name(), lvl + 1)),
                        font(22.0),
                        TextColor(Color::WHITE),
                    ));
                    c.spawn((Text::new(bar), font(16.0), TextColor(Color::srgb(1.0, 0.85, 0.3))));
                    c.spawn((
                        Text::new(u.desc()),
                        font(15.0),
                        TextColor(Color::srgb(0.8, 0.9, 1.0)),
                    ));
                });
            }
        });
}

fn card_at(pos: Vec2, win: Vec2, count: usize) -> Option<usize> {
    let px = pos.x / win.x * 100.0;
    let py = pos.y / win.y * 100.0;
    if py < CARD_TOP || py > CARD_TOP + CARD_H {
        return None;
    }
    (0..count).find(|i| {
        let l = CARD_LEFT + *i as f32 * CARD_STEP;
        px >= l && px <= l + CARD_W
    })
}

fn levelup_input(
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut commands: Commands,
    run: Res<Run>,
    mut build: ResMut<Build>,
    mut sfx: ResMut<SfxQueue>,
    ui: Query<Entity, With<LevelUpUi>>,
    mut player: Query<&mut Player>,
    mut next: ResMut<NextState<GameState>>,
) {
    let Ok(win) = windows.single() else { return };
    let size = Vec2::new(win.width(), win.height());
    let n = run.choices.len();
    let mut pick: Option<usize> = None;

    for t in touches.iter_just_pressed() {
        if let Some(i) = card_at(t.position(), size, n) {
            pick = Some(i);
        }
    }
    if mouse.just_pressed(MouseButton::Left) {
        if let Some(p) = win.cursor_position() {
            if let Some(i) = card_at(p, size, n) {
                pick = Some(i);
            }
        }
    }
    for (k, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3].iter().enumerate() {
        if keys.just_pressed(*key) && k < n {
            pick = Some(k);
        }
    }

    if let Some(i) = pick {
        let u = run.choices[i];
        sfx.0.push(Snd::Click);
        u.apply(&mut build);
        if u == Upgrade::Hull {
            if let Ok(mut p) = player.single_mut() {
                p.hp = (p.hp + 25.0).min(build.max_hp());
            }
        }
        for e in &ui {
            commands.entity(e).despawn();
        }
        next.set(GameState::Playing);
    }
}

// ------------------------------------------------------------------ menang / kalah
fn end_screen(commands: &mut Commands, title: &str, color: Color, stats: String) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.05, 0.12, 0.82)),
            EndUi,
        ))
        .with_children(|p| {
            p.spawn((Text::new(title), font(40.0), TextColor(color)));
            p.spawn((Text::new(stats), font(22.0), TextColor(Color::WHITE)));
            p.spawn((
                Text::new("Sentuh layar untuk main lagi"),
                font(20.0),
                TextColor(Color::srgb(0.8, 0.9, 1.0)),
            ));
        });
}

fn stats_text(run: &Run) -> String {
    let secs = run.time as u32;
    format!("Bertahan {:02}:{:02}   Level {}   Musuh dikalahkan {}", secs / 60, secs % 60, run.level, run.kills)
}

fn game_over_screen(mut commands: Commands, mut run: ResMut<Run>, mut sfx: ResMut<SfxQueue>) {
    run.end_timer = 0.7;
    sfx.0.push(Snd::Lose);
    end_screen(&mut commands, "KAPAL TENGGELAM", Color::srgb(1.0, 0.4, 0.4), stats_text(&run));
}

fn victory_screen(mut commands: Commands, mut run: ResMut<Run>, mut sfx: ResMut<SfxQueue>) {
    run.end_timer = 0.7;
    sfx.0.push(Snd::Win);
    end_screen(&mut commands, "KRAKEN KALAH! KAMU MENANG", Color::srgb(1.0, 0.9, 0.4), stats_text(&run));
}

fn end_input(
    time: Res<Time>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    art: Res<Art>,
    mut commands: Commands,
    mut run: ResMut<Run>,
    mut build: ResMut<Build>,
    mut joy: ResMut<Joystick>,
    clear: Query<Entity, Or<(With<GameEntity>, With<EndUi>)>>,
    mut cam: Query<&mut Transform, With<GameCamera>>,
    mut next: ResMut<NextState<GameState>>,
) {
    run.end_timer -= time.delta_secs();
    if run.end_timer > 0.0 {
        return;
    }
    let tapped = touches.iter_just_pressed().next().is_some()
        || mouse.just_pressed(MouseButton::Left)
        || keys.just_pressed(KeyCode::Space)
        || keys.just_pressed(KeyCode::Enter);
    if !tapped {
        return;
    }
    for e in &clear {
        commands.entity(e).despawn();
    }
    *run = Run::default();
    *build = Build::default();
    *joy = Joystick::default();
    if let Ok(mut c) = cam.single_mut() {
        c.translation.x = 0.0;
        c.translation.y = 0.0;
    }
    spawn_player(&mut commands, &art);
    next.set(GameState::Playing);
}

// ------------------------------------------------------------------ suara
// Dibuat sebagai fitur Cargo "sound" (aktif secara default). Tanpa fitur ini game tetap jalan, hanya diam.
#[cfg(feature = "sound")]
mod sound {
    use super::*;
    use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings, Volume};

    #[derive(Resource)]
    struct Bank(Vec<Handle<AudioSource>>);

    pub fn plugin(app: &mut App) {
        app.add_systems(Startup, load).add_systems(Update, play);
    }

    fn load(mut commands: Commands, assets: Res<AssetServer>) {
        let clips = Snd::ALL
            .iter()
            .map(|s| assets.load::<AudioSource>(format!("sfx/{}.wav", s.file())))
            .collect();
        commands.insert_resource(Bank(clips));
    }

    fn play(
        time: Res<Time>,
        bank: Option<Res<Bank>>,
        mut queue: ResMut<SfxQueue>,
        mut last: Local<Vec<f32>>,
        mut commands: Commands,
    ) {
        let now = time.elapsed_secs();
        if last.len() != Snd::ALL.len() {
            *last = vec![-10.0; Snd::ALL.len()];
        }
        let pending: Vec<Snd> = queue.0.drain(..).collect();
        let Some(bank) = bank else { return };
        for s in pending {
            let i = Snd::ALL.iter().position(|x| *x == s).unwrap_or(0);
            let (vol, gap) = s.tune();
            if now - last[i] < gap {
                continue;
            }
            last[i] = now;
            commands.spawn((
                AudioPlayer::new(bank.0[i].clone()),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol)),
            ));
        }
    }
}

#[cfg(not(feature = "sound"))]
mod sound {
    use super::*;

    pub fn plugin(app: &mut App) {
        app.add_systems(Update, |mut queue: ResMut<SfxQueue>| queue.0.clear());
    }
}

// ------------------------------------------------------------------ tes tanpa layar
// Jalankan: cargo test --lib
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        asset::AssetPlugin, input::InputPlugin, state::app::StatesPlugin, time::TimeUpdateStrategy,
    };
    use std::time::Duration;

    #[derive(Resource, Default)]
    struct Press(Option<KeyCode>);

    /// Menekan tombol "palsu" tepat sebelum sistem input game jalan.
    fn inject(mut p: ResMut<Press>, mut keys: ResMut<ButtonInput<KeyCode>>) {
        if let Some(k) = p.0.take() {
            keys.release(k);
            keys.press(k);
        }
    }

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin, StatesPlugin))
            .init_asset::<Image>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
            .init_resource::<Press>();
        add_game(&mut app);
        app.add_systems(
            Update,
            inject.before(input_system).before(levelup_input).before(end_input).before(pause_input),
        );
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        app
    }

    fn run(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.update();
        }
    }

    fn state(app: &App) -> GameState {
        *app.world().resource::<State<GameState>>().get()
    }

    fn count<C: Component>(app: &mut App) -> usize {
        let mut q = app.world_mut().query::<&C>();
        q.iter(app.world()).count()
    }

    /// Main otomatis: kalau muncul pilihan upgrade, ambil yang pertama.
    fn play(app: &mut App, frames: usize) {
        for _ in 0..frames {
            if state(app) == GameState::LevelUp {
                app.world_mut().resource_mut::<Press>().0 = Some(KeyCode::Digit1);
            }
            app.update();
        }
    }

    #[test]
    fn jalan_satu_menit_tanpa_crash() {
        let mut app = test_app();
        play(&mut app, 60 * 60);
        let r = app.world().resource::<Run>();
        assert!(r.time > 20.0 || state(&app) == GameState::GameOver, "waktu tidak jalan");
        assert!(r.kills > 0 || state(&app) == GameState::GameOver, "tidak ada musuh yang kalah");
    }

    #[test]
    fn naik_level_lalu_pilih_upgrade() {
        let mut app = test_app();
        run(&mut app, 3);
        {
            let mut r = app.world_mut().resource_mut::<Run>();
            r.xp = r.xp_next;
        }
        run(&mut app, 3);
        assert_eq!(state(&app), GameState::LevelUp);
        assert_eq!(app.world().resource::<Run>().level, 2);
        assert_eq!(app.world().resource::<Run>().choices.len(), 3);
        app.world_mut().resource_mut::<Press>().0 = Some(KeyCode::Digit1);
        run(&mut app, 3);
        assert_eq!(state(&app), GameState::Playing);
        let b = app.world().resource::<Build>();
        let total = b.cannon + b.harpoon + b.anchor + b.whirl + b.bolt + b.mine + b.sword + b.meteor + b.nova + b.frost + b.sail + b.hull + b.net;
        assert_eq!(total, 2, "tepat satu upgrade harus bertambah");
        assert_eq!(count::<LevelUpUi>(&mut app), 0);
    }

    #[test]
    fn mati_lalu_main_ulang() {
        let mut app = test_app();
        run(&mut app, 3);
        {
            let mut q = app.world_mut().query::<&mut Player>();
            for mut p in q.iter_mut(app.world_mut()) {
                p.hp = 0.0;
            }
        }
        run(&mut app, 3);
        assert_eq!(state(&app), GameState::GameOver);
        assert_eq!(count::<EndUi>(&mut app), 1);
        run(&mut app, 60); // lewat jeda 0,7 detik
        app.world_mut().resource_mut::<Press>().0 = Some(KeyCode::Space);
        run(&mut app, 3);
        assert_eq!(state(&app), GameState::Playing);
        assert_eq!(count::<Player>(&mut app), 1);
        assert_eq!(count::<EndUi>(&mut app), 0);
        assert_eq!(app.world().resource::<Run>().kills, 0);
    }

    #[test]
    fn kraken_kalah_berarti_menang() {
        let mut app = test_app();
        run(&mut app, 3);
        app.world_mut().resource_mut::<Run>().time = BOSS_TIME;
        run(&mut app, 3);
        let mut found = false;
        {
            let mut q = app.world_mut().query::<&mut Enemy>();
            for mut e in q.iter_mut(app.world_mut()) {
                if e.kind == Kind::Kraken {
                    e.hp = 0.0;
                    found = true;
                }
            }
        }
        assert!(found, "Kraken tidak muncul");
        run(&mut app, 3);
        assert_eq!(state(&app), GameState::Victory);
    }

    #[test]
    fn semua_senjata_maksimal_stabil() {
        let mut app = test_app();
        run(&mut app, 3);
        {
            let mut b = app.world_mut().resource_mut::<Build>();
            b.cannon = 6;
            b.harpoon = 6;
            b.anchor = 6;
            b.whirl = 6;
            b.bolt = 6;
            b.mine = 6;
            b.sword = 6;
            b.sail = 5;
            b.hull = 5;
            b.net = 5;
        }
        app.world_mut().resource_mut::<Run>().time = 150.0;
        play(&mut app, 60 * 40);
        assert!(app.world().resource::<Run>().kills > 5, "senjata tidak mengenai apa pun");
        assert_eq!(count::<Anchor>(&mut app), 4);
    }

    #[test]
    fn ranjau_meledak_saat_musuh_lewat() {
        let mut app = test_app();
        run(&mut app, 3);
        app.world_mut().resource_mut::<Build>().mine = 3;
        app.world_mut().resource_mut::<Run>().mine_cd = 0.0;
        run(&mut app, 3);
        assert!(count::<Mine>(&mut app) >= 1, "ranjau tidak ditebar");
        // tunggu ranjau aktif, lalu taruh musuh diam di atasnya
        run(&mut app, 60);
        let pos = {
            let mut q = app.world_mut().query::<(&Transform, &Mine)>();
            q.iter(app.world()).next().map(|(t, _)| t.translation).expect("ranjau hilang")
        };
        app.world_mut().spawn((
            Sprite::from_image(Handle::<Image>::default()),
            Transform::from_xyz(pos.x, pos.y, 3.0),
            Enemy { kind: Kind::Jelly, hp: 500.0, speed: 0.0, dmg: 0.0, radius: 6.0, xp: 1, flash: 0.0, hit_cd: 0.0, phase: 0.0 },
            GameEntity,
        ));
        run(&mut app, 3);
        let mut q = app.world_mut().query::<&Enemy>();
        assert!(q.iter(app.world()).any(|e| e.hp < 500.0), "ranjau tidak melukai musuh");
    }

    #[test]
    fn pedang_mengibas_dan_membuat_ombak() {
        let mut app = test_app();
        run(&mut app, 3);
        app.world_mut().resource_mut::<Build>().sword = 4;
        app.world_mut().resource_mut::<Run>().sword_cd = 0.0;
        app.world_mut().spawn((
            Sprite::from_image(Handle::<Image>::default()),
            Transform::from_xyz(30.0, 0.0, 3.0),
            Enemy { kind: Kind::Jelly, hp: 500.0, speed: 0.0, dmg: 0.0, radius: 6.0, xp: 1, flash: 0.0, hit_cd: 0.0, phase: 0.0 },
            GameEntity,
        ));
        run(&mut app, 2);
        let mut q = app.world_mut().query::<&Enemy>();
        assert!(q.iter(app.world()).any(|e| e.hp < 500.0), "kibasan tidak mengenai musuh");
        assert!(count::<Bullet>(&mut app) >= 2, "ombak tidak muncul (depan dan belakang di level 4)");
    }

    #[test]
    fn boost_lari_mempercepat_lalu_butuh_jeda() {
        let mut app = test_app();
        run(&mut app, 3);
        app.world_mut().resource_mut::<Press>().0 = Some(KeyCode::ShiftLeft);
        run(&mut app, 20);
        {
            let r = app.world().resource::<Run>();
            assert!(r.boost > 0.0, "boost tidak menyala");
            assert!(r.boost_cd > 0.0, "boost harus punya jeda");
        }
        let mut q = app.world_mut().query::<&Player>();
        let speed = q.iter(app.world()).next().map(|p| p.vel.length()).unwrap_or(0.0);
        assert!(speed > 60.0, "kapal tidak melaju saat boost: {speed}");
        // boost habis, jeda belum selesai: tekan lagi tidak berpengaruh
        run(&mut app, 80);
        app.world_mut().resource_mut::<Press>().0 = Some(KeyCode::ShiftLeft);
        run(&mut app, 2);
        assert!(app.world().resource::<Run>().boost <= 0.0, "boost menyala padahal masih jeda");
    }

    #[test]
    fn petir_menyambar_musuh_dekat() {
        let mut app = test_app();
        run(&mut app, 3);
        app.world_mut().resource_mut::<Build>().bolt = 3;
        app.world_mut().resource_mut::<Run>().bolt_cd = 0.0;
        // musuh diam di dekat kapal, nyawa besar supaya tidak langsung mati
        let art_img = Handle::<Image>::default();
        app.world_mut().spawn((
            Sprite::from_image(art_img),
            Transform::from_xyz(40.0, 0.0, 3.0),
            Enemy { kind: Kind::Jelly, hp: 500.0, speed: 0.0, dmg: 0.0, radius: 6.0, xp: 1, flash: 0.0, hit_cd: 0.0, phase: 0.0 },
            GameEntity,
        ));
        run(&mut app, 3);
        let mut q = app.world_mut().query::<&Enemy>();
        let sakit = q.iter(app.world()).any(|e| e.hp < 500.0);
        assert!(sakit, "petir tidak mengenai musuh");
    }

    #[test]
    fn gelombang_hiu_dan_kepiting_muncul() {
        let mut app = test_app();
        run(&mut app, 3);
        app.world_mut().resource_mut::<Run>().time = SWARMS[0];
        run(&mut app, 2);
        assert_eq!(app.world().resource::<Run>().swarm, 1);
        let mut q = app.world_mut().query::<&Enemy>();
        let hiu = q.iter(app.world()).filter(|e| e.kind == Kind::Shark).count();
        assert!(hiu >= 12, "cincin hiu tidak muncul ({hiu})");
    }

    #[test]
    fn kepiting_berjalan_zigzag_mendekat() {
        let mut app = test_app();
        run(&mut app, 3);
        app.world_mut().spawn((
            Sprite::from_image(Handle::<Image>::default()),
            Transform::from_xyz(90.0, 0.0, 3.1),
            Enemy { kind: Kind::Crab, hp: 9999.0, speed: 42.0, dmg: 0.0, radius: 7.0, xp: 3, flash: 0.0, hit_cd: 0.0, phase: 1.0 },
            GameEntity,
        ));
        run(&mut app, 60);
        let mut q = app.world_mut().query::<(&Enemy, &Transform)>();
        let (_, tf) = q.iter(app.world()).find(|(e, _)| e.kind == Kind::Crab).expect("kepiting hilang");
        assert!(tf.translation.x < 90.0, "kepiting tidak mendekat");
        assert!(tf.translation.y.abs() > 0.5, "kepiting jalan lurus, bukan zig-zag");
    }

    #[test]
    fn kemenangan_tidak_tertimpa_naik_level() {
        let mut app = test_app();
        run(&mut app, 3);
        app.world_mut().resource_mut::<Run>().time = BOSS_TIME;
        run(&mut app, 3);
        {
            // Kraken mati di frame yang sama dengan XP cukup untuk naik level
            app.world_mut().resource_mut::<Run>().xp = 9999;
            let mut q = app.world_mut().query::<&mut Enemy>();
            for mut e in q.iter_mut(app.world_mut()) {
                if e.kind == Kind::Kraken {
                    e.hp = 0.0;
                }
            }
        }
        run(&mut app, 3);
        assert_eq!(state(&app), GameState::Victory);
    }

    #[test]
    fn kraken_tidak_hilang_kalau_ditinggal_jauh() {
        let mut app = test_app();
        run(&mut app, 3);
        app.world_mut().resource_mut::<Run>().time = BOSS_TIME;
        run(&mut app, 3);
        {
            let mut q = app.world_mut().query_filtered::<&mut Transform, With<Player>>();
            for mut t in q.iter_mut(app.world_mut()) {
                t.translation.x = 3000.0;
            }
        }
        run(&mut app, 5);
        let mut q = app.world_mut().query::<&Enemy>();
        assert!(q.iter(app.world()).any(|e| e.kind == Kind::Kraken), "Kraken hilang saat ditinggal jauh");
    }

    #[test]
    fn musuh_tidak_menumpuk_di_satu_titik() {
        let mut app = test_app();
        run(&mut app, 3);
        for _ in 0..12 {
            app.world_mut().spawn((
                Sprite::from_image(Handle::<Image>::default()),
                Transform::from_xyz(150.0, 150.0, 3.0),
                Enemy { kind: Kind::Jelly, hp: 9999.0, speed: 0.0, dmg: 0.0, radius: 6.0, xp: 1, flash: 0.0, hit_cd: 0.0, phase: 0.0 },
                GameEntity,
            ));
        }
        run(&mut app, 90);
        let mut q = app.world_mut().query::<(&Enemy, &Transform)>();
        let pts: Vec<Vec2> = q
            .iter(app.world())
            .filter(|(e, _)| e.hp > 9000.0)
            .map(|(_, t)| t.translation.truncate())
            .collect();
        assert_eq!(pts.len(), 12);
        let mut min = f32::MAX;
        for i in 0..pts.len() {
            for j in (i + 1)..pts.len() {
                min = min.min(pts[i].distance(pts[j]));
            }
        }
        assert!(min > 6.0, "musuh masih menumpuk, jarak terdekat {min}");
    }

    #[test]
    fn jeda_menghentikan_waktu_lalu_lanjut() {
        let mut app = test_app();
        run(&mut app, 10);
        app.world_mut().resource_mut::<Press>().0 = Some(KeyCode::Escape);
        run(&mut app, 3);
        assert_eq!(state(&app), GameState::Paused);
        assert_eq!(count::<PauseUi>(&mut app), 1);
        let t0 = app.world().resource::<Run>().time;
        run(&mut app, 60);
        assert_eq!(app.world().resource::<Run>().time, t0, "waktu masih jalan saat jeda");
        app.world_mut().resource_mut::<Press>().0 = Some(KeyCode::Escape);
        run(&mut app, 3);
        assert_eq!(state(&app), GameState::Playing);
        assert_eq!(count::<PauseUi>(&mut app), 0);
    }

    #[test]
    fn hati_memulihkan_nyawa() {
        let mut app = test_app();
        run(&mut app, 3);
        {
            let mut q = app.world_mut().query::<&mut Player>();
            for mut p in q.iter_mut(app.world_mut()) {
                p.hp = 50.0;
            }
        }
        app.world_mut().spawn((
            Sprite::from_image(Handle::<Image>::default()),
            Transform::from_xyz(0.0, 0.0, 1.0),
            Gem { xp: 0, heal: 18.0, pulled: false },
            GameEntity,
        ));
        run(&mut app, 3);
        let mut q = app.world_mut().query::<&Player>();
        let hp = q.iter(app.world()).next().map(|p| p.hp).unwrap_or(0.0);
        assert!((hp - 68.0).abs() < 0.5, "hati tidak memulihkan nyawa (hp = {hp})");
    }
}

// ------------------------------------------------------------------ simulasi keseimbangan
// Bot main otomatis puluhan kali, hasilnya dirata-rata.
// Jalankan: SIM_N=12 cargo test --lib sim_balans -- --ignored --nocapture
#[cfg(test)]
mod sim {
    use super::*;
    use bevy::{
        asset::AssetPlugin, input::InputPlugin, state::app::StatesPlugin, time::TimeUpdateStrategy,
    };
    use std::time::Duration;

    #[derive(Resource, Default)]
    struct Press(Option<KeyCode>);

    #[derive(Resource)]
    struct Bot {
        last: Vec2,
    }

    fn inject(mut p: ResMut<Press>, mut keys: ResMut<ButtonInput<KeyCode>>) {
        if let Some(k) = p.0.take() {
            keys.release(k);
            keys.press(k);
        }
    }

    /// Bot menghindar: pilih arah dengan bahaya terkecil, sedikit tertarik ke mutiara.
    fn bot_move(
        mut bot: ResMut<Bot>,
        mut joy: ResMut<Joystick>,
        player: Query<&Transform, (With<Player>, Without<Enemy>, Without<Gem>)>,
        enemies: Query<(&Transform, &Enemy), (Without<Player>, Without<Gem>)>,
        gems: Query<&Transform, (With<Gem>, Without<Player>, Without<Enemy>)>,
    ) {
        let Ok(p) = player.single() else { return };
        let pp = p.translation.truncate();
        let near_gem = gems
            .iter()
            .map(|t| t.translation.truncate())
            .filter(|g| g.distance(pp) < 260.0)
            .min_by(|a, b| a.distance_squared(pp).total_cmp(&b.distance_squared(pp)));
        let mut best = (f32::MAX, Vec2::ZERO);
        for i in 0..17 {
            let dir = if i == 16 { Vec2::ZERO } else { Vec2::from_angle(i as f32 * TAU / 16.0) };
            let pos = pp + dir * 26.0;
            let mut cost = 0.15 * (1.0 - dir.dot(bot.last)).max(0.0);
            for (t, e) in &enemies {
                let d = t.translation.truncate().distance(pos) - e.radius - 6.0;
                if d < 60.0 {
                    let k = 1.0 - d.max(0.0) / 60.0;
                    cost += e.dmg / 10.0 * k * k;
                }
            }
            if let Some(g) = near_gem {
                cost -= 1.2 * (1.0 - (g.distance(pos) / 260.0).min(1.0));
            }
            if cost < best.0 {
                best = (cost, dir);
            }
        }
        bot.last = best.1;
        joy.dir = best.1;
    }

    fn pick(smart: bool, choices: &[Upgrade], rng: &mut Rng) -> usize {
        if !smart {
            return rng.below(choices.len());
        }
        const PRIO: [Upgrade; 13] = [
            Upgrade::Cannon,
            Upgrade::Bolt,
            Upgrade::Sword,
            Upgrade::Meteor,
            Upgrade::Nova,
            Upgrade::Frost,
            Upgrade::Mine,
            Upgrade::Harpoon,
            Upgrade::Whirl,
            Upgrade::Anchor,
            Upgrade::Hull,
            Upgrade::Sail,
            Upgrade::Net,
        ];
        (0..choices.len())
            .min_by_key(|i| PRIO.iter().position(|u| *u == choices[*i]).unwrap_or(99))
            .unwrap_or(0)
    }

    struct Report {
        win: bool,
        time: f32,
        level: u32,
        kills: u32,
        marks: [u32; 4], // level di menit 1, 2, 3, 4
        peak: usize,
        hp_min_late: f32,
    }

    fn run_one(seed: u64, smart: bool) -> Report {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin, StatesPlugin))
            .init_asset::<Image>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(16)))
            .init_resource::<Press>()
            .insert_resource(Bot { last: Vec2::ZERO });
        add_game(&mut app);
        app.insert_resource(Rng(seed | 1));
        app.add_systems(
            Update,
            (
                inject.before(levelup_input),
                bot_move.after(input_system).before(move_player).run_if(in_state(GameState::Playing)),
            ),
        );
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let mut prng = Rng(seed.wrapping_mul(6364136223846793005) | 1);
        let mut rep = Report { win: false, time: 0.0, level: 1, kills: 0, marks: [0; 4], peak: 0, hp_min_late: 999.0 };

        for _ in 0..(340 * 60) {
            let st = *app.world().resource::<State<GameState>>().get();
            if st == GameState::LevelUp {
                let ch = app.world().resource::<Run>().choices.clone();
                if !ch.is_empty() {
                    let i = pick(smart, &ch, &mut prng);
                    app.world_mut().resource_mut::<Press>().0 =
                        Some([KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3][i]);
                }
            }
            app.update();

            let hp = {
                let mut q = app.world_mut().query::<&Player>();
                q.iter(app.world()).next().map(|p| p.hp).unwrap_or(0.0)
            };
            let (alive_enemies, kraken) = {
                let mut q = app.world_mut().query::<&Enemy>();
                let mut n = 0;
                let mut k = false;
                for e in q.iter(app.world()) {
                    n += 1;
                    k |= e.kind == Kind::Kraken;
                }
                (n, k)
            };
            let run = app.world().resource::<Run>();
            rep.peak = rep.peak.max(alive_enemies);
            rep.time = run.time;
            rep.level = run.level;
            rep.kills = run.kills;
            for (i, m) in [60.0, 120.0, 180.0, 240.0].iter().enumerate() {
                if run.time >= *m && rep.marks[i] == 0 {
                    rep.marks[i] = run.level;
                }
            }
            if run.time > 150.0 {
                rep.hp_min_late = rep.hp_min_late.min(hp);
            }
            if hp <= 0.0 {
                break;
            }
            if run.boss_spawned && !kraken {
                rep.win = true;
                break;
            }
        }
        rep
    }

    #[test]
    #[ignore]
    fn sim_balans() {
        let n: u64 = std::env::var("SIM_N").ok().and_then(|v| v.parse().ok()).unwrap_or(12);
        for smart in [false, true] {
            let mut wins = 0;
            let (mut t, mut lv, mut kl, mut pk) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            let mut m = [0.0f32; 4];
            let mut times = Vec::new();
            for s in 0..n {
                let r = run_one(1000 + s * 7919, smart);
                println!(
                    "  {} seed {:>2}: {} waktu {:>5.1}s  lv {:>2}  kill {:>4}  lv@1-4m {:?}  puncak musuh {}  hp-min {:.0}",
                    if smart { "pintar" } else { "acak  " },
                    s,
                    if r.win { "MENANG" } else { "kalah " },
                    r.time,
                    r.level,
                    r.kills,
                    r.marks,
                    r.peak,
                    if r.hp_min_late > 900.0 { 0.0 } else { r.hp_min_late },
                );
                wins += r.win as u32;
                t += r.time;
                lv += r.level as f32;
                kl += r.kills as f32;
                pk += r.peak as f32;
                for i in 0..4 {
                    m[i] += r.marks[i] as f32;
                }
                times.push(r.time);
            }
            times.sort_by(|a, b| a.total_cmp(b));
            let nf = n as f32;
            println!(
                "RINGKAS {}: menang {}/{}  waktu rata2 {:.0}s (median {:.0}s)  level rata2 {:.1}  kill {:.0}  puncak musuh {:.0}  level per menit {:.1}/{:.1}/{:.1}/{:.1}",
                if smart { "pintar" } else { "acak" },
                wins,
                n,
                t / nf,
                times[times.len() / 2],
                lv / nf,
                kl / nf,
                pk / nf,
                m[0] / nf,
                m[1] / nf,
                m[2] / nf,
                m[3] / nf
            );
        }
    }
}
