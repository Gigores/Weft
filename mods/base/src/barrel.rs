use weft_sdk::*;

pub use base_api::blocks::BARREL;
// pub use base_api::recipes::WOODCUTTING;

pub fn register(r: &mut Registry) {
    r.block(&BARREL)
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
                    ]
                ).model_box_faces(
                    [0.0, 3.0, 0.0],
                    [3.0, 16.0, 16.0],
                    [
                        ("", UV_FROM_BOX),
                        ("barrel_inside", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                    ]
                ).model_box_faces(
                    [13.0, 3.0, 0.0],
                    [16.0, 16.0, 16.0],
                    [
                        ("barrel_inside", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                    ]
                ).model_box_faces(
                    [3.0, 3.0, 0.0],
                    [13.0, 16.0, 3.0],
                    [
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("barrel_inside", UV_FROM_BOX),
                    ]
                ).model_box_faces(
                    [3.0, 3.0, 13.0],
                    [13.0, 16.0, 16.0],
                    [
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                        ("barrel_inside", UV_FROM_BOX),
                        ("", UV_FROM_BOX),
                    ]
                )
            } else {
                s.sides("barrel_side")
                    .top("barrel_top")
                    .bottom("barrel_bottom")
            }
        })
        .on_use(|u| {
            u.world().prop_cycle(u.pos(), "open");
            true
        })
        .tab(&crate::tabs::FUNCTIONAL);
}
