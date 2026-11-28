use std::sync::Arc;

use kindred_launcher::two_copies::{CopyLink, TwoCopiesSpec, TwoCopyPorts, open_linked_pair};
use kindred_net::LoopbackNetwork;

use crate::app::{NetForms, NierLauncher};
use crate::net::{LauncherCore, LauncherNet};
use nt_launcher_core::TransportFactory;

pub struct LinkedCore(pub Arc<LauncherCore>);

impl CopyLink for LinkedCore {
    fn host_ticket(&mut self) -> Result<String, String> {
        self.0.host().map_err(|error| error.to_string())
    }

    fn join_ticket(&mut self, ticket: &str) -> Result<(), String> {
        self.0.join(ticket).map_err(|error| error.to_string())
    }

    fn game_port(&self) -> u16 {
        self.0.link_port()
    }
}

pub fn open_linked_cores(
    launcher: &mut NierLauncher,
    spec: &TwoCopiesSpec,
) -> Result<TwoCopyPorts, String> {
    let profile = launcher.profile;
    let pair = open_linked_pair(spec, |network, name| {
        LauncherCore::for_game(profile, name, loopback_factory(network))
            .map(|core| LinkedCore(Arc::new(core)))
            .map_err(|error| error.to_string())
    })?;
    for old in [
        launcher.session.core.take(),
        launcher.session.guest_core.take(),
    ]
    .into_iter()
    .flatten()
    {
        old.shutdown();
    }
    launcher.session.link_port = Some(pair.ports.host);
    launcher.session.core = Some(pair.host.0);
    launcher.session.guest_core = Some(pair.guest.0);
    Ok(pair.ports)
}

pub fn adopt_host_core_in_forms(launcher: &NierLauncher, forms: &mut NetForms) {
    if let Some(core) = &launcher.session.core {
        forms.net = core.clone();
    }
}

fn loopback_factory(network: &LoopbackNetwork) -> TransportFactory {
    let network = network.clone();
    Arc::new(move || Ok(Box::new(network.endpoint()) as Box<dyn kindred_net::Transport>))
}
