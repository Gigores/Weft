//! Standard block item pulling: dropped stacks inside a rule's local area move into the
//! block's inventory.

use glam::DVec3;
use weft_abi::{self as abi, ItemStack, shape_kind};

use super::dim::Dim;
use super::holder::{self, At, Inv};
use crate::conditions::Ask;
use crate::content::Content;

impl Dim {
    pub(super) fn pull_items(&mut self, c: &'static Content) {
        let blocks: Vec<u64> = self
            .entities
            .blocks
            .iter()
            .filter(|(_, b)| {
                c.game
                    .block_data
                    .get(&b.kind)
                    .is_some_and(|d| !d.pulls.is_empty())
            })
            .map(|(&id, _)| id)
            .collect();

        for block_id in blocks {
            let Some((block, part)) = self.block_part(block_id, c) else { continue };
            let Some(data) = c.game.block_data.get(&block.kind) else { continue };
            let state = &c.states[part.state as usize];
            let place = self.space_pose(block.frame);
            let center = block.center();
            let center_world = place.to_world(center);

            for pull in &data.pulls {
                if pull.every > 1 && (self.time.wrapping_add(block_id)) % u64::from(pull.every) != 0 {
                    continue;
                }
                if !pull.condition.is_empty() {
                    let ask = Ask { pos: center_world, state: part.state, ..Ask::default() };
                    let holds = c
                        .condition(&pull.condition)
                        .is_some_and(|e| crate::conditions::holds_server(self, block.frame, c, &e, &ask));
                    if !holds {
                        continue;
                    }
                }

                let (lo, hi) = state.turn.bounds(pull.min, pull.max, 1.0);
                let base = block.cell.as_dvec3();
                let min = base + DVec3::new(f64::from(lo[0]), f64::from(lo[1]), f64::from(lo[2]));
                let max = base + DVec3::new(f64::from(hi[0]), f64::from(hi[1]), f64::from(hi[2]));
                let step = abi::ShapeStep {
                    kind: shape_kind::BOX,
                    v: [min.x, min.y, min.z, max.x, max.y, max.z, 0.0, 0.0],
                    ..abi::ShapeStep::DEFAULT
                };
                let Some(shape) = crate::shape::Shape::from_abi(&[step]) else { continue };

                let mut items = self
                    .entities
                    .within(c, &place, &shape, c.game.item_kind, abi::entity_filter::TOUCHING);
                items.sort_unstable_by(|&a, &b| {
                    let da = self
                        .entities
                        .get(a)
                        .map_or(f64::INFINITY, |e| e.pos.distance_squared(center_world));
                    let db = self
                        .entities
                        .get(b)
                        .map_or(f64::INFINITY, |e| e.pos.distance_squared(center_world));
                    da.total_cmp(&db).then_with(|| a.cmp(&b))
                });

                let mut pulled: u32 = 0;
                let budget = if pull.amount == 0 { u32::MAX } else { pull.amount };
                for item_id in items {
                    if pulled >= budget {
                        break;
                    }
                    let drop = Inv::own(At::Entity(item_id));
                    let stack = holder::get(self, c, drop, 0);
                    if stack.is_empty() || !accepts(c, pull, stack.item) {
                        continue;
                    }
                    let want = stack.count.min(budget.saturating_sub(pulled));
                    let moving = ItemStack { count: want, ..stack };
                    let before = (pull.require_all != 0)
                        .then(|| self.entities.inventories.get(&block_id).cloned())
                        .flatten();
                    let left = insert_into_slots(self, c, block_id, moving, &pull.slots);
                    if left.count == moving.count {
                        continue;
                    }
                    if pull.require_all != 0 && !left.is_empty() {
                        if let Some(before) = before {
                            self.entities.inventories.insert(block_id, before);
                            self.entities.dirty_inv.insert(block_id);
                        }
                        continue;
                    }
                    let inserted = moving.count - left.count;
                    pulled = pulled.saturating_add(inserted);
                    let remaining =
                        if inserted >= stack.count { ItemStack::EMPTY } else { ItemStack { count: stack.count - inserted, ..stack } };
                    holder::set(self, c, drop, 0, remaining);
                }
            }
        }
    }
}

fn insert_into_slots(d: &mut Dim, c: &Content, block_id: u64, stack: ItemStack, slots: &[u32]) -> ItemStack {
    let Some(list) = d.entities.inventories.get_mut(&block_id) else { return stack };
    let allowed: Vec<usize> = if slots.is_empty() {
        (0..list.len()).collect()
    } else {
        let mut out = Vec::new();
        for &slot in slots {
            let slot = slot as usize;
            if slot < list.len() && !out.contains(&slot) {
                out.push(slot);
            }
        }
        out
    };
    if allowed.is_empty() {
        return stack;
    }
    let max = c.max_stack(&stack);
    let rest = crate::stack::insert_into(
        stack,
        allowed.iter().copied(),
        |i, value| {
            if let Some(value) = value {
                list[i] = value;
            }
            list[i]
        },
        |_, _| max,
    );
    if rest != stack {
        d.entities.dirty_inv.insert(block_id);
    }
    rest
}

fn accepts(c: &Content, pull: &abi::BlockPull, item: u32) -> bool {
    if pull.filter.is_empty() {
        return true;
    }
    if let Some(tag) = pull.filter.strip_prefix('#') {
        return c
            .components
            .id(tag)
            .is_some_and(|tag| c.components.has(crate::components::ITEM, item, tag));
    }
    c.game
        .catalog
        .find(weft_abi::entry_kind::ITEM, &pull.filter)
        == Some(item)
}
