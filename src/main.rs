use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    time::Duration,
};

use bevy::prelude::*;
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};
use lightyear::{
    connection::host::HostClient,
    netcode::{NetcodeClient, NetcodeServer},
    prelude::{
        server::{ClientOf, NetcodeConfig, ServerUdpIo, Start},
        *,
    },
};
use serde::{Deserialize, Serialize};

const SERVER_ADDRESS: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 5888);
const LOCAL_SERVER_PRIVATE_KEY: [u8; 32] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

fn main() {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins);

    app.add_plugins(lightyear::prelude::client::ClientPlugins::default());
    app.add_plugins(lightyear::prelude::server::ServerPlugins::default());

    app.add_plugins(EguiPlugin::default())
        .add_plugins(WorldInspectorPlugin::new());

    app.add_plugins(ProtocolPlugin);

    app.add_systems(Startup, start_server);
    app.add_systems(Startup, start_client.after(start_server));

    app.add_observer(handle_new_client);
    app.add_observer(handle_new_connection);

    app.run();
}

#[derive(Component, Serialize, Deserialize, PartialEq)]
pub struct Player;

pub struct ProtocolPlugin;

impl Plugin for ProtocolPlugin {
    fn build(&self, app: &mut App) {
        app.register_component::<Player>();
    }
}

pub fn start_server(mut commands: Commands) {
    let server = commands
        .spawn((
            NetcodeServer::new(NetcodeConfig::default()),
            LocalAddr(SERVER_ADDRESS),
            ServerUdpIo::default(),
            Name::new("Server"),
        ))
        .id();

    commands.trigger(Start { entity: server });
}

pub fn start_client(mut commands: Commands) {
    commands.spawn((Camera2d::default()));

    let client = commands
        .spawn((
            Name::new("Client"),
            Client::default(),
            LocalAddr(SocketAddr::new(Ipv6Addr::UNSPECIFIED.into(), 0)),
            PeerAddr(SERVER_ADDRESS),
            Link::new(None),
            ReplicationReceiver::default(),
            UdpIo::default(),
        ))
        .id();

    commands.entity(client).insert(
        NetcodeClient::new(
            Authentication::Manual {
                server_addr: SERVER_ADDRESS,
                client_id: 0,
                protocol_id: 0,
                private_key: LOCAL_SERVER_PRIVATE_KEY,
            },
            lightyear::prelude::client::NetcodeConfig::default(),
        )
        .unwrap(),
    );
    info!("TRIGGERING CONNECT");
    commands.trigger(Connect { entity: client });
}

fn handle_new_connection(trigger: On<Add, LinkOf>, mut commands: Commands) {
    commands.entity(trigger.entity).insert((
        ReplicationSender::new(
            Duration::from_millis(100),
            SendUpdatesMode::SinceLastAck,
            false,
        ),
        Name::from("Client"),
    ));
}

fn handle_new_client(
    trigger: On<Add, Connected>,
    clients_query: Query<(Entity, &RemoteId), With<ClientOf>>,
    mut commands: Commands,
    host_client_query: Query<Entity, With<HostClient>>,
) {
    if let Ok((entity_from_query, remote_id)) = clients_query.get(trigger.entity) {
        info!(
            "Count of entities with HostClient?: {}",
            host_client_query.count()
        );

        for host_client_query2 in host_client_query {
            info!("Found Entity with HostClient: {}", host_client_query2);
        }

        let client_id = remote_id.0;
        info!(
            "Spawning player for fully connected Client entity: {} | \
             client_id: {}",
            trigger.entity, client_id
        );

        commands.spawn((
            Replicate::to_clients(NetworkTarget::All),
            Name::new("Player"),
            Player,
        ));
    }
}
