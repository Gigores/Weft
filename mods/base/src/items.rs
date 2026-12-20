use base_api::components::FoodItem as _;
use weft_sdk::*;

use crate::blocks::{COLORS, FARMLAND, WATER, water_farmland};
pub use base_api::items::*;

pub use base_api::{
    attributes::{ARMOR, ARMOR_TOUGHNESS},
    components::{CAN_WATER, FLAMMABLE, FOOD, FUEL, Food, WATER_CAPACITY},
    tags::ARMOR_PIECE,
};
/// Tags of armor pieces, head to feet; `<tag>/<material>` picks the recipe (see recipes.rs).
pub const ARMOR_SLOTS: [&str; 4] = ["armor_head", "armor_chest", "armor_legs", "armor_feet"];

struct Material {
    name: &'static str,
    level: u32,
    speed: f32,
    durability: u32,
    damage: f32,
    is_metal: bool,
}

const MATERIALS: [Material; 6] = [
    Material { name: "wood", level: tool_tier::WOOD, speed: 2.0, durability: 59, damage: 0.0, is_metal: false },
    Material { name: "stone", level: tool_tier::STONE, speed: 4.0, durability: 131, damage: 1.0, is_metal: false },
    Material { name: "copper", level: tool_tier::STONE, speed: 5.0, durability: 190, damage: 1.0, is_metal: true },
    Material { name: "iron", level: tool_tier::IRON, speed: 6.0, durability: 250, damage: 2.0, is_metal: true },
    Material { name: "gold", level: tool_tier::WOOD, speed: 12.0, durability: 32, damage: 0.0, is_metal: true },
    Material { name: "diamond", level: tool_tier::DIAMOND, speed: 8.0, durability: 1561, damage: 3.0, is_metal: true }, // dont ask
];

pub fn register(r: &mut Registry) {
    r.item(&SHIELD)
        .tag("offhand_preferred")
        .max_stack(1)
        .durability(336)
        .use_until_released()
        .set(&comps::BLOCKS_ATTACKS, Blocking { delay_ticks: 0, arc: 180.0, wear_threshold: 3.0, wear_base: 1, wear_factor: 1.0 })
        .set(
            &comps::CATCH_PROJECTILES,
            ProjectileCatch { bone: "guard".into(), min: [-4.0, -6.0, -4.0], max: [4.0, 6.0, -4.0], direction: [0.0, 0.0, 1.0] },
        )
        .tab(&crate::tabs::COMBAT);
    r.shaped(&crate::recipes::CRAFTING, "shield", 1, &["pip", "ppp", " p "], &[('p', "#planks"), ('i', "#ingots/iron")]);
    r.item(&STICK)
        .tag("stick")
        .handheld()
        .set(&FUEL, 100)
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&COAL)
        .tag("gems/coal")
        .set(&FUEL, 1600)
        .tag("dye_source/black")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&IRON_INGOT)
        .tag("ingots/iron")
        .tag("materials/iron")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&COPPER_INGOT)
        .tag("ingots/copper")
        .tag("materials/copper")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&GOLD_INGOT)
        .tag("ingots/gold")
        .tag("materials/gold")
        .tab(&crate::tabs::INGREDIENTS);
    // Metal ores drop raw pieces (like modern versions) that smelt into ingots.
    r.item(Item::generated("raw_iron".into()))
        .tag("raw_ores/iron")
        .tag("dye_source/ochre")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&RAW_COPPER)
        .tag("raw_ores/copper")
        .tag("dye_source/orange")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(Item::generated("raw_gold".into()))
        .tag("raw_ores/gold")
        .tag("dye_source/yellow")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&DIAMOND)
        .tag("gems/diamond")
        .tag("materials/diamond")
        .tag("dye_source/light_blue")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&WHEAT_SEEDS)
        .tag("livestock_feed/seeds")
        .places(&crate::blocks::WHEAT)
        .tab(&crate::tabs::NATURAL);
    r.item(&TOMATO_SEEDS)
        .places(&crate::blocks::TOMATO)
        .tab(&crate::tabs::NATURAL);
    r.item(&CARROT_SEEDS)
        .places(&crate::blocks::CARROT)
        .tab(&crate::tabs::NATURAL);
    r.item(&CUCUMBER_SEEDS)
        .places(&crate::blocks::CUCUMBER)
        .tab(&crate::tabs::NATURAL);
    // r.item(&POTATO_SEEDS)
    //     .places(&crate::blocks::POTATO)
    //     .tab(&crate::tabs::NATURAL);
    r.item(&CABBAGE_SEEDS)
        .places(&crate::blocks::CABBAGE)
        .tab(&crate::tabs::NATURAL);
    r.item(&PEPPER_SEEDS)
        .places(&crate::blocks::PEPPER)
        .tab(&crate::tabs::NATURAL);
    r.item(&WHEAT)
        .tag("livestock_feed/grain")
        .tag("crops/wheat")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&FLOUR)
        .tag("flour")
        .tag("flour/wheat")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&DOUGH)
        .tag("dough")
        .tag("dough/wheat")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&UNCOOKED_BREAD).tab(&crate::tabs::INGREDIENTS);
    // What gravel and clay drop.
    r.item(&FLINT).tab(&crate::tabs::INGREDIENTS);
    r.item(&CLAY_BALL).tab(&crate::tabs::INGREDIENTS);
    fn fill_bottle(u: &mut ItemUse) -> bool {
        let w = u.world();
        let reach = w.attribute(u.entity(), &attribute::BLOCK_REACH) + 0.5;
        let Some(hit) = w.looked_at(u.entity(), reach, Ray::blocks().liquids()) else {
            return false;
        };
        if hit.state != WATER.with(&[("level", "0")]) {
            return false;
        }
        let stack = u.stack();
        let water = WATER_BOTTLE.stack(1);
        if stack.count <= 1 {
            u.set_stack(water);
        } else {
            if w.inventory(u.entity()).insert(water).count > 0 {
                return false;
            }
            u.set_stack(stack.shrink(1));
        }
        true
    }
    r.item(&GLASS_BOTTLE)
        .on_use(fill_bottle)
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&BOWL)
        .tab(&crate::tabs::INGREDIENTS);
    // Filled buckets come with their liquids (blocks.rs); the engine fills and pours them.
    r.item(&BUCKET).max_stack(16).tab(&crate::tabs::TOOLS);
    r.set("lava_bucket", &FUEL, 20000);
    r.tag("buckets/lava", &["lava_bucket"]);
    r.tag("bread", &["bread"]);

    r.item(&POTATO)
        .food(Food { hunger: 2, saturation: 1.4 })
        .tag("vegetable")
        .places(&crate::blocks::POTATO)
        .tab(&crate::tabs::FOOD);
    for (name, hunger, saturation, tag) in [
        ("apple", 4, 2.4, ""),

        ("tomato", 2, 1.4, "vegetable/tomato"),
        ("carrot", 2, 1.4, "vegetable/carrot"),
        ("cucumber", 2, 1.4, "vegetable/cucumber"),
        // ("potato", 2, 1.4, "vegetable/potato"),
        ("cabbage", 2, 1.4, "vegetable/cabbage"),
        ("pepper", 2, 1.4, "vegetable/pepper"),

        ("pickle", 2, 2.0, "vegetable/pickle"),

        ("tomato_cut", 1, 0.7, "cut_vegetable/tomato"),
        ("carrot_cut", 1, 0.7, "cut_vegetable/carrot"),
        ("cucumber_cut", 1, 0.7, "cut_vegetable/cucumber"),
        ("potato_cut", 1, 0.7, "cut_vegetable/potato"),
        ("cabbage_cut", 1, 0.7, "cut_vegetable/cabbage"),
        ("pepper_cut", 1, 0.7, "cut_vegetable/pepper"),

        ("pickle_cut", 1, 1.0, "cut_vegetable/pickle"),

        ("bread", 5, 6.0, "bread/wheat"),
        ("porkchop", 3, 1.8, "raw_meat/pork"),
        ("cooked_porkchop", 8, 12.8, "cooked_meat/pork"),
        ("beef", 3, 1.8, "raw_meat/beef"),
        ("cooked_beef", 8, 12.8, "cooked_meat/beef"),
        ("rotten_flesh", 4, 0.8, ""),
        ("chicken", 2, 1.2, "raw_meat/chicken"),
        ("cooked_chicken", 6, 7.2, "cooked_meat/chicken"),
        ("mutton", 2, 1.2, "raw_meat/mutton"),
        ("cooked_mutton", 6, 9.6, "cooked_meat/mutton"),
        ("spider_eye", 2, 3.2, ""),
        ("porcini", 1, 1.2, "mushrooms"),
        ("chanterelle", 1, 1.2, "mushrooms"),
        ("cooked_dryads_saddle", 4, 2.4, "mushrooms"),
    ] {
        let i = r
            .item(Item::generated(name.into()))
            .food(Food { hunger, saturation })
            .tab(&crate::tabs::FOOD);
        let i = if tag.starts_with("cooked_meat/") { i.tag("cooked_meat") } else { i };
        if !tag.is_empty() {
            i.tag(tag);
        }
    }
    r.tag("dye_source/brown", &["porcini"]);
    r.tag("dye_source/orange", &["chanterelle"]);
    r.item(&TOADSTOOL)
        .set(&FOOD, Food { hunger: 1, saturation: 1.2 })
        .use_ticks(16)
        .on_use(base_api::components::eat)
        .gives_effect(&crate::effects::NAUSEA, 1, 20.0)
        .gives_effect(&crate::effects::POISON, 1, 30.0)
        .tag("mushrooms")
        .tag("dye_source/red")
        .tab(&crate::tabs::FOOD);
    r.item(&SNOWBERRY)
        .set(&FOOD, Food { hunger: 0, saturation: 1.2 })
        .use_ticks(16)
        .on_use(base_api::components::eat)
        .gives_effect(&crate::effects::NAUSEA, 1, 20.0)
        .gives_effect(&crate::effects::POISON, 1, 30.0)
        .tag("dye_source/light_gray")
        .tab(&crate::tabs::FOOD);
    r.item(&RASPBERRY)
        .set(&FOOD, Food { hunger: 1, saturation: 1.2 })
        .use_ticks(16)
        .on_use(base_api::components::eat)
        .tag("dye_source/red")
        .tab(&crate::tabs::FOOD);
    // r.item(&POTATO_BERRY)
    //     .set(&FOOD, Food { hunger: 1, saturation: 1.2 })
    //     .use_ticks(16)
    //     .on_use(base_api::components::eat)
    //     .tag("dye_source/green")
    //     .tab(&crate::tabs::FOOD);
    for (name, hunger, saturation, effect, secs) in [
        ("vegetable_salad", 3, 3.5, &crate::effects::REGENERATION, 10.0)
    ] {
        r.item(Item::generated(name.into()))
            .food(Food { hunger, saturation })
            .gives_effect(effect, 1, secs)
            .remainder(&BOWL)
            .tab(&crate::tabs::FOOD);
    }
    r.item(&WATER_BOTTLE)
        .max_stack(16)
        .use_ticks(32)
        .remainder(&GLASS_BOTTLE)
        .tag("potions")
        .tab(&crate::tabs::FOOD);
    r.item(&DRYADS_SADDLE)
        .tag("mushrooms")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(Item::generated("leather".into()))
        .tag("materials/leather")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&BONE)
        .tag("bone")
        .tag("dye_source/white")
        .tab(&crate::tabs::INGREDIENTS);
    r.item(&GUNPOWDER)
        .tag("dye_source/gray")
        .tab(&crate::tabs::INGREDIENTS);
    for name in ["string", "sugar", "feather", "arrow", "egg", "paper"] {
        r.item(Item::generated(name.into()))
            .tag(name)
            .tab(&crate::tabs::INGREDIENTS);
    }
    for &(name, tint, _, _) in COLORS {
        r.item(Item::generated(format!("{}_dye", name)))
            .texture("dye")
            .tint(tint)
            .tab(&crate::tabs::INGREDIENTS);
    }
    fn is_crop(w: &World, pos: BlockPos) -> bool {
        let state = w.block(pos);
        block_has_tag(state, "crop") || block_has_tag(state, "plant")
    }
    for m in &MATERIALS {
        // `.tool(kind)` tags it `tools/<kind>`; `<kind>s/<material>` picks its recipe.
        let tool = |r: &mut Registry, kind: &str, damage: f32, speed: f32| {
            if (kind == "shears" || kind == "sickle") && !m.is_metal {
                return;
            }
            if kind == "sickle" {
                r.item(Item::generated(format!("{}_sickle", m.name)))
                    .durability(m.durability)
                    .mining_speed(m.speed)
                    .attack_damage(damage)
                    .attack_speed(speed)
                    .set(&WEAR_PER_HIT, 1)
                    .handheld()
                    .tag(&format!("{kind}s/{}", m.name))
                    .tag(&format!("tools/{}", m.name))
                    .on_attack(|u| {
                        let w = u.world();
                        let player = u.entity();
                        let reach = w.attribute(player, &attribute::BLOCK_REACH) + 0.5;
                        let Some(hit) = w.looked_at(player, reach, Ray::blocks()) else {
                            return false
                        };
                        let center = hit.pos;
                        if !is_crop(&w, center) {
                            return false
                        }
                        let stack = u.stack();
                        let drops = !w.creative(player);
                        let mut broken = 0u32;
                        for dx in -1..=1 {
                            for dz in -1..=1 {
                                let pos = center.offset(dx, 0, dz);
                                if is_crop(&w, pos) && w.break_block(pos, stack, player, drops) {
                                    broken += 1;
                                }
                            }
                        }
                        if broken > 0 {
                            u.set_stack(stack.add_wear(broken));
                        }
                        broken > 0
                    })
                    .tab(&crate::tabs::TOOLS);
                return
            } else if kind == "knife" {
                r.item(Item::generated(format!("{}_{kind}", m.name)))
                    .durability(m.durability)
                    .mining_speed(m.speed)
                    .attack_damage(damage)
                    .attack_speed(speed)
                    .set(&WEAR_PER_HIT, 1)
                    .handheld()
                    .tag(&format!("{kind}s/{}", m.name))
                    .tag(&format!("tools/{}", m.name))
                    .tag(kind)
                    .sweeps().no_creative_break()
                    .tab(&crate::tabs::TOOLS);
                return
            }
            let b = r
                .item(Item::generated(format!("{}_{kind}", m.name)))
                .tool(kind, m.level)
                .mining_speed(m.speed)
                .durability(m.durability)
                .attack_damage(damage)
                .attack_speed(speed)
                .tag(&format!("{kind}s/{}", m.name))
                // Vanilla: weapons wear by one per hit, tools (made for blocks) by two.
                .set(&WEAR_PER_HIT, if kind == "sword" { 1 } else { 2 })
                .tab(if kind == "sword" { &crate::tabs::COMBAT } else { &crate::tabs::TOOLS });
            if kind == "sword" {
                b.sweeps().no_creative_break();
            } else if kind == "axe" {
                b.set(&comps::DISABLE_BLOCKING, 5.0);
            } else {
                b.tag(&format!("tools/{}", m.name));
            }
        };
        tool(r, "pickaxe", 2.0 + m.damage, 1.2);
        tool(r, "shovel", 2.5 + m.damage, 1.0);
        tool(r, "sword", 4.0 + m.damage, 1.6);
        // Modern's: slow and strong axes, hoes barely hit but swing fast with the material.
        let (axe_damage, axe_speed, hoe_speed) = match m.name {
            "wood" => (7.0, 0.8, 1.0),
            "stone" => (9.0, 0.8, 2.0),
            "iron" => (9.0, 0.9, 3.0),
            "diamond" => (9.0, 1.0, 4.0),
            _ => (7.0, 1.0, 1.0),
        };
        tool(r, "axe", axe_damage, axe_speed);
        tool(r, "hoe", 1.0, hoe_speed);
        if m.name != "wood" {
            tool(r, "knife", 2.0 + m.damage, 1.6);
        }
        tool(r, "shears", 1.0, 1.0);
        tool(r, "sickle", 2.0 + m.damage, 1.2);
        if m.name == "wood" {
            continue;
        }
        r.item(Item::generated(format!("{}_mortar", m.name)))
            .durability(m.durability)
            .tag("mortar")
            .tag(&format!("mortar/{}", m.name))
            .tab(&crate::tabs::TOOLS);
    }
    r.stack_component(&CAN_WATER, abi::stack_flags::VISUAL);
    fn apply_water(u: &mut ItemUse) -> bool
    {
        let w = u.world();
        let Some((pos, _)) = u.target_block() else { return false };
        let soil = if FARMLAND.is(w.block(pos)) {
            Some(pos)
        } else if FARMLAND.is(w.block(pos.below())) && block_info(w.block(pos)).is_some_and(|i| !i.solid()) {
            Some(pos.below())
        } else {
            None
        };
        let Some(soil) = soil else { return false };
        water_farmland(&w, soil);
        true
    }
    fn water(u: &mut ItemUse, capacity: u32) -> bool
    {
        let w = u.world();
        let stack = u.stack();
        let charges = CAN_WATER.on_stack(&stack).unwrap_or(0);
        let reach = w.attribute(u.entity(), &attribute::BLOCK_REACH) + 0.5;
        if let Some(hit) = w.looked_at(u.entity(), reach, Ray::blocks().liquids())
            && WATER.is(hit.state)
        {
            if charges == capacity {
                return false;
            }
            u.set_stack(stack.with(&CAN_WATER, capacity));
            return true;
        }
        if charges == 0 {
            return false;
        }
        if !apply_water(u) {
            return false
        }
        u.set_stack(stack.with(&CAN_WATER, charges - 1));
        true
    }
    r.item(&COPPER_WATERING_CAN)
        .set(&CAN_WATER, 0u32)
        .bar(&CAN_WATER, WATER_CAPACITY / 4, 0x3FA9F5)
        .texture("copper_watering_can_empty")
        .condition(|stack, looks| {
            let empty = CAN_WATER.on_stack(stack).unwrap_or(0) == 0;
            looks.texture(if empty { "copper_watering_can_empty" } else { "copper_watering_can_filled" });
        })
        .max_stack(1)
        .on_use(|u| water(u, WATER_CAPACITY / 4))
        .tab(&crate::tabs::TOOLS);
    r.item(&WATERING_CAN)
        .set(&CAN_WATER, 0u32)
        .bar(&CAN_WATER, WATER_CAPACITY, 0x3FA9F5)
        .texture("watering_can_empty")
        .condition(|stack, looks| {
            let empty = CAN_WATER.on_stack(stack).unwrap_or(0) == 0;
            looks.texture(if empty { "watering_can_empty" } else { "watering_can_filled" });
        })
        .max_stack(1)
        .on_use(|u| water(u, WATER_CAPACITY))
        .tab(&crate::tabs::TOOLS);
    r.item(&CREATIVE_WATERING_CAN)
        .texture("creative_watering_can_filled")
        .max_stack(1)
        .on_use(|u| apply_water(u))
        .tab(&crate::tabs::TOOLS);
    // Points per piece, head to feet, as in modern.
    for (mat, points, toughness, durability) in [
        ("leather", [1u32, 3, 2, 1], 0.0f32, 5u32),
        ("iron", [2, 6, 5, 2], 0.0, 15),
        ("gold", [2, 5, 3, 1], 0.0, 7),
        ("diamond", [3, 8, 6, 3], 2.0, 33),
    ] {
        for (slot, piece, dur) in [(0, "helmet", 11), (1, "chestplate", 16), (2, "leggings", 15), (3, "boots", 13)] {
            let points = points[slot];
            let tag = ARMOR_SLOTS[slot];
            // Leggings are the inner layer, drawn closer to the body.
            let (inflate, layer) = if mat == "leather" {
                match slot {
                    0 => (0.65, 1),
                    2 => (0.35, 2),
                    _ => (0.5, 1),
                }
            } else if slot == 2 {
                (0.5, 2)
            } else {
                (0.75, 1)
            };
            let item = r.item(Item::generated(format!("{mat}_{piece}")));
            let item = if mat == "gold" { item.light_rgb(5, 5, 0) } else { item };
            let mut b = item
                .durability(durability * dur)
                .modifier(Modifier::add(&ARMOR, points as f64).worn());
            if toughness > 0.0 {
                b = b.modifier(Modifier::add(&ARMOR_TOUGHNESS, toughness as f64).worn());
            }
            b.tag(ARMOR_PIECE.name())
                .tag(tag)
                .tag(&format!("{tag}/{mat}"))
                .wearable(crate::player::EQUIPMENT[slot as usize], inflate, &format!("armor/{mat}_{layer}"))
                .tab(&crate::tabs::COMBAT);
        }
    }
}
