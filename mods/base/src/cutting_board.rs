use weft_sdk::*;

pub use base_api::blocks::CUTTING_BOARD;
pub use base_api::recipes::CUTTING;

pub fn register(r: &mut Registry) {
    let fill = FillStack {
        max_models: 4,
        rounding: FillRounding::Ceil,
        min_nonempty: 1,
        cap_by_max_stack: true,
        step: StackStep::new(/* translation */ [0.0, 0.03, 0.0], /* rotation */ [0.0, 0.0, 0.0], /* scale */ 1.0)
            .rotation_factor([0.0, 0.0, -180.0], [0.0, 0.0, 180.0]),
    };
    r.block(&CUTTING_BOARD)
        .inventory(2)
        .pull_items(
            PullItems::new()
                .area([1.0 / 16.0, 1.0 / 16.0, 2.0 / 16.0], [15.0 / 16.0, 8.0 / 16.0, 14.0 / 16.0])
                .slot(0)
                .into_inventory(),
        )
        .on_use(use_cutting_board)
        .facing(Facings::HORIZONTAL, Toward::Player)
        .needs_below("")
        .display_slot("input", 0)
        .display_slot("output", 1)
        .display_anchor("input", DisplayAnchor::new([10.0, 1.5, 4.0]).rotated([90.0, 0.0, 0.0]))
        .display_anchor("output", DisplayAnchor::new([4.0, 1.5, 4.0]).rotated([90.0, 0.0, 0.0]))
        .display_fill("input", fill.clone())
        .display_fill("output", fill.clone())
        .model_box_faces(
            [1.0, 0.0, 2.0],
            [15.0, 1.0, 14.0],
            [
                ("cutting_board", [1.0, 1.0, 13.0, 1.0]),
                ("cutting_board", [1.0, 14.0, 13.0, 14.0]),
                ("", UV_NO_FACE),
                ("cutting_board", [1.0, 2.0, 15.0, 14.0]),
                ("cutting_board", [1.0, 13.0, 15.0, 13.0]),
                ("cutting_board", [1.0, 2.0, 15.0, 2.0]),
            ],
        )
        .tab(&crate::tabs::FUNCTIONAL);
    r.recipe_kind(&CUTTING)
        .inputs(1, 1)
        .outputs(1, 1)
        .station(&CUTTING_BOARD);
}

fn use_cutting_board(u: &mut Use) -> bool {
    let w = u.world();
    let pos = u.pos();
    let player = u.player();
    let board = w.inventory(pos);

    let player_inv = w.inventory(player);
    let selected = w.selected_slot(player);
    let held = player_inv.get(selected);

    if item_has_tag(held.item, "knife") {
        let input = board.get(0);
        if input.is_empty() {
            return false;
        }

        let Some((out, _)) = recipe_process(&CUTTING, input.item) else {
            return false;
        };

        let output = board.get(1);
        if output.room_for(out) < 1 {
            return false;
        }

        board.set(1, output.merged(out, 1));
        board.set(0, input.shrink(1));
        player_inv.set(selected, held.add_wear(1));
        return true;
    }

    // Take from only one slot per click: output first, otherwise input.
    for slot in [1, 0] {
        let stack = board.get(slot);
        if stack.is_empty() {
            continue;
        }
        let left = player_inv.insert(stack);
        if left != stack {
            board.set(slot, left);
            return true;
        }
        return false;
    }
    false
}
