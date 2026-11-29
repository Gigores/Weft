use base_api::blocks::*;
use base_api::menus::SIGN;
use weft_sdk::*;

pub fn register(r: &mut Registry) {
    r.menu(&SIGN);
    for (block, family) in [(&OAK_SIGN, "oak"), (&BIRCH_SIGN, "birch"), (&SPRUCE_SIGN, "spruce")] {
        r.block(block)
            .texture(&format!("planks_{}", family))
            .sound_group("wood")
            .hardness(1.0)
            .liquid_walls(&[])
            .shares_cell_with("#water")
            .mined_by("axe", tool_tier::HAND)
            .tab(&crate::tabs::FUNCTIONAL)
            .facing(Facings::HORIZONTAL, Toward::Player)
            .prop("mount", ["floor", "wall"])
            .placement(|place, p| {
                if place.face().horizontal() {
                    p.set("mount", "wall");
                    p.set("facing", place.face().name());
                }
            })
            .states(|p, s| {
                if p.is("mount", "wall") {
                    s.needs(Dir::South, "")
                        .sign_surface([8.0, 10.0, 14.0], [15.0, 6.72], Dir::North)
                        .model_box([0.0, 6.0, 14.0], [16.0, 14.0, 16.0])
                } else {
                    s.needs(Dir::Down, "")
                        .sign_surface([8.0, 10.0, 7.0], [15.0, 6.72], Dir::North)
                        .model_box([7.0, 0.0, 7.0], [9.0, 6.0, 9.0])
                        .model_box([0.0, 6.0, 7.0], [16.0, 14.0, 9.0])
                }
            })
            .writable_sign()
            .opens(&SIGN);
        r.shaped(&base_api::recipes::CRAFTING,
            &format!("{}_sign", family), 3,
            &[
                "ppp",
                "ppp",
                " s ",
            ],
            &[
                ('p', &format!("{}_planks", family)),
                ('s', "stick"),
        ]);
    }
}
