pub use std::cell::RefCell;
use std::collections::HashMap;
pub use std::rc::Rc;
use std::sync::{LazyLock, RwLock};

use weft_sdk::noise::*;
use weft_sdk::*;

use crate::blocks::*;

pub static TREES: Component<f32> = Component::named("trees");
pub static GRASS_COVER: Component<f32> = Component::named("grass");
pub static TALL_GRASS_COVER: Component<f32> = Component::named("tall_grass");
pub static BOULDER_COVER: Component<f32> = Component::named("boulder");
pub static RASPBERRY_COVER: Component<f32> = Component::named("raspberry");
pub static SNOWBERRY_COVER: Component<f32> = Component::named("snowberry");
pub static BUSH_COVER: Component<f32> = Component::named("bush");
pub static FUNGI_COVER: Component<f32> = Component::named("fungi");
pub static FLOWER_COVER: Component<f32> = Component::named("flower");
pub static FERN_COVER: Component<f32> = Component::named("fern");
pub static BLUEGRASS_COVER: Component<f32> = Component::named("bluegrass");
pub static SHORT_GRASS_COVER: Component<f32> = Component::named("short_grass");
pub static CLOVER_COVER: Component<f32> = Component::named("clover");
pub static COARSE_DIRT_COVER: Component<f32> = Component::named("coarse_dirt");
pub static DRYGRASS_COVER: Component<f32> = Component::named("drygrass");
pub static SHORT_DRYGRASS_COVER: Component<f32> = Component::named("short_drygrass");
pub static GLOBULAR_CACTI_COVER: Component<f32> = Component::named("globular_cacti_cover");
pub static COLUMNAR_CACTI_COVER: Component<f32> = Component::named("columnar_cacti_cover");
pub static DRY_FERN_COVER: Component<f32> = Component::named("dry_fern");
/// Flowers a biome grows, picked evenly (`"base:dandelion base:rose"` where unset).
pub static FLOWERS: Component<BlockList> = Component::named("flowers");

pub static FROZEN: Tag = Tag::named("frozen");
pub static DRY: Tag = Tag::named("dry");
pub static AIR_LIKE: Tag = Tag::named("air_like");

pub static PLANT_SOIL: Tag = Tag::named("plant_soil");
pub static CACTUS_SOIL: Tag = Tag::named("cactus_soil");
pub static SUGAR_CANE_SOIL: Tag = Tag::named("sugar_cane_soil");
pub static GENERAL_SOIL: Tag = Tag::named("general_soil");

// Tree decorations
static MUSHROOMS: [&Block; 3] = [&PORCINI_MUSHROOM, &CHANTERELLE_MUSHROOM, &TOADSTOOL_MUSHROOM];

// Trees
weft_sdk::abi::data! {
    pub struct TreeKind {
        pub log: String,
        pub leaves: String,
        pub hollow_log: String,
        pub wood: String,
        pub shape: String,
    }
}
/// What a biome grows: tree kind names with weights.
pub static TREE_KINDS: Component<String> = Component::named("tree_kinds");
pub static TREE_KINDS_RECORD: Component<TreeKind> = Component::named("base:tree_kinds_record");

impl TreeKind {
    /// Creates a new TreeKind, where every block uses the same block type.
    pub fn kind(namespace: &str, block_kind: &str) -> TreeKind {
        TreeKind {
            log: format!("{namespace}:{block_kind}_log").to_string(),
            leaves: format!("{namespace}:{block_kind}_leaves").to_string(),
            hollow_log: format!("{namespace}:{block_kind}_log_hollow").to_string(),
            wood: format!("{namespace}:{block_kind}_wood").to_string(),
            shape: "".to_string(),
        }
    }

    /// Creates a new TreeKind object.
    pub fn new(log: &str, leaves: &str, hollow_log: &str, wood: &str) -> TreeKind {
        TreeKind {
            log: log.to_string(),
            leaves: leaves.to_string(),
            hollow_log: hollow_log.to_string(),
            wood: wood.to_string(),
            shape: "".to_string(),
        }
    }

    /// Creates a new TreeKind object, designed to be used inside of loops, for example.
    pub fn generated(log: String, leaves: String, hollow_log: String, wood: String) -> TreeKind {
        TreeKind { log: log, leaves: leaves, hollow_log: hollow_log, wood: wood, shape: "".to_string() }
    }

    /// Creates a new TreeKind object, designed to be used inside of loops, for example.
    pub fn shape(mut self, shape: &str) -> TreeKind {
        self.shape = shape.to_string();
        self
    }

    /// Gets a random tree kind from a string. To be used during worldgen.
    pub fn pick_worldgen(p: &mut Plan, kinds: String) -> Option<TreeKind> {
        if kinds.is_empty() {
            return None;
        }

        let choices: Vec<(&str, u32)> = kinds
            .split(' ')
            .filter_map(|entry| {
                let (id, weight) = match entry.split_once(';') {
                    Some((id, weight)) => (id.trim(), weight.trim().parse::<u32>().ok()?),
                    None => (entry.trim(), 1),
                };

                (!id.is_empty() && weight > 0).then_some((id, weight))
            })
            .collect();

        let total_weight: u32 = choices.iter().map(|(_, weight)| weight).sum();
        if total_weight == 0 {
            return None;
        }

        let mut pick = (p.random() as u32) % total_weight;
        let selected_id = choices
            .iter()
            .find_map(|(id, weight)| {
                if pick < *weight {
                    Some(*id)
                } else {
                    pick -= *weight;
                    None
                }
            })
            .unwrap();

        let record = Record::lookup(&format!("worldgen_tree:{selected_id}"))
            .or_else(|| Record::lookup("worldgen_tree:base:oak"))
            .unwrap();

        TREE_KINDS_RECORD.on_record(record)
    }
}

pub struct TreePlaceData<'a> {
    pub pos: (i32, i32, i32),
    pub rng: Rng,
    pub place: Box<dyn FnMut(i32, i32, i32, u32, bool) + 'a>,
    pub ground: Box<dyn FnMut(i32, i32) -> i32 + 'a>,
}
impl<'a> TreePlaceData<'a> {
    pub fn new(plan: &'a mut Plan) -> TreePlaceData<'a> {
        let s = Rc::new(RefCell::new(plan));
        let BlockPos { x, y, z } = s.borrow().pos();
        let rng = Rng(s.borrow_mut().random());
        let s_place = Rc::clone(&s);
        let place = Box::new(move |x: i32, y: i32, z: i32, state: u32, force: bool| {
            let mut s = s_place.borrow_mut();
            if force {
                s.set([x, y, z], state);
            } else {
                s.put([x, y, z], state);
            }
        });
        let ground = Box::new(move |x: i32, z: i32| -> i32 { s.borrow().ground(x, z).height });
        TreePlaceData { pos: (x, y, z), rng, place, ground }
    }
}
pub type TreePlace = fn(&mut TreePlaceData, kind: &str);
static TREE_DB: LazyLock<RwLock<HashMap<String, (String, TreePlace)>>> = LazyLock::new(|| RwLock::new(HashMap::new()));
pub fn register_tree(name: String, kind: String, place: TreePlace) {
    TREE_DB
        .write()
        .expect("tree registry poisoned")
        .insert(name, (kind, place));
}
pub fn get_tree(name: &str) -> Option<(String, TreePlace)> {
    TREE_DB
        .read()
        .ok()?
        .get(name)
        .map(|(kind, place)| (kind.clone(), *place))
}

//////////////////////////////////////////////////////////////////////////////////////////////////
//////////////////////////////////////////////////////////////////////////////////////////////////
//////////////////////////////////////////////////////////////////////////////////////////////////
// PLACE TREES
struct TreeSkeleton {
    height: i32,
    top: Option<(i32, i32, i32)>,
    bottom: (i32, i32, i32),
    branch_tips: Vec<(i32, i32, i32)>,
}

// TODO
// struct TreeAge {
//     trunk_height: &mut dyn FnMut(&mut Rng) -> u16,
//     allow_branching: bool,
//     thin_trunk: bool,
// }
// impl TreeAge {
//     const YOUNG = Config {
//         trunk_height: |rng| 4u16 + (rng.next() as u16) % 2u16,
//         allow_branching: false,
//         thin_trunk: true,
//     };
//     const MATURE = Config {
//         trunk_height: |rng| 6u16 + (rng.next() as u16) % 3u16,
//         allow_branching: false,
//         thin_trunk: false,
//     };
//     const OLD = Config {
//         trunk_height: |rng| 6u16 + (rng.next() as u16) % 3u16,
//         allow_branching: true,
//         thin_trunk: false,
//     };
//     const ALL = [&YOUNG, &MATURE, &OLD];
// }

const DIRECTIONS: [(i32, i32, &str); 4] = [(1, 0, "east"), (-1, 0, "west"), (0, 1, "south"), (0, -1, "north")];

fn random_direction(rng: &mut Rng) -> (i32, i32, &str) {
    DIRECTIONS[rng.next() as usize % 4usize]
}
fn place_roots(d: &mut TreePlaceData, log_block: &Block, wood_block: &Block) {
    let (x, y, z) = d.pos;
    let mut grow_root = |dx: i32, dz: i32, tall: bool| {
        let wood = wood_block.with(&[(
            "facing",
            match (dx, dz) {
                (1, 0) => "east",
                (-1, 0) => "west",
                (0, 1) => "south",
                (0, -1) => "north",
                _ => return,
            },
        )]);
        let x = x + dx;
        let z = z + dz;
        if tall {
            (d.place)(x, y + 1, z, wood, true);
        }
        (d.place)(x, y, z, wood, true);
        (d.place)(x, y - 1, z, log_block.id(), true);
    };
    let root_positions = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut root_count = 0;
    for dpos in root_positions {
        if d.rng.float() < 0.666 {
            grow_root(dpos.0, dpos.1, d.rng.float() < 0.5);
            root_count += 1;
        }
    }
    if root_count == 0 {
        let root_pos = root_positions[d.rng.next() as usize % root_positions.len()];
        grow_root(root_pos.0, root_pos.1, d.rng.float() < 0.5);
    }
    (d.place)(x, y - 1, z, log_block.id(), true);
    (d.place)(x, y - 2, z, DIRT.id(), true);
}
/// ts stops working when angle > 45
struct TrunkLean {
    /// DEGREES
    angle: f32,
    direction: (i32, i32),
}
impl TrunkLean {
    fn no_lurch() -> Self {
        Self { angle: 0.0, direction: (0, 0) }
    }
    fn random(rng: &mut Rng, max_angle: f32) -> Self {
        let angle = rng.float() * max_angle;
        let dir = random_direction(rng);
        let direction = (dir.0, dir.1);
        Self { angle, direction }
    }
    fn offset_at(&self, dy: i32) -> (f32, f32) {
        let (dx, dz) = self.direction;
        let len = ((dx * dx + dz * dz) as f32).sqrt();
        if len == 0.0 || self.angle == 0.0 {
            return (0.0, 0.0);
        }
        let horiz = dy as f32 * self.angle.to_radians().tan();
        (horiz * dx as f32 / len, horiz * dz as f32 / len)
    }
}
fn place_trunk(
    d: &mut TreePlaceData,
    height: u16,
    log_block: &Block,
    wood_block: &Block,
    allow_branches: bool,
    allow_roots: bool,
    lean: TrunkLean,
) -> TreeSkeleton {
    let (x, y, z) = d.pos;
    let top = y + height as i32;
    let log = log_block.id();
    let mut branch_tips: Vec<(i32, i32, i32)> = Vec::new();
    for dy in 0..(height as i32) {
        let y = y + dy;
        let offset = lean.offset_at(dy);
        let x = x + offset.0 as i32;
        let z = z + offset.1 as i32;
        (d.place)(x, y, z, log, true);
        if !allow_branches {
            continue;
        }
        let left = top - y;
        if left < 5 && left > 1 && (d.rng.next() % (left as u64 + 8u64)) <= 2 {
            let roll = d.rng.float();
            if roll < 0.25 {
                (d.place)(x + 1, y, z, log_block.with(&[("axis", "x")]), true);
                (d.place)(x + 2, y, z, log_block.with(&[("axis", "x")]), true);
                branch_tips.push((x + 2, y, z));
            } else if roll < 0.5 {
                (d.place)(x - 1, y, z, log_block.with(&[("axis", "x")]), true);
                (d.place)(x - 2, y, z, log_block.with(&[("axis", "x")]), true);
                branch_tips.push((x - 2, y, z));
            } else if roll < 0.75 {
                (d.place)(x, y, z + 1, log_block.with(&[("axis", "z")]), true);
                (d.place)(x, y, z + 2, log_block.with(&[("axis", "z")]), true);
                branch_tips.push((x, y, z + 2));
            } else {
                (d.place)(x, y, z - 1, log_block.with(&[("axis", "z")]), true);
                (d.place)(x, y, z - 2, log_block.with(&[("axis", "z")]), true);
                branch_tips.push((x, y, z - 2));
            }
        }
    }
    if allow_roots {
        place_roots(d, log_block, wood_block);
    }

    let offset = lean.offset_at(height as i32 - 1);
    TreeSkeleton { height: top - y, top: Some((x + offset.0 as i32, top, z + offset.1 as i32)), bottom: (x, y, z), branch_tips }
}
fn place_cone_foliage(d: &mut TreePlaceData, height: u16, leaves: u32) {
    let (x, y, z) = d.pos;
    for dy in 2..=(height as i32) + 1 {
        let y = y + dy;
        let r = if dy == (height as i32) + 1 { 0 } else { 1 + (((height as i32) + 1 - dy) % 3).min(2) };
        for dz in -r..=r {
            for dx in -r..=r {
                if dx * dx + dz * dz <= r * r + 1 {
                    (d.place)(x + dx, y, z + dz, leaves, false);
                }
            }
        }
    }
}
fn place_foliage(skeleton: &TreeSkeleton, d: &mut TreePlaceData, _height: u16, leaves: u32, branch_leaves_base: (f32, f32)) {
    fn leaf_kept(rx: f32, ry: f32, rz: f32, dx: i32, dy: i32, dz: i32, wx: i32, wy: i32, wz: i32, salt: u64) -> bool {
        let q = (dx as f32 / rx).powi(2) + (dy as f32 / ry).powi(2) + (dz as f32 / rz).powi(2);
        if q > 1.0 {
            return false;
        }
        let d = q.sqrt();
        let shell = 1.0 / rx.min(ry).min(rz).max(1.0);
        let core = (1.0 - shell).max(0.0);
        if d <= core {
            return true;
        }
        let t = ((d - core) / (1.0 - core).max(0.001)).clamp(0.0, 1.0);
        let keep = 0.95 - 0.55 * t;
        let fine = unit(hash(salt, wx as i64, wy as i64, wz as i64)) as f32;
        let coarse = unit(hash(salt ^ 0xBEEF, (wx / 2) as i64, (wy / 2) as i64, (wz / 2) as i64)) as f32;
        fine < keep || coarse < 0.20
    }
    for (x, y, z) in &skeleton.branch_tips {
        let salt = hash(0x1EAF, *x as i64, *y as i64, *z as i64);
        let rx = branch_leaves_base.0 + d.rng.float();
        let ry = rx * branch_leaves_base.1;
        let rz = rx;
        for (dx, dy, dz) in super::util::sphere(rx) {
            let bx = x + dx;
            let by = y + dy;
            let bz = z + dz;
            if leaf_kept(rx, ry, rz, dx, dy, dz, bx, by, bz, salt) {
                (d.place)(bx, by, bz, leaves, false);
            }
        }
    }
    let Some((x, y, z)) = skeleton.top else { return };
    let salt = hash(0x1EAF, x as i64, y as i64, z as i64);
    let rx = skeleton.height as f32 * 0.66 + d.rng.float() - 0.5;
    let ry = rx * 0.75;
    let rz = rx;
    for (dx, dy, dz) in super::util::sphere(rx) {
        let bx = x + dx;
        let by = y + dy;
        let bz = z + dz;
        if leaf_kept(rx, ry, rz, dx, dy, dz, bx, by, bz, salt) {
            (d.place)(bx, by, bz, leaves, false);
        }
    }
}
fn moss_on_side(side: Dir) -> u32 {
    let props: Vec<(&str, &str)> = Dir::ALL
        .iter()
        .map(|&d| (d.name(), if d == side { "true" } else { "false" }))
        .collect();
    MOSS.with(&props)
}
/// Doesnt work with leaned trunks
fn decorate_trunk(skeleton: &TreeSkeleton, d: &mut TreePlaceData) {
    let mossy = d.rng.float() < 0.25;
    let Some((_, y, _)) = skeleton.top else { return };
    for y in skeleton.bottom.1..y {
        if d.rng.float() >= 0.5 {
            continue;
        }
        if mossy {
            let bz = skeleton.bottom.2 - 1;
            let state = moss_on_side(Dir::South);
            if state != u32::MAX {
                (d.place)(skeleton.bottom.0, y, bz, state, false);
            }
            continue;
        }
        if d.rng.float() >= 0.1 {
            continue;
        }
        let (dx, dz, facing) = random_direction(&mut d.rng);
        let bx = skeleton.bottom.0 + dx;
        let bz = skeleton.bottom.2 + dz;
        let state = DRYADS_SADDLE_MUSHROOM.with(&[("facing", facing)]);
        (d.place)(bx, y, bz, state, false);
    }
}
fn gentle(d: &mut TreePlaceData, r: i32, max_range: i32) -> bool {
    let (x, _, z) = d.pos;
    let mut lo = i32::MAX;
    let mut hi = i32::MIN;
    for dz in -r..=r {
        for dx in -r..=r {
            let h = (d.ground)(x + dx, z + dz);
            if h == i32::MIN {
                return false;
            }
            lo = lo.min(h);
            hi = hi.max(h);
        }
    }
    hi - lo <= max_range
}
fn check_stump(data: &mut TreePlaceData, log_length: u16) -> bool {
    data.rng.float() < 0.1 && gentle(data, log_length as i32 + 3, 3)
}
fn calculate_mean_height_diff(d: &mut TreePlaceData, direction: (i32, i32), log_length: u16) -> (i32, i32) {
    let mut heights = Vec::new();
    for i in 3..(log_length + 3) {
        let log_x = d.pos.0 + direction.0 * (i as i32);
        let log_z = d.pos.2 + direction.1 * (i as i32);
        heights.push((d.ground)(log_x, log_z));
    }
    let mut diffs = Vec::new();
    let mut last: Option<i32> = None;
    for &height in &heights {
        if let Some(previous) = last {
            diffs.push((height - previous).abs());
        }
        last = Some(height);
    }
    (diffs.iter().sum::<i32>() / diffs.len() as i32, *heights.iter().max().unwrap())
}
fn place_log(d: &mut TreePlaceData, log_block: &Block, length: u16) {
    let (dir_index, y) = {
        let mut result = [(0, 0, 0); DIRECTIONS.len()];
        for (i, dir) in DIRECTIONS.iter().enumerate() {
            let (mean, max_y) = calculate_mean_height_diff(d, (dir.0, dir.1), length);
            result[i] = (i, mean, max_y)
        }
        result.sort_by(|a, b| a.1.cmp(&b.1));
        (result[0].0, result[0].2 + 1)
    };
    let direction = DIRECTIONS[dir_index];
    let block = log_block.with(&[(
        "axis",
        match direction.2 {
            "east" | "west" => "x",
            _ => "z",
        },
    )]);
    for i in 3..(length + 3) {
        let dx = direction.0 * i as i32;
        let dz = direction.1 * i as i32;
        let x = d.pos.0 + dx;
        let z = d.pos.2 + dz;
        (d.place)(x, y, z, block, false);
        let roll = d.rng.float();
        let deco = if roll < 0.15 {
            MUSHROOMS[d.rng.next() as usize % MUSHROOMS.len()].id()
        } else if roll < 0.25 {
            moss_on_side(Dir::Down)
        } else {
            0
        };
        if deco != 0 {
            (d.place)(x, y + 1, z, deco, false);
        } else if roll < 0.35 {
            let mut facing = "east";
            let x = x + if dx == 0 {
                let mut d = d.rng.next() as i32 % 2;
                if d == 0 {
                    d = -1
                }
                facing = if d < 0 { "east" } else { "west" };
                d
            } else {
                0
            };
            let z = z + if dz == 0 {
                let mut d = d.rng.next() as i32 % 2;
                if d == 0 {
                    d = -1
                }
                facing = if d < 0 { "north" } else { "south" };
                d
            } else {
                0
            };
            let block = DRYADS_SADDLE_MUSHROOM.with(&[("facing", facing)]);
            (d.place)(x, y, z, block, false);
        }
    }
}
fn place_stump(d: &mut TreePlaceData, log_block: &Block, hollow_log_block: &Block, wood_block: &Block, log_length: u16, allow_roots: bool) {
    if allow_roots {
        place_roots(d, log_block, wood_block);
    }
    let (x, y, z) = d.pos;
    (d.place)(x, y, z, log_block.id(), true);
    (d.place)(x, y + 1, z, log_block.id(), true);
    if d.rng.float() > 0.5 {
        (d.place)(x, y + 2, z, log_block.id(), true);
    }
    let log = if d.rng.float() > 0.5 { log_block } else { hollow_log_block };
    place_log(d, log, log_length);
}

fn place_tree_impl(data: &mut TreePlaceData, allow_stump: bool, kind: TreeKind) {
    let TreeKind { log: log_name, leaves: leaves_name, hollow_log: hollow_name, wood: wood_name, shape } = kind;
    let log = Block::generated(log_name);
    let hollow_log = Block::generated(hollow_name);
    let wood = Block::generated(wood_name);
    let leaves = Block::generated(leaves_name);

    static ALLOW_ROOTS: bool = true;

    let tall = matches!(shape.as_str(), "cone" | "palm" | "acacia");
    let height = 6u16 + (data.rng.next() as u16) % if tall { 4u16 } else { 3u16 };
    // Palms and acacias have no hollow log, so they never grow a fallen stump.
    let stumpable = !matches!(shape.as_str(), "palm" | "acacia");
    if allow_stump && stumpable && check_stump(data, height) {
        place_stump(data, &log, &hollow_log, &wood, height, ALLOW_ROOTS);
        return;
    }

    match shape.as_str() {
        "cone" => {
            place_trunk(data, height, &log, &wood, false, false, TrunkLean::no_lurch());
            place_cone_foliage(data, height, leaves.id());
        }
        "palm" => {
            let lean = TrunkLean::random(&mut data.rng, 30.0);
            let skeleton = place_trunk(data, height, &log, &wood, false, false, lean);
            place_palm_foliage(data, &skeleton, leaves.id());
            place_palm_coconuts(data, &skeleton);
        }
        "acacia" => {
            let skeleton = place_trunk_branchy(data, height, &log, &wood, true);
            place_foliage(&skeleton, data, height, leaves.id(), (4.0, 0.4));
        }
        _ => {
            let skeleton = place_trunk(data, height, &log, &wood, true, ALLOW_ROOTS, TrunkLean::no_lurch());
            place_foliage(&skeleton, data, height, leaves.id(), (2.0, 0.75));
            decorate_trunk(&skeleton, data);
        }
    }
}

fn place_palm_foliage(d: &mut TreePlaceData, skeleton: &TreeSkeleton, leaves: u32) {
    const FRONDS: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
    let Some((x, mut y, z)) = skeleton.top else { return };
    y -= 1;
    (d.place)(x, y + 1, z, leaves, false);
    (d.place)(x, y + 2, z, leaves, false);
    for (dx, dz) in FRONDS {
        let len = 3 + (d.rng.next() % 2) as i32;
        for i in 1..=len {
            let px = x + dx * i;
            let pz = z + dz * i;
            let py = if i >= len - 1 { y } else { y + 1 };
            (d.place)(px, py, pz, leaves, false);
            if i > 1 && i < len {
                (d.place)(px, py + 1, pz, leaves, false);
            }
        }
    }
}
fn place_palm_coconuts(d: &mut TreePlaceData, skeleton: &TreeSkeleton) {
    let Some((x, mut y, z)) = skeleton.top else { return };
    y -= 1;
    for (dx, dz, dir) in DIRECTIONS {
        if d.rng.float() >= 0.333 { continue }
        (d.place)(x + dx, y, z + dz, COCONUT.with(&[("facing", dir)]), false);
    }
}
fn place_trunk_branchy(d: &mut TreePlaceData, height: u16, log_block: &Block, wood_block: &Block, allow_roots: bool) -> TreeSkeleton {
    let (x, y, z) = d.pos;
    let log = log_block.id();
    let mut branch_tips: Vec<(i32, i32, i32)> = Vec::new();
    let (mut dx, mut dz) = (0, 0);
    let place_branch = |d: &mut TreePlaceData, branch_tips: &mut Vec<(i32, i32, i32)>, x: i32, y: i32, z: i32, length: i32| {
        let (dx, dz, _) = random_direction(&mut d.rng);
        for dy in 0..length {
            (d.place)(x + dx * dy, y + dy, z + dz * dy, log, true);
        }
        branch_tips.push((x + dx * length, y + length, z + dz * length));
    };
    let mut moved = false;
    for dy in 0..(height as i32 - 3) {
        let (bx, by, bz) = (x + dx, y + dy, z + dz);
        (d.place)(bx, by, bz, log, true);
        if dy >= height as i32 / 3 {
            if d.rng.float() < 0.3 {
                place_branch(d, &mut branch_tips, bx, by, bz, height as i32 - dy - 1);
            } else if !moved && d.rng.float() < 0.2 {
                let mv = random_direction(&mut d.rng);
                dx += mv.0;
                dz += mv.1;
                moved = true;
            }
        }
    }
    place_branch(d, &mut branch_tips, x, y + height as i32 - 3, z, 3);
    if allow_roots {
        place_roots(d, log_block, wood_block);
    }
    TreeSkeleton { height: height as i32, top: None, bottom: d.pos, branch_tips }
}

pub fn place_tree(data: &mut TreePlaceData, kind: TreeKind) {
    place_tree_impl(data, true, kind)
}

pub fn add_tree(r: &mut Registry, name: &str, tree: TreeKind) {
    r.record(Record::generated(format!("worldgen_tree:{name}")))
        .set(&TREE_KINDS_RECORD, tree);
    //register_tree(name.to_owned(), kind.to_owned(), place_tree);
}

/// Places a tree into a live world (saplings). Checks for room first.
pub fn grow_tree(w: World, p: [i32; 3], sapling: &Block, tree_kind: TreeKind) {
    grow_plant(w, p, sapling, |data| place_tree_impl(data, false, tree_kind));
}

/// Places a bush into a live world (saplings). Checks for room first.
pub fn grow_bush(w: World, p: [i32; 3], sapling: &Block, bush_kind: &str, has_berries: bool) {
    grow_plant(w, p, sapling, |data| {
        let leaves = Block::generated(format!("{bush_kind}_leaves"));
        let plain = leaves.id();
        let berried = if has_berries { leaves.with(&[("berried", "true")]) } else { plain };

        bush(data, |rng| if has_berries && rng.float() >= 0.5 { berried } else { plain }, BUSH_STEM.id());
    });
}

pub(super) fn grow_plant(w: World, p: [i32; 3], sapling: &Block, plan: impl FnOnce(&mut TreePlaceData)) {
    let open = |at| {
        w.block_loaded(at).is_some()
            && w.parts(at)
                .into_iter()
                .all(|state| AIR_LIKE.on_block(state) || (at == p && sapling.is(state)))
    };
    if !sapling.is(w.block(p)) || !open(p) {
        return;
    }
    let mut placements = Vec::new();
    plan(&mut TreePlaceData {
        pos: (p[0], p[1], p[2]),
        rng: Rng(w.random()),
        place: Box::new(|x, y, z, state, required| {
            if y >= p[1] {
                placements.push(([x, y, z], state, required));
            }
        }),
        ground: Box::new(|_, _| p[1] - 1),
    });
    if placements
        .iter()
        .any(|&(at, _, required)| required && !open(at))
    {
        return;
    }
    for (at, state, _) in placements {
        if open(at) {
            w.set_block(at, state);
        }
    }
}

pub fn bush(d: &mut TreePlaceData, leaf: impl Fn(&mut Rng) -> u32, stem: u32) {
    let (x, y, z) = d.pos;
    let rng = &mut d.rng;
    let bush_size = {
        let mut result = rng.float() + 0.7;
        if result < 1.0 {
            result = 1.0;
        }
        result
    };
    (d.place)(x, y, z, stem, false);
    let mut place_ball = |mut rng: &mut Rng, ox, oy, oz, size| {
        for (dx, dy, dz) in super::util::sphere(size) {
            (d.place)(ox + dx, oy + dy, oz + dz, leaf(&mut rng), false);
        }
    };
    place_ball(rng, x, y, z, bush_size);
    if bush_size < 1.5 {
        return;
    }
    let dx = x + (rng.float() * 2.0) as i32;
    let dz = z + (rng.float() * 2.0) as i32;
    place_ball(rng, dx, y, dz, bush_size - 0.5);
}
