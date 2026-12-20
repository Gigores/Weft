use weft_sdk::*;

pub use base_api::blocks::{BARREL, WATER};
pub use base_api::recipes::FERMENTING;

static BARREL_PULL: Component<u32> = Component::named("base:barrel_pull");

value! {
    struct BarrelProcess {
        progress: u32,
        time: u32,
        input: u32,
        input_data: u32,
        input_count: u32,
    }
}
static PROCESS: Component<BarrelProcess> = Component::named("base:barrell_process");

pub fn register(r: &mut Registry) {
    r.instance_component(&BARREL_PULL, 0u32, 0);
    r.system(&BARREL_PULL, pull_barrel_items);

    r.instance_component(
        &PROCESS,
        BarrelProcess { progress: 0, time: 0, input: 0, input_data: 0, input_count: 0 },
        component_flags::SAVE | component_flags::SYNC_WATCHERS,
    );
    r.system(&PROCESS, tick_barrels);
    r.screen_part(&base_api::hud::TARGET_INFO, "details", 0, |ui| {
        ui.text_bind(|c, out| {
            let Some(target) = c.target() else {
                out.text("");
                return;
            };
            if target.id == 0 || !BARREL.is(target.state) {
                out.text("");
                return;
            }
            let Some(p) = c.component_of(target.id, &PROCESS) else {
                out.text("");
                return;
            };
            if p.input == 0 || p.time == 0 {
                out.text("");
                return;
            }
            let percent = (u64::from(p.progress.min(p.time)) * 100 / u64::from(p.time)) as i64;
            out.set("hud.base.barrel.progress", &[Arg::Int(percent)]);
        });
    });

    r.block(&BARREL)
        .inventory(1)
        .attach(&BARREL_PULL)
        .attach(&PROCESS)
        .display_slot("content", 0)
        .display_anchor("content", DisplayAnchor::new([8.0, 3.0, 4.0]).rotated([90.0, 0.0, 0.0]))
        .shares_cell_with("water")
        .display_fill(
            "content",
            FillStack {
                max_models: 24,
                rounding: FillRounding::Ceil,
                min_nonempty: 1,
                cap_by_max_stack: true,
                step: StackStep::new(/* translation */ [0.0, 0.03, 0.0], /* rotation */ [0.0, 0.0, 0.0], /* scale */ 1.0)
                    .rotation_factor([0.0, 0.0, -180.0], [0.0, 0.0, 180.0]),
            },
        )
        .prop("open", ["false", "true"])
        .sound_group("wood")
        .default_facing(Dir::North)
        .hardness(2.5)
        .mined_by("axe", tool_tier::HAND)
        .facing(Facings::ALL, Toward::Face)
        .default_facing(Dir::Up)
        .texture("barrel_side")
        .top("barrel_top")
        .bottom("barrel_bottom")
        .states(|p, s| {
            let s = s.orientation(Orientation::up(p.facing()));
            if p.is("open", "true") {
                s.model_box_faces(
                    [0.0, 0.0, 0.0],
                    [16.0, 3.0, 16.0],
                    [
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("barrel_bottom", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                    ],
                )
                .model_box_faces(
                    [0.0, 3.0, 0.0],
                    [3.0, 16.0, 16.0],
                    [
                        ("", UV_FROM_BOX),
                        ("barrel_inside", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                    ],
                )
                .model_box_faces(
                    [13.0, 3.0, 0.0],
                    [16.0, 16.0, 16.0],
                    [
                        ("barrel_inside", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                    ],
                )
                .model_box_faces(
                    [3.0, 3.0, 0.0],
                    [13.0, 16.0, 3.0],
                    [
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("barrel_inside", UV_FROM_BOX),
                    ],
                )
                .model_box_faces(
                    [3.0, 3.0, 13.0],
                    [13.0, 16.0, 16.0],
                    [
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("barrel_inside", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                    ],
                )
                .display_visible("content", true)
            } else {
                s.sides("barrel_side")
                    .top("barrel_top")
                    .bottom("barrel_bottom")
                    .display_visible("content", false)
            }
        })
        .on_use(|u| {
            let w = u.world();
            let pos = u.pos();
            if u.sneaking() {
                return w.prop_cycle(pos, "open");
            }
            if w.prop(pos, "open") != Some("true") {
                return false;
            }
            let barrel = w.inventory(pos);
            let stack = barrel.get(0);
            if stack.is_empty() {
                return false;
            }
            let player = u.player();
            let inventory = w.inventory(player);
            let selected = w.selected_slot(player);
            let held = inventory.get(selected);
            if held.is_empty() || held.room_for(stack) >= 1 {
                let after = if held.is_empty() { stack } else { held.merged(stack, 1) };
                inventory.set(selected, after);
                barrel.set(0, ItemStack::EMPTY);
                return true;
            }
            let before: Vec<ItemStack> = (0..inventory.len())
                .map(|slot| inventory.get(slot))
                .collect();
            let left = inventory.insert(stack);
            if left.is_empty() {
                barrel.set(0, ItemStack::EMPTY);
                true
            } else {
                for (slot, stack) in before.into_iter().enumerate() {
                    inventory.set(slot as u32, stack);
                }
                false
            }
        })
        .tab(&crate::tabs::FUNCTIONAL);
    r.recipe_kind(&FERMENTING)
        .inputs(1, 1)
        .outputs(1, 1)
        .station(&BARREL);
}

fn tick_barrels(batch: &mut SystemBatch<BarrelProcess>) {
    let w = batch.world();
    for (owner, p, ticks) in batch.iter_mut() {
        let Some(pos) = w.block_location(owner.entity) else { continue };
        let inv = w.inventory(owner);
        let stack = inv.get(0);
        let open = w.prop(pos, "open") == Some("true");
        let has_water = w.parts(pos).iter().any(|&state| WATER.is(state));
        let recipe = (!open && has_water && !stack.is_empty())
            .then(|| recipe_process(&FERMENTING, stack.item))
            .flatten();
        let Some((out, time)) = recipe else {
            p.progress = 0;
            p.time = 0;
            p.input = 0;
            p.input_data = 0;
            p.input_count = 0;
            continue;
        };

        let total = out.count.saturating_mul(stack.count);
        let max = MAX_STACK.on_stack(&out).unwrap_or(64).max(1);
        if total == 0 || total > max {
            p.progress = 0;
            p.time = 0;
            continue;
        }

        if p.input != stack.item || p.input_data != stack.data || p.input_count != stack.count {
            p.progress = 0;
            p.input = stack.item;
            p.input_data = stack.data;
            p.input_count = stack.count;
        }
        p.time = time;

        p.progress = p.progress.saturating_add(ticks);
        if p.progress < time {
            continue;
        }

        inv.set(0, ItemStack { count: total, ..out });
        p.progress = 0;
        p.time = 0;
        p.input = 0;
        p.input_data = 0;
        p.input_count = 0;
    }
}
fn pull_barrel_items(batch: &mut SystemBatch<u32>) {
    let w = batch.world();
    for (owner, _, _) in batch.iter_mut() {
        let Some(pos) = w.block_location(owner.entity) else { continue };
        if w.prop(pos, "open") != Some("true") || w.prop(pos, "facing") != Some("up") {
            continue;
        }
        let barrel = w.inventory(owner);
        if barrel.is_empty() {
            continue;
        }
        let min = [f64::from(pos.x), f64::from(pos.y), f64::from(pos.z)];
        let max = [min[0] + 1.0, min[1] + 1.0, min[2] + 1.0];
        let inside = Shape::cuboid(min, max);
        for item in w.entities_in(&inside, EntityFilter::kind(&ITEM).touching()) {
            let drop = w.inventory(item);
            let stack = drop.get(0);
            if stack.is_empty() {
                continue;
            }
            let left = barrel.insert(stack);
            if left.count == stack.count {
                continue;
            }
            drop.set(0, left);
        }
    }
}
