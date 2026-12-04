//! Crafting and smelting recipes. Every ingredient is a `#tag`, so another mod's planks, coal or
//! dyes work in all of them without a recipe of its own.

use weft_sdk::*;

pub use base_api::recipes::{CRAFTING, SMELTING};
const C: &RecipeKind = &CRAFTING;
const S: &RecipeKind = &SMELTING;

pub fn register(r: &mut Registry) {
    // A crafting table's grid is 3 x 3 in the recipe viewer, whatever a recipe fills of it.
    r.recipe_kind(C).inputs(3, 3).outputs(1, 1);
    r.recipe_kind(S).inputs(1, 1).outputs(1, 1);
    r.shapeless(C, "#planks/{m}", 4, &["#logs/{m}"], 0);
    r.shaped(C, "stick", 4, &["#", "#"], &[('#', "#planks")]);
    r.shaped(C, "assembly_tool", 1, &["i", "s"], &[('i', "#ingots/iron"), ('s', "#stick")]);
    r.shaped(C, "thruster", 1, &["iii", "frf", "iii"], &[('i', "#ingots/iron"), ('f', "furnace"), ('r', "redstone")]);
    r.shaped(C, "helm", 1, &[" s ", "sps", "ppp"], &[('s', "#stick"), ('p', "#ingots/iron")]);
    r.shaped(C, "music_player", 1, &["ppp", "pip", "ppp"], &[('p', "#planks"), ('i', "#ingots/iron")]);

    // Shapes and back, by eighths of a block with nothing lost: stairs 6, slabs 4, beams 2.
    r.shaped(C, "#stairs/{m}", 4, &["# ", "##"], &[('#', "#stairs_of/{m}")]);
    r.shapeless(C, "#stairs_of/{m}", 3, &["#stairs/{m}"; 4], 0);
    r.shaped(C, "#slab/{m}", 6, &["###"], &[('#', "#slab_of/{m}")]);
    r.shaped(C, "#slab_of/{m}", 1, &["#", "#"], &[('#', "#slab/{m}")]);
    r.shapeless(C, "#vertical_slab/{m}", 1, &["#slab/{m}"], 0);
    r.shapeless(C, "#slab/{m}", 1, &["#vertical_slab/{m}"], 0);
    r.shaped(C, "#beam/{m}", 1, &["##"], &[('#', "#eighth/{m}")]);
    r.shaped(C, "#slab/{m}", 1, &["##"], &[('#', "#beam/{m}")]);
    r.shaped(C, "#vertical_slab/{m}", 1, &["#", "#"], &[('#', "#beam/{m}")]);
    r.shaped(C, "#stairs/{m}", 1, &["# ", "##"], &[('#', "#beam/{m}")]);
    r.shaped(C, "#eighth_of/{m}", 1, &["###", "# #", "###"], &[('#', "#eighth/{m}")]);

    r.shaped(C, "woodcutter", 1, &[" i ", "###"], &[('i', "#ingots/iron"), ('#', "#planks")]);
    r.shaped(C, "crafting_table", 1, &["##", "##"], &[('#', "#planks")]);
    r.shaped(C, "furnace", 1, &["###", "# #", "###"], &[('#', "#cobblestone")]);
    r.shaped(C, "chest", 1, &["###", "# #", "###"], &[('#', "#planks")]);
    r.shaped(C, "torch", 4, &["c", "s"], &[('c', "#gems/coal"), ('s', "#stick")]);
    r.shaped(C, "ladder", 3, &["s s", "sss", "s s"], &[('s', "#stick")]);
    r.shaped(C, "bread", 1, &["www"], &[('w', "#crops/wheat")]);
    r.shaped(C, "paper", 3, &["sss"], &[('s', "sugar_cane")]);
    r.shaped(C, "white_wool", 1, &["ss", "ss"], &[('s', "#string")]);
    for color in ["green", "blue"] {
        let dye = format!("#dyes/{color}");
        r.shapeless(C, &format!("{color}_bed"), 1, &["red_bed", &dye], 0);
    }
    r.shaped(C, "bucket", 1, &["i i", " i "], &[('i', "#ingots/iron")]);
    r.shaped(C, "glowstone", 1, &["ttt", "tgt", "ttt"], &[('t', "#torches"), ('g', "#glass")]);
    r.shapeless(C, "#lamps/{m}", 1, &["#glowstone", "#dyes/{m}"], 0);
    r.shapeless(C, "#stained_glass/{m}", 1, &["#glass", "#dyes/{m}"], 0);
    r.shapeless(C, "#wool/{m}", 1, &["#wool", "#dyes/{m}"], 0);
    r.shaped(C, "clay", 1, &["##", "##"], &[('#', "clay_ball")]);
    r.shaped(C, "#logs/{m}", 4, &["##", "##"], &[('#', "#wood/{m}")]);
    r.shaped(C, "#wood/{m}", 4, &["##", "##"], &[('#', "#logs/{m}")]);
    r.shaped(C, "coarse_dirt", 4, &["#@", "@#"], &[('#', "dirt"), ('@', "gravel")]);
    r.shaped(C, "#window/{m}", 4, &["#0#", "0 0", "#0#"], &[('0', "glass"), ('#', "{m}_planks")]);
    r.shapeless(S, "#cracked_bricks/{m}", 1, &["#bricks/{m}"], 200);
    r.shapeless(C, "#mossy_bricks/{m}", 1, &["#bricks/{m}", "moss"], 0);
    r.shapeless(S, "#cracked_tiles/{m}", 1, &["#tiles/{m}"], 200);
    r.shapeless(C, "#mossy_tiles/{m}", 1, &["#tiles/{m}", "moss"], 0);
    r.shapeless(S, "#smooth_rock/{m}", 1, &["#rock/{m}"], 200);
    r.shapeless(C, "#mossy_cobblestone/{m}", 1, &["#cobblestone/{m}", "moss"], 0);
    r.shaped(C, "#bricks/{m}", 4, &["##", "##"], &[('#', "#rock/{m}")]);
    r.shaped(C, "#board/{m}", 8, &["##"], &[('#', "#planks/{m}")]);

    // Every mod's `ore_blocks/<m>` packs its `ingots/<m>` or `gems/<m>`, and its ores smelt into them.
    for kind in ["#ingots/{m}", "#gems/{m}"] {
        r.shaped(C, "#ore_blocks/{m}", 1, &["###", "###", "###"], &[('#', kind)]);
        r.shapeless(C, kind, 9, &["#ore_blocks/{m}"], 0);
        r.shapeless(S, kind, 1, &["#ores/{m}"], 200);
    }

    r.shaped(C, "#hollow_log/{m}", 4, &[" # ", "# #", " # "], &[('#', "#hollow_log_of/{m}")]);

    r.shapeless(S, "#cooked_meat/{m}", 1, &["#raw_meat/{m}"], 200);
    r.shapeless(S, "#ingots/{m}", 1, &["#raw_ores/{m}"], 200);
    r.shapeless(S, "cooked_dryads_saddle", 1, &["dryads_saddle"], 200);
    r.shaped(C, "#fence/{m}", 6, &["/#/", "/#/"], &[('#', "#stripped_logs/{m}"), ('/', "stick")]);
    r.shaped(C, "#wall/{m}", 6, &["###", "###"], &[('#', "#wall_of/{m}")]);

    // A `pickaxes/<m>` or `armor_chest/<m>` item is made from `materials/<m>`.
    for (tool, pattern) in [
        ("pickaxes", &["XXX", " # ", " # "][..]),
        ("axes", &["XX", "X#", " #"]),
        ("shovels", &["X", "#", "#"]),
        ("hoes", &["XX", " #", " #"]),
        ("swords", &["X", "X", "#"]),
        ("shearss", &[" X", "X "]),
    ] {
        r.shaped(C, &format!("#{tool}/{{m}}"), 1, pattern, &[('X', "#materials/{m}"), ('#', "#stick")]);
    }
    for (slot, pattern) in
        crate::items::ARMOR_SLOTS
            .iter()
            .zip([&["XXX", "X X"][..], &["X X", "XXX", "XXX"], &["XXX", "X X", "X X"], &["X X", "X X"]])
    {
        r.shaped(C, &format!("#{slot}/{{m}}"), 1, pattern, &[('X', "#materials/{m}")]);
    }

    for (input, output, ticks) in
        [("#sand", "glass", 200), ("#cobblestone/{m}", "#rock/{m}", 200), ("#logs", "coal", 200), ("#clay", "bricks", 200)]
    {
        r.shapeless(S, output, 1, &[input], ticks);
    }
}
