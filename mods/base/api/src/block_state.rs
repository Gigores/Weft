//! Block states that last for a while: water, fertilizer, and anything else a block can hold
//! temporarily. Each state has its own component and expiry event, so refreshing one never
//! changes another's timer.

use weft_sdk::*;

use crate::components::{Until, WATERED};
use crate::events::WATER_EXPIRED;

/// One expiring block state, its saved component and its expiry event paired together.
#[derive(Clone, Copy)]
pub struct BlockState {
    comp: &'static Component<Until>,
    expired: &'static Event<[i32; 3]>,
}

impl BlockState {
    pub const fn new(comp: &'static Component<Until>, expired: &'static Event<[i32; 3]>) -> Self {
        BlockState { comp, expired }
    }

    /// Give `pos` this state for `ticks`, refreshing any time it already had left.
    pub fn grant(&self, w: &World, pos: BlockPos, ticks: u32) {
        w.set_component(Holder::block(pos), self.comp, Until { at: w.game_time() + ticks as u64 });
        w.timer(Holder::block(pos), ticks, self.expired, [pos.x, pos.y, pos.z]);
    }

    /// Whether this state is active at `pos`. Uses the absolute expiry, so a delayed timer
    /// can't keep an already-ended state alive.
    pub fn active(&self, w: &World, pos: BlockPos) -> bool {
        w.component(Holder::block(pos), self.comp)
            .is_some_and(|u| w.game_time() < u.at)
    }

    /// Handle this state's expiry events. `on_expire` clears whatever the state shows (a block
    /// property, a tag, a look); the component is cleared first.
    pub fn on_expire(self, r: &mut Registry, on_expire: impl Fn(&World, BlockPos) + Send + Sync + 'static) {
        r.on_event(self.expired, move |b| {
            let w = b.world();
            for p in b.iter() {
                let pos = BlockPos::new(p[0], p[1], p[2]);
                let Some(u) = w.component(Holder::block(pos), self.comp) else { continue };
                let now = w.game_time();
                if now < u.at {
                    // A newer application happened: wait for that one instead.
                    w.timer(Holder::block(pos), (u.at - now).min(u32::MAX as u64) as u32, self.expired, *p);
                    continue;
                }
                w.set_component(Holder::block(pos), self.comp, Until { at: 0 });
                on_expire(&w, pos);
            }
        });
    }
}

/// A condition with a state name in parentheses: `base:block_state_active(watered)`.
pub static BLOCK_STATE_ACTIVE: Condition = Condition::named("base:block_state_active");

/// Farmland's watering. The expiry event is its own, so watering can never touch another state.
pub static WATERED_STATE: BlockState = BlockState::new(&WATERED, &WATER_EXPIRED);
