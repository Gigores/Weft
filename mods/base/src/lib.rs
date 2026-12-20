//! The base game. It is an ordinary mod: everything here goes through `weft_sdk`, nothing in the
//! engine knows about stone, water or zombies.

mod advancements;
mod assembly;
mod barrel;
mod beds;
mod block_entities;
mod blocks;
mod camera;
mod campfire;
mod commands;
mod doors;
mod effects;
mod items;
mod leaf_decay;
mod mobs;
mod music_player;
mod player;
mod recipes;
mod redstone;
mod signs;
mod sounds;
mod storage;
mod target_info;
mod vehicles;
mod woodcutter;
mod worldgen;
mod barrel;
mod cutting_board;

use weft_sdk::*;

pub use base_api::{dimensions::*, sky_objects::*, tabs};

declare_mod!(deps: [], init: init);

fn init(r: &mut Registry) {
    base_api::components::editor_methods(r);
    // Vanilla's creative tabs; blocks and items join them with `.tab(..)`.
    for (tab, icon) in [
        (&tabs::BUILDING, &Item::named("bricks")),
        (&tabs::COLORED, &Item::named("red_stained_glass")),
        (&tabs::NATURAL, &Item::named("grass")),
        (&tabs::FUNCTIONAL, &Item::named("crafting_table")),
        (&tabs::TOOLS, &items::IRON_PICKAXE),
        (&tabs::COMBAT, &items::IRON_SWORD),
        (&tabs::FOOD, &items::APPLE),
        (&tabs::INGREDIENTS, &items::IRON_INGOT),
        (&tabs::REDSTONE, &Item::named("redstone")),
    ] {
        r.creative_tab(tab, icon);
    }
    blocks::register(r);
    {
        use base_api::resources::*;
        use weft_sdk::resource::{LIQUID_CONDUIT, LITRE, register};
        register(r, &WATER, &LIQUID_CONDUIT, &WATER_TANK, LITRE);
        register(r, &LAVA, &LIQUID_CONDUIT, &LAVA_TANK, LITRE);
    }
    commands::register(r);
    items::register(r);
    player::register(r);
    camera::register(r);
    block_entities::register(r);
    recipes::register(r);
    sounds::register(r);
    mobs::register(r);
    worldgen::register(r);
    advancements::register(r);
    beds::register(r);
    doors::register(r);
    effects::register(r);
    redstone::register(r);
    assembly::register(r);
    vehicles::register(r);
    music_player::register(r);
    woodcutter::register(r);
    storage::register(r);
    signs::register(r);
    target_info::register(r);
    barrel::register(r);
    cutting_board::register(r);
    campfire::register(r);
    // Its terrain is described in `worldgen`.
    r.dimension(&OVERWORLD)
        .player_spawn()
        .sky_above(16)
        .day_length(24000)
        .weathers(&[&weathers::CLEAR, &weathers::RAIN, &weathers::THUNDER]);
    r.edit(&weathers::CLEAR).weight(12);
    r.edit(&weathers::RAIN).weight(2);
    r.edit(&weathers::THUNDER).weight(1);
    // Second dimension on purpose: nothing in the engine may assume there is only one world.
    r.dimension(&FLATLANDS)
        .generator(worldgen::flat)
        .bare()
        .spawn_point(|_| [0, 3, 0].into())
        .height_cubes(-2, 8)
        .sky_above(1)
        .fixed_time(6000)
        .gravity(20.0)
        .sky_color(0xb0c8ff, 0xe0e8ff);
    for dim in [&OVERWORLD, &FLATLANDS] {
        r.sky_stars(dim, &STARS).count(1500);
        r.sky_clouds(dim, &CLOUDS).texture("clouds");
        r.sky_body(dim, &SUN)
            .texture("sun")
            .blend_add()
            .size(33.0)
            .glow(0xFFE633);
        r.sky_body(dim, &MOON)
            .texture("moon_phases")
            .blend_add()
            .frames(4, 2)
            .size(23.0)
            .phase(0.5);
    }
}
