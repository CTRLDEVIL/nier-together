use kindred_hook::overlay::{OverlayConfig, install_when_renderer_ready as install_overlay};
use replicant_game::build::SUPPORTED_PE_IDENTITIES;
use replicant_game::crash_probe::OurActor;

use crate::actions;
use crate::build_gate::VerifiedBuild;
use crate::game_hooks;
use crate::net;
use crate::overlay::replicant_overlay::ReplicantOverlay;

const REPLICANT_OVERLAY: OverlayConfig<ReplicantOverlay> = OverlayConfig {
    supported_builds: &SUPPORTED_PE_IDENTITIES,
    on_build_verified: start_replicant_hooks,
    make_game: ReplicantOverlay::new,
};

pub fn install_when_renderer_ready() {
    kindred_hook::crash_log::register_probe(replicant_game::crash_probe::mesh_update_list_lines);
    kindred_hook::crash_log::register_probe(
        replicant_game::crash_probe::pppi_probe_set_update_lines,
    );
    kindred_hook::crash_log::register_probe(replicant_game::crash_probe::book_companion_call_lines);
    kindred_hook::crash_log::register_probe(replicant_game::crash_probe::anim_layer_pose_lines);
    replicant_game::crash_probe::set_our_actor_source(our_actors);
    install_overlay(&REPLICANT_OVERLAY);
}

fn our_actors() -> Vec<OurActor> {
    let puppets = crate::puppet::puppet_actors_for_crash_probe();
    let powers = crate::puppet::power_actor_addresses();
    let copies = crate::enemies::enemy_copy_actors_for_crash_probe();
    puppets
        .into_iter()
        .chain(powers.into_iter().map(|actor| ("a partner power", actor)))
        .chain(copies.into_iter().map(|actor| ("an enemy copy", actor)))
        .map(|(label, address)| OurActor { label, address })
        .collect()
}

fn start_replicant_hooks(build: VerifiedBuild) {
    actions::install(build);
    game_hooks::install(build);
    net::start_auto();
}
