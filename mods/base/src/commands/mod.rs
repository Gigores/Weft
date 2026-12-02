mod attribute;
mod waypoints;

use weft_sdk::*;

pub fn register(r: &mut Registry) {
    attribute::register(r);
    waypoints::register(r);

    r.command("fill", "<start:pos> <end:pos> <block:block>", |cmd: &mut ServerCommand| {
        let start = cmd.pos("start").unwrap();
        let end = cmd.pos("end").unwrap();

        let x = start.x - end.x;
        let y = start.y - end.y;
        let z = start.z - end.z;
        let total_area = x.max(-x) * y.max(-y) * z.max(-z);

        if total_area > 1_000_000.0 {
            cmd.reply("command.base.fill.too_large", &[Arg::Int(total_area as i64)]);
            return;
        }

        cmd.world()
            .fill(Shape::cuboid(start, end), cmd.id("block").unwrap());

        cmd.reply("command.base.fill", &[Arg::Int(total_area as i64)]);
    });
}
