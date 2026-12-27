use weft_sdk::*;

pub use base_api::blocks::BARREL;
pub use base_api::recipes::FERMENTING;

value! {
    struct BarrelProcess {
        progress: u32,
        time: u32,
        input: u32,
        input_data: u32,
        input_count: u32,
        liquid: u32,
    }
}
static PROCESS: Component<BarrelProcess> = Component::named("base:barrell_process");

pub fn register(r: &mut Registry) {
    r.instance_component(
        &PROCESS,
        BarrelProcess { progress: 0, time: 0, input: 0, input_data: 0, input_count: 0, liquid: 0 },
        component_flags::SAVE | component_flags::SYNC_WATCHERS,
    );
    r.system(&PROCESS, tick_barrels);
    r.screen_part(&base_api::hud::TARGET_INFO, "details", 0, |ui| {
        let Some(target) = ui.view().target() else { return };
        if target.id == 0 || !BARREL.is(target.state) {
            return;
        }
        ui.text_bind(|c, out| {
            let Some(target) = c.target() else {
                out.text("");
                return;
            };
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
        .pull_items(
            PullItems::new()
                .when(Cond::state("open=true") & Cond::state("facing=up"))
                .into_inventory(),
        )
        .attach(&PROCESS)
        .display_slot("content", 0)
        .display_anchor("content", DisplayAnchor::new([8.0, 3.0, 4.0]).rotated([90.0, 0.0, 0.0]))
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
        .shares_cell_with("#liquids")
        .prop("open", ["false", "true"])
        .sound_group("wood")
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

fn reset_process(p: &mut BarrelProcess) {
    p.progress = 0;
    p.time = 0;
    p.input = 0;
    p.input_data = 0;
    p.input_count = 0;
    p.liquid = 0;
}

fn liquid_item_of_state(state: u32) -> Option<u32> {
    let info = block_info(state)?;
    info.liquid?;
    Item::lookup(info.name)
}

fn liquid_state_of_item(item: u32) -> Option<u32> {
    let state = Block::lookup(item_name(item))?;
    block_info(state)?.liquid?;
    Some(state)
}

fn liquid_in_cell(w: &World, pos: BlockPos) -> Option<u32> {
    w.parts(pos).into_iter().find_map(liquid_item_of_state)
}

fn set_cell_liquid(w: &World, pos: BlockPos, item: u32) {
    let Some(new_state) = liquid_state_of_item(item) else { return };
    let new_block = block_info(new_state).map(|b| b.block);
    let old = w
        .parts(pos)
        .into_iter()
        .find(|&state| block_info(state).is_some_and(|b| b.liquid.is_some()));
    match old {
        Some(old) => {
            if block_info(old).map(|b| b.block) != new_block {
                w.part_replace(pos, old, new_state);
            }
        }
        None => {
            w.part_add(pos, new_state);
        }
    }
}

fn tick_barrels(batch: &mut SystemBatch<BarrelProcess>) {
    let w = batch.world();
    for (owner, p, ticks) in batch.iter_mut() {
        let Some(pos) = w.block_location(owner.entity) else { continue };
        let inv = w.inventory(owner);
        let stack = inv.get(0);
        let open = w.prop(pos, "open") == Some("true");
        let liquid = liquid_in_cell(&w, pos);

        let mut stacks = vec![stack];
        if let Some(liquid) = liquid {
            stacks.push(ItemStack::new(liquid, 1));
        }
        let recipe = (!open && !stack.is_empty())
            .then(|| recipe_find(&FERMENTING, &stacks))
            .flatten();
        let Some(recipe) = recipe else {
            reset_process(p);
            continue;
        };

        let mut item_out = None;
        let mut liquid_out = None;
        for (out, chance) in recipe.outputs() {
            if out.is_empty() || chance < 0.999 {
                continue;
            }
            if FLUID.on_item(out.item).is_some() {
                if liquid_out.is_none() {
                    liquid_out = Some(out.item);
                }
            } else if item_out.is_none() {
                item_out = Some(out);
            }
        }

        let item_total = item_out.map(|out| (out.count.saturating_mul(stack.count), out));
        if let Some((total, out)) = item_total {
            let max = MAX_STACK.on_stack(&out).unwrap_or(64).max(1);
            if total == 0 || total > max {
                p.progress = 0;
                p.time = 0;
                continue;
            }
        }

        let liquid_id = liquid.unwrap_or(0);
        if p.input != stack.item || p.input_data != stack.data || p.input_count != stack.count || p.liquid != liquid_id {
            p.progress = 0;
            p.input = stack.item;
            p.input_data = stack.data;
            p.input_count = stack.count;
            p.liquid = liquid_id;
        }
        let time = recipe.time();
        p.time = time;

        p.progress = p.progress.saturating_add(ticks);
        if p.progress < time {
            continue;
        }

        if let Some((total, out)) = item_total {
            inv.set(0, ItemStack { count: total, ..out });
        } else {
            inv.set(0, ItemStack::EMPTY);
        }
        if let Some(liquid) = liquid_out {
            set_cell_liquid(&w, pos, liquid);
        }
        reset_process(p);
    }
}
