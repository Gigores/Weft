use weft_sdk::*;

pub use base_api::blocks::BARREL;
// pub use base_api::recipes::WOODCUTTING;

pub fn register(r: &mut Registry) {
    r.block(&BARREL)
        .inventory(1)
        .display_slot("content", 0)
        .display_anchor("content", DisplayAnchor::new([8.0, 3.0, 4.0]).rotated([90.0, 0.0, 0.0]))
        .display_fill(
            "content",
            FillStack {
                max_models: 24,
                rounding: FillRounding::Ceil,
                min_nonempty: 1,
                cap_by_max_stack: true,
                step: StackStep::new(
                    /* translation */ [0.0, 0.03, 0.0],
                    /* rotation */    [0.0, 0.0, 0.0],
                    /* scale */       1.0,
                ).rotation_factor([0.0, 0.0, -180.0], [0.0, 0.0, 180.0]),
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
            let player = u.player();

            // Sneak + right click: only toggle the lid.
            if u.sneaking() {
                w.prop_cycle(pos, "open");
                return true;
            }

            let barrel = w.inventory(pos);
            if barrel.is_empty() {
                return false;
            }

            let player_inv = w.inventory(player);
            let selected = w.selected_slot(player);
            let held = player_inv.get(selected);

            if !held.is_empty() {
                // Insert one item from the held stack.
                let one = ItemStack { count: 1, ..held };
                if !barrel.insert(one).is_empty() {
                    return false; // no room
                }
                player_inv.set(selected, held.shrink(1));
                true
            } else {
                // Empty hand: take one item from the first non-empty barrel slot.
                for slot in 0..barrel.len() {
                    let stack = barrel.get(slot);
                    if stack.is_empty() {
                        continue;
                    }

                    let one = ItemStack { count: 1, ..stack };
                    player_inv.set(selected, one);
                    barrel.set(slot, stack.shrink(1));
                    return true;
                }
                false
            }
        })
        .tab(&crate::tabs::FUNCTIONAL);
}
