//! Bibliocraft Legacy for Horizon — the SDK package (mod API 0.2).
//!
//! Slice 1 carried four plain furniture blocks as content only: the oak bookcase, the oak shelf,
//! the black oak seat and the desk bell. Slice 2 makes the two storage blocks real: the bookcase
//! is a 16-slot bookcase whose redstone books answer a comparator and whose books feed an
//! enchanting table, the shelf a 4-slot shelf, both with a content menu, hopper access on every
//! face and contents that survive being broken. This file is the one `impl Hooks`; the rules are
//! in [`runtime`] (pure, `cargo test`) and the game glue — the two block entities, their Parts,
//! the comparator cache and the dropped-contents payload — is in [`support`].
use mod_api::{
    self, BlockDropsEvent, Flow, Hooks, HostSide, LevelHost, LevelTickPostEvent,
    PlayLevelSoundAtPositionEvent, PlayerContainerCloseEvent, PlayerContainerOpenEvent,
    RegisterCommandsEvent, Registrar, RegistrationContext, RightClickBlockEvent,
    RunModCommandEvent, ServerHost,
};

pub mod printing;
pub mod runtime;
pub mod support;

/// The mod keeps no state of its own: one instance serves every hook, and anything that must
/// outlive a call lives in [`support`]'s shared state.
#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare what the game answers for the bookcase and the shelf: one block-entity type each,
    /// the Part that answers their moments, and the 16-slot and 4-slot containers with the
    /// content menus each block opens.
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        support::declare(r);
    }

    /// A click on a bookcase or shelf opens its content menu (`Player.openMenu`), the route a
    /// mod block's menu takes at this pin (`support::right_click_block`).
    fn right_click_block(&self, host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
        support::right_click_block(host, event)
    }

    /// After a level's tick pass, tell the neighbours of a bookcase whose comparator answer
    /// changed to read it again (`Level.updateNeighbourForOutputSignal`).
    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        support::level_tick_post(host, event);
    }

    /// `/bibliocraft bell`, `/bibliocraft clock` and `/bibliocraft typewriter` -
    /// the readouts' registrations.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        support::declare_bell_command(event);
        support::declare_clock_command(event);
        support::declare_typewriter_command(event);
        support::declare_label_command(event);
        support::declare_sign_command(event);
        support::declare_clipboard_command(event);
        printing::declare_command(event);
    }

    /// Answer the readout commands.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let flow = support::run_bell_command(host, event);
        if !matches!(flow, Flow::Continue) {
            return flow;
        }
        let flow = support::run_clock_command(host, event);
        if !matches!(flow, Flow::Continue) {
            return flow;
        }
        let flow = support::run_typewriter_command(host, event);
        if !matches!(flow, Flow::Continue) {
            return flow;
        }
        let flow = support::run_label_command(host, event);
        if !matches!(flow, Flow::Continue) {
            return flow;
        }
        let flow = support::run_sign_command(host, event);
        if !matches!(flow, Flow::Continue) {
            return flow;
        }
        let flow = support::run_clipboard_command(host, event);
        if !matches!(flow, Flow::Continue) {
            return flow;
        }
        printing::run_command(host, event)
    }

    /// A clipboard broken: the content its block entity holds goes with the
    /// dropped item (`ClipboardBlockEntity`'s implicit component).
    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        support::block_drops(level, event)
    }

    /// A cookie jar's menu opened: write its `open` state (`CookieJarBlockEntity`'s
    /// opener counter).
    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        support::player_container_open(host, event);
    }

    /// A cookie jar's menu closed: clear its `open` state once the last opener leaves.
    fn player_container_close(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerCloseEvent<'_>,
    ) {
        support::player_container_close(host, event);
    }

    /// Count this mod's own desk-bell rings as they go out (the sensor the
    /// readout reads back; it never alters a sound).
    fn play_level_sound_at_position(
        &self,
        host: HostSide<'_>,
        event: &mut PlayLevelSoundAtPositionEvent<'_>,
    ) -> Flow {
        support::play_level_sound_at_position(host, event)
    }
}

#[cfg(test)]
mod tests {
    use crate::Mod;

    /// The engine refuses a package whose Parts it cannot attach, and prints why. This runs this
    /// package's own `register` through the SDK's registration path, so the assertion is the
    /// engine's own verdict rather than ours.
    #[test]
    fn the_engine_accepts_every_part_of_this_package() {
        let category = |_: &str| false;
        let position = |_: &str| None;
        let schema = mod_api::__private::RuleSchema {
            category: &category,
            position: &position,
            rule_count: 0,
        };
        let mods = vec![mod_api::ModEntry::new("bibliocraft", Box::new(Mod))];
        let refused =
            mod_api::__private::install_parts(&mods, &schema, |_: &mod_api::DimensionSettings| {
                false
            });
        assert!(
            refused.is_ok(),
            "the engine refuses this package: {refused:?}"
        );
    }
}
