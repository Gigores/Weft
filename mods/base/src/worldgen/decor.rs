use std::collections::HashMap;

use crate::blocks::*;
use weft_sdk::noise::*;
use weft_sdk::*;

use base_api::biomes::*;
use base_api::consts::*;
use base_api::dimensions::OVERWORLD;
use base_api::tree_kind::*;

const COVER: i32 = 32;
const MARBLE_BAND: i32 = 12;
const LAVA_BASALT: i32 = 16;
const SANDY: (u64, i32, i32) = (0x5A4D, 300, fixed::ONE / 8);

static ROCK: Tag = Tag::named("rock");

#[derive(Clone, Copy)]
struct Layer {
    cut: i32,
    crust: u32,
    sx: i32,
    sz: i32,
    marble: i32,
    outcrop: bool,
    exposed: bool,
}

fn field(seed: u64, salt: u64, x: i32, z: i32, scale: i32) -> i32 {
    fixed::fbm(fixed::seed32(seed, salt), x * 16, z * 16, scale * 16, 2)
}

fn climb(noise: i32) -> i32 {
    (noise - 800).clamp(0, 900) * (COVER + MARBLE_BAND + 8) / 900
}

fn steep(here: i32, a: i32, b: i32) -> bool {
    (here - a).abs() >= 6 || (here - b).abs() >= 6
}

fn uplift(biome: u32) -> bool {
    biome == MOUNTAINS.id() || biome == HIGHLANDS.id() || biome == PEAKS.id() || biome == SNOWY_PEAKS.id()
}

fn snows(biome: u32) -> bool {
    biome == SNOWY.id() || biome == SNOWY_PEAKS.id()
}

fn cut_at(seed: u64, x: i32, z: i32, biome: u32) -> i32 {
    let mut extra = climb(field(seed, fixed::salt::CLIMB, x, z, 2400));
    if uplift(biome) {
        extra = extra.max(climb(field(seed, fixed::salt::RIDGES, x, z, 2200)));
    }
    (field(seed, fixed::salt::WORN, x, z, 640) / 280).clamp(-4, 4) + extra
}

fn layer(seed: u64, x: i32, z: i32, surface: i32, biome: u32) -> Layer {
    let ocean = biome == OCEAN.id() && surface < SEA;
    Layer {
        cut: cut_at(seed, x, z, biome),
        crust: crust(seed, x, z, biome, surface),
        sx: 0,
        sz: 0,
        marble: (MARBLE_BAND
    + (field(seed, 0x4D415242, x, z, 320) - 800)
        .clamp(-800, 900) * 8 / 900)
    .clamp(4, 20),
        outcrop: false,
        exposed: ocean && field(seed, fixed::salt::SEABED, x, z, 700) > 400,
    }
}

fn crust(seed: u64, x: i32, z: i32, biome: u32, surface: i32) -> u32 {
    if biome == OCEAN.id() && surface < SEA {
        BASALT.id()
    } else if !uplift(biome) && !snows(biome) && (biome == DESERT.id() || biome == BEACH.id()) {
        SANDSTONE.id()
    } else if field(seed, SANDY.0, x, z, SANDY.1) > SANDY.2 {
        SANDSTONE.id()
    } else {
        LIMESTONE.id()
    }
}

pub(super) fn blocks_tree(seed: u64, x: i32, z: i32, surface: i32, biome: u32, diag_a: i32, diag_b: i32) -> bool {
    steep(surface, diag_a, diag_b) && cut_at(seed, x, z, biome) >= COVER - 8
}

fn soil(block: u32) -> bool {
    cover(block) || SNOWY_GRASS.is(block) || SNOW.is(block)
}

fn cover(block: u32) -> bool {
    GRASS.is(block) || DIRT.is(block) || COARSE_DIRT.is(block) || SAND.is(block) || GRAVEL.is(block)
}

fn stone_block(block: u32) -> bool {
    ROCK.on_block(block)
}

fn under_soil(surface: i32, mut read: impl FnMut(i32) -> u32) -> i32 {
    let mut y = surface;
    for _ in 0..6 {
        if !soil(read(y)) {
            break;
        }
        y -= 1;
    }
    y
}

fn stone_of(layer: &Layer, y: i32, surface: i32, crust: u32) -> u32 {
    let at = (surface - y) + layer.cut;
    if at >= COVER + layer.marble {
        return GRANITE.id();
    }
    if at >= COVER {
        return MARBLE.id();
    }
    crust
}

fn crust_at(g: &Gen, layer: &Layer, x: i32, z: i32, y: i32, surface: i32, seen: &mut HashMap<(i32, i32), u32>) -> u32 {
    let depth = surface - y;
    let rise = layer.sx.abs().max(layer.sz.abs());
    let along = rise.max(8);
    let (dx, dz) = (depth * layer.sx / along, depth * layer.sz / along);
    if depth <= 0 || depth >= COVER - layer.cut || rise < 4 || (dx == 0 && dz == 0) {
        return layer.crust;
    }
    let key = ((x + dx).div_euclid(4) * 4, (z + dz).div_euclid(4) * 4);
    *seen.entry(key).or_insert_with(|| {
        let col = g.column(key.0, key.1);
        crust(g.seed(), key.0, key.1, col.biome, col.height)
    })
}

fn column_layers(key: (u32, u64, i32, i32), make: impl Fn(usize) -> Layer) -> [Layer; 256] {
    thread_local! {
        static CACHE: std::cell::RefCell<HashMap<(u32, u64, i32, i32), Box<[Layer; 256]>>> = Default::default();
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= 256 {
            cache.clear();
        }
        **cache
            .entry(key)
            .or_insert_with(|| Box::new(std::array::from_fn(make)))
    })
}

pub fn place_strata(g: &mut Gen) {
    let Some(&cols) = g.columns() else { return };
    let BlockPos { x: ox, y: oy, z: oz } = g.origin();
    let max_h = cols.iter().map(|c| c.height).max().unwrap_or(i32::MIN);
    if oy > max_h {
        return;
    }
    let seed = g.seed();
    let lime = LIMESTONE.id();
    let min_h = cols.iter().map(|c| c.height).min().unwrap_or(i32::MIN);
    let deep = oy + 15 <= min_h.saturating_sub(COVER + MARBLE_BAND + 4);
    let base = if deep {
        [Layer { cut: 0, crust: lime, sx: 0, sz: 0, marble: MARBLE_BAND, outcrop: false, exposed: false }; 256]
    } else {
        column_layers((g.dimension(), seed, ox, oz), |i| {
            layer(seed, ox + (i % 16) as i32, oz + (i / 16) as i32, cols[i].height, cols[i].biome)
        })
    };
    let mut host = [0u32; 256];
    let mut plan = [Layer { cut: 0, crust: 0, sx: 0, sz: 0, marble: MARBLE_BAND, outcrop: false, exposed: false }; 256];
    let mut seen = HashMap::new();
    let mut along = [0u32; 4096];
    for z in 0..16usize {
        for x in 0..16usize {
            let col = cols[z * 16 + x];
            let i = z * 16 + x;
            let wx = ox + x as i32;
            let wz = oz + z as i32;
            let mut lay = base[i];
            let height_at = |dx: i32, dz: i32| {
                let lx = x as i32 + dx;
                let lz = z as i32 + dz;
                if (0..16).contains(&lx) && (0..16).contains(&lz) {
                    cols[(lz as usize) * 16 + lx as usize].height
                } else {
                    g.column(wx + dx, wz + dz).height
                }
            };
            if oy < col.height && col.height - (oy + 15) < COVER - lay.cut {
                lay.sx = height_at(16, 0) - height_at(-16, 0);
                lay.sz = height_at(0, 16) - height_at(0, -16);
            }
            if oy <= col.height && oy + 15 > col.height - 4 {
                lay.outcrop = steep(col.height, height_at(3, 3), height_at(-3, -3)) && lay.cut >= COVER - 8;
                if lay.outcrop || lay.exposed {
                    let soil = under_soil(col.height, |y| g.read([wx, y, wz]));
                    host[i] = stone_of(&lay, soil, col.height, lay.crust);
                }
            }
            for y in 0..16usize {
                let wy = oy + y as i32;
                if wy > col.height {
                    break;
                }
                along[(y * 16 + z) * 16 + x] = crust_at(g, &lay, wx, wz, wy, col.height, &mut seen);
            }
            plan[i] = lay;
        }
    }
    let lava = lava_near(g, ox, oy, oz);
    let before = *g.peek();
    let mut blocks = before;
    for z in 0..16usize {
        for x in 0..16usize {
            let col = cols[z * 16 + x];
            if oy > col.height {
                continue;
            }
            let i = z * 16 + x;
            let layer = plan[i];
            for y in 0..16usize {
                let wy = oy + y as i32;
                if wy > col.height {
                    break;
                }
                let b = (y * 16 + z) * 16 + x;
                if blocks[b] == lime {
                    let rock = stone_of(&layer, wy, col.height, along[b]);
                    if rock != lime {
                        blocks[b] = rock;
                    }
                } else if (layer.outcrop || layer.exposed) && wy > col.height - 4 && cover(blocks[b]) {
                    blocks[b] = host[i];
                }
            }
            let top = col.height - oy;
            if snows(col.biome) && col.height >= SEA && (0..16).contains(&top) {
                let b = (top as usize * 16 + z) * 16 + x;
                if stone_block(blocks[b]) {
                    blocks[b] = SNOW.id();
                }
            }
        }
    }
    if !lava.is_empty() {
        basalt_shell(&mut blocks, &lava);
    }
    for (b, (&old, &new)) in before.iter().zip(&blocks).enumerate() {
        if old != new {
            g.set(b % 16, b / 256, b / 16 % 16, new);
        }
    }
}

fn lava_layers(key: (u32, u64, i32, i32, i32), read: impl FnOnce() -> u8) -> u8 {
    thread_local! {
        static CACHE: std::cell::RefCell<HashMap<(u32, u64, i32, i32, i32), u8>> = Default::default();
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() >= 1 << 16 {
            cache.clear();
        }
        *cache.entry(key).or_insert_with(read)
    })
}

fn lava_near(g: &Gen, ox: i32, oy: i32, oz: i32) -> Vec<(i32, i32, i32)> {
    if oy >= 11 + LAVA_BASALT || g.dimension() != OVERWORLD.id() {
        return Vec::new();
    }
    let lava = LAVA.id();
    let terrain = OVERWORLD.generation(g.seed(), abi::stage::UNDERGROUND);
    let (y_lo, y_hi) = (oy - LAVA_BASALT, oy + 15 + LAVA_BASALT);
    let mut cells = Vec::new();
    for band in fixed::div_floor(y_lo, 64).0..=fixed::div_floor(y_hi, 64).0 {
        let h = fixed::hash(fixed::seed32(g.seed(), fixed::salt::LAVA), 0, band, 0);
        if h & 1 == 0 {
            continue;
        }
        let level = band * 64 + 16 + ((h >> 8) % 32) as i32;
        let (bottom, top) = (level - 4, (level - 1).min(10));
        if bottom > top || bottom > y_hi || top < y_lo {
            continue;
        }
        for z in (-LAVA_BASALT..16 + LAVA_BASALT).step_by(4) {
            for x in (-LAVA_BASALT..16 + LAVA_BASALT).step_by(4) {
                let (wx, wz) = (ox + x, oz + z);
                let layers = lava_layers((g.dimension(), g.seed(), level, wx, wz), || {
                    (bottom..=top).fold(0u8, |m, wy| m << 1 | (terrain.read([wx, wy, wz]) == lava) as u8)
                });
                for (k, wy) in (bottom..=top).rev().enumerate() {
                    if layers >> k & 1 != 0 && (y_lo..=y_hi).contains(&wy) {
                        cells.push((x, wy - oy, z));
                    }
                }
            }
        }
    }
    cells
}

fn basalt_shell(blocks: &mut [u32; 4096], lava: &[(i32, i32, i32)]) {
    let r2 = LAVA_BASALT * LAVA_BASALT;
    let basalt = BASALT.id();
    let mut rows = [0u16; 256];
    for &(lx, ly, lz) in lava {
        let (y0, y1) = ((ly - LAVA_BASALT).max(0), (ly + LAVA_BASALT).min(15));
        let (z0, z1) = ((lz - LAVA_BASALT).max(0), (lz + LAVA_BASALT).min(15));
        for z in z0..=z1 {
            for y in y0..=y1 {
                let rest = r2 - (y - ly) * (y - ly) - (z - lz) * (z - lz);
                if rest < 0 {
                    continue;
                }
                let w = rest.isqrt();
                let (lo, hi) = ((lx - w).max(0), (lx + w).min(15));
                if lo > hi {
                    continue;
                }
                rows[(y * 16 + z) as usize] |= ((0xFFFFu32 >> (15 - hi)) & (0xFFFFu32 << lo)) as u16;
            }
        }
    }
    for (r, &row) in rows.iter().enumerate() {
        let mut m = row;
        while m != 0 {
            let b = r * 16 + m.trailing_zeros() as usize;
            m &= m - 1;
            if blocks[b] != basalt && stone_block(blocks[b]) {
                blocks[b] = basalt;
            }
        }
    }
}

pub(super) fn plant_at(seed: u64, surface: BlockPos, biome: u32, ground: u32) -> u32 {
    if surface.y < SEA || FROZEN.on_biome(biome) || !PLANT_SOIL.on_block(ground) {
        return 0;
    }
    let h = hash(seed ^ 0xF10, surface.x as i64, 0, surface.z as i64);
    soil_plant(seed, surface.x, surface.z, biome, h, unit(h))
}

fn soil_plant(seed: u64, x: i32, z: i32, b: u32, h: u64, roll: f64) -> u32 {
    if roll < FLOWER_COVER.on_biome(b).unwrap_or(0.012) as f64 {
        FLOWERS
            .on_biome(b)
            .map_or_else(|| [DANDELION.id(), ROSE.id()][(h >> 32) as usize % 2], |l| l.pick(h >> 32).unwrap_or(0))
    } else if roll < FERN_COVER.on_biome(b).unwrap_or(0.0) as f64 {
        FERN.id()
    } else if roll < CLOVER_COVER.on_biome(b).unwrap_or(0.0) as f64 {
        CLOVER.id()
    } else if roll < BLUEGRASS_COVER.on_biome(b).unwrap_or(0.0) as f64 {
        let wave = fixed::fbm(fixed::seed32(seed, 0x7A11) + 1, x * 16, z * 16, 48 * 16, 3);
        if wave < 0 { BLUEGRASS.id() } else { 0 }
    } else if roll < SHORT_GRASS_COVER.on_biome(b).unwrap_or(0.0) as f64 {
        SHORT_GRASS.id()
    } else if roll < TALL_GRASS_COVER.on_biome(b).unwrap_or(0.0) as f64 {
        TALL_TALL_GRASS.id()
    } else if roll < GRASS_COVER.on_biome(b).unwrap_or(0.05) as f64 {
        TALL_GRASS.id()
    } else {
        0
    }
}

/// Plants and Clay after the terrain and trees filled the cube.
pub fn decorate(g: &mut Gen) {
    let place_tall_grass = |g: &mut Gen, x, y, z| {
        if y + 1 < 16 && g.get(x, y + 1, z) == 0 {
            g.set(x, y, z, TALL_TALL_GRASS.id());
        } else {
            g.set(x, y, z, TALL_GRASS.id());
        }
    };
    let Some(&cols) = g.columns() else { return };
    let seed = g.seed();
    let BlockPos { x: ox, y: oy, z: oz } = g.origin();
    let max_h = cols.iter().map(|c| c.height).max().unwrap_or(0);
    let min_h = cols.iter().map(|c| c.height).min().unwrap_or(0);

    // Surface decoration only near the surface.
    if oy > max_h + 16 || oy + 15 < min_h - 1 {
        return;
    }
    // Plant decorations
    for z in 0..16usize {
        for x in 0..16usize {
            let col = &cols[z * 16 + x];
            let y = col.height + 1 - oy;
            if !(0..16).contains(&y) || col.height < SEA {
                continue;
            }
            let y = y as usize;
            if g.get(x, y, z) != 0 {
                continue;
            }
            let (wx, wz) = (ox + x as i32, oz + z as i32);
            let h = hash(seed ^ 0xF10, wx as i64, 0, wz as i64);
            let roll = unit(h);
            // Plants go where they could be planted (soil tags); the biome decides how many.
            let b = col.biome;
            if FROZEN.on_biome(b) {
                continue;
            }
            // What is under the lowest layer takes a look at the terrain: only if anything would grow.
            if y == 0
                && roll >= GRASS_COVER.on_biome(b).unwrap_or(0.05).max(0.08) as f64
                && roll >= TALL_GRASS_COVER.on_biome(b).unwrap_or(0.0).max(0.08) as f64
            {
                continue;
            }
            let below = g.read([wx, oy + y as i32 - 1, wz]);
            let coarse_cover = COARSE_DIRT_COVER.on_biome(b).unwrap_or(0.0) as f64;
            if coarse_cover > 0.0 && y > 0 && GRASS.is(below) {
                let patch = fixed::fbm(fixed::seed32(seed, 0xC0A5E), wx * 16, wz * 16, 20 * 16, 3);
                let value = (patch as f64 / fixed::ONE as f64 + 1.0) * 0.5;
                if value < coarse_cover {
                    g.set(x, y - 1, z, COARSE_DIRT.id());
                }
            }
            let blocked = |g: &Gen| {
                let diag = |d: i32| g.column(wx + d, wz + d).height;
                blocks_tree(seed, wx, wz, col.height, b, diag(3), diag(-3))
            };
            if PLANT_SOIL.on_block(below) {
                let plant = soil_plant(seed, wx, wz, b, h, roll);
                if plant != 0 && !blocked(g) {
                    if TALL_TALL_GRASS.is(plant) {
                        place_tall_grass(g, x, y, z);
                    } else {
                        g.set(x, y, z, plant);
                    }
                }
            } else if CACTUS_SOIL.on_block(below) && DRY.on_biome(b) && roll < 0.006 && y + 2 < 16 && !blocked(g) {
                let n = 1 + (h >> 40) % 3;
                for k in 0..n as usize {
                    g.set(x, y + k, z, CACTUS.id());
                }
            } else if SUGAR_CANE_SOIL.on_block(below)
                && col.height == SEA
                && roll < 0.08
                && y + 2 < 16
                && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|&(dx, dz)| g.column(wx + dx, wz + dz).height < SEA)
                && !blocked(g)
            {
                let n = 1 + (h >> 40) % 3;
                for k in 0..n as usize {
                    g.set(x, y + k, z, SUGAR_CANE.id());
                }
            }
        }
    }
    // Clay patches in shallow water (rivers, lakes, ocean shores), replacing the top blocks in
    // bodies of water
    for z in 0..16usize {
        for x in 0..16usize {
            let col = &cols[z * 16 + x];
            // Make sure we only generate clay patches in shallower waters
            if col.height >= SEA || col.height < SEA - 6 {
                continue;
            }
            let y = col.height - oy;
            if !(0..16).contains(&y) {
                continue;
            }
            let y = y as usize;
            let (wx, wz) = (ox + x as i32, oz + z as i32);
            // Clay patch size based on noise scale
            let clay = fixed::fbm(fixed::seed32(seed, 0xC1A7), wx * 16, wz * 16, 18 * 16, 3);
            // Threshold for clay generation
            if clay > fixed::ONE / 4 {
                let surface = g.get(x, y, z);
                if SAND.is(surface) || GRAVEL.is(surface) {
                    g.set(x, y, z, CLAY.id());
                }
            }
        }
    }
}
pub fn place_boulder(s: &mut Plan, rng: &mut Rng, ox: i32, oy: i32, oz: i32, cells: &mut Vec<[i32; 3]>) {
    let col = s.view().column(ox, oz);
    let y = under_soil(col.height, |y| s.read([ox, y, oz]));
    let lay = layer(s.seed(), ox, oz, col.height, col.biome);
    let rock = stone_of(&lay, y, col.height, lay.crust);
    let (plain, mossy) = cobble(rock);
    for (dx, dy, dz) in base_api::util::sphere(1.5) {
        let pos = [ox + dx, oy + dy, oz + dz];
        let block = if rng.float() < 0.5 { plain } else { mossy };
        s.put(pos, block);
        cells.push(pos);
    }
}
fn cobble(rock: u32) -> (u32, u32) {
    let pairs = [
        (GRANITE.id(), COBBLED_GRANITE.id(), MOSSY_COBBLED_GRANITE.id()),
        (MARBLE.id(), COBBLED_MARBLE.id(), MOSSY_COBBLED_MARBLE.id()),
        (SANDSTONE.id(), COBBLED_SANDSTONE.id(), MOSSY_COBBLED_SANDSTONE.id()),
        (BASALT.id(), COBBLED_BASALT.id(), MOSSY_COBBLED_BASALT.id()),
    ];
    pairs
        .into_iter()
        .find(|row| row.0 == rock)
        .map(|row| (row.1, row.2))
        .unwrap_or((COBBLED_LIMESTONE.id(), MOSSY_COBBLED_LIMESTONE.id()))
}

pub fn place_bush(s: &mut Plan, leaf: impl Fn(&mut Rng) -> u32, stem: u32) {
    bush(&mut TreePlaceData::new(s), leaf, stem);
}
