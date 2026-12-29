//! VH04, VH05: what the running `sammy-http` holds open, read from the process's socket table at
//! each step of a run with every kind of call. It holds one listening TCP socket, at the address
//! given; the only others of the network are the connections it accepted there. A sample, not a
//! trace: spec 013's trace is the other evidence.

#![cfg(target_os = "linux")]

mod harness;

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddrV4};

use harness::{World, read, request, search};
use serde_json::json;

const LISTEN: &str = "0A";
const ESTABLISHED: &str = "01";
const CLOSE_WAIT: &str = "08";
const FIN_WAIT1: &str = "04";
const FIN_WAIT2: &str = "05";
const LAST_ACK: &str = "09";

fn address(written: &str) -> SocketAddrV4 {
    let (host, port) = written.split_once(':').expect("host and port");
    let host = u32::from_str_radix(host, 16).expect("hexadecimal");
    SocketAddrV4::new(
        Ipv4Addr::from(host.to_le_bytes()),
        u16::from_str_radix(port, 16).expect("hexadecimal"),
    )
}

/// The process's sockets of the network: local address, remote address and state. A socket in
/// no table the kernel gives for these families is a failure.
fn network_sockets(process: u32) -> Vec<(SocketAddrV4, SocketAddrV4, String)> {
    let root = format!("/proc/{process}");
    let held = || -> Vec<String> {
        std::fs::read_dir(format!("{root}/fd"))
            .expect("the descriptors")
            .filter_map(|entry| std::fs::read_link(entry.ok()?.path()).ok())
            .filter_map(|link| {
                let link = link.to_string_lossy();
                Some(link.strip_prefix("socket:[")?.strip_suffix(']')?.to_owned())
            })
            .collect()
    };
    let table =
        |name: &str| std::fs::read_to_string(format!("{root}/net/{name}")).unwrap_or_default();
    let before = held();
    let local: Vec<String> = table("unix")
        .lines()
        .filter_map(|line| line.split_whitespace().nth(6).map(str::to_owned))
        .collect();
    let tcp: BTreeMap<String, (SocketAddrV4, SocketAddrV4, String)> = table("tcp")
        .lines()
        .skip(1)
        .map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            (
                fields[9].to_owned(),
                (address(fields[1]), address(fields[2]), fields[3].to_owned()),
            )
        })
        .collect();
    let after = held();
    before
        .iter()
        // One closed while the tables were read is not mistaken for one of another kind.
        .filter(|inode| after.contains(inode) && !local.contains(inode))
        .map(|inode| {
            tcp.get(inode)
                .cloned()
                .unwrap_or_else(|| panic!("socket {inode} is neither local nor IPv4 TCP"))
        })
        .collect()
}

#[test]
fn vh04_vh05_one_listener_and_no_connection_outward() {
    // The check can see a socket that is neither.
    let udp = std::net::UdpSocket::bind("127.0.0.1:0").expect("a socket");
    let seen = std::panic::catch_unwind(|| network_sockets(std::process::id()));
    assert!(seen.is_err(), "a UDP socket was not seen");
    drop(udp);

    let mut world = World::start();
    let listen = match world.http.address {
        std::net::SocketAddr::V4(address) => address,
        other => panic!("{other}"),
    };
    let process = world.http.id();
    let look = |step: &str, least_accepted: usize| {
        let sockets = network_sockets(process);
        let listening: Vec<_> = sockets.iter().filter(|s| s.2 == LISTEN).collect();
        assert_eq!(listening.len(), 1, "{step}: {sockets:?}");
        assert_eq!(listening[0].0, listen, "{step}");
        let mut accepted = 0;
        for (local, remote, state) in sockets.iter().filter(|s| s.2 != LISTEN) {
            assert_eq!(*local, listen, "{step}: a connection not accepted there");
            assert!(remote.ip().is_loopback(), "{step}: {remote}");
            assert!(
                [ESTABLISHED, CLOSE_WAIT, FIN_WAIT1, FIN_WAIT2, LAST_ACK].contains(&state.as_str()),
                "{step}: {state}"
            );
            accepted += 1;
        }
        assert!(accepted >= least_accepted, "{step}: {sockets:?}");
    };
    look("at the start", 0);
    assert_eq!(
        world
            .send(&request("1", "server/discover", &json!({})))
            .status,
        200
    );
    assert_eq!(
        world.send(&request("1", "tools/list", &json!({}))).status,
        200
    );
    assert_eq!(world.send(&search()).status, 200);
    look("after calls", 0);
    assert_eq!(
        world
            .post(&search())
            .add("Origin", "http://a.test")
            .send()
            .status,
        403
    );
    assert_eq!(
        world.post(&search()).without("Authorization").send().status,
        401
    );
    look("after refusals", 0);
    let mut waiting = world.post(&read()).start();
    let (id, _) = world.owner.pending();
    // The connection that waits is the one accepted.
    look("while a read waits", 1);
    world.owner.approve(&id);
    waiting.response().expect("an answer").reply();
    look("after the read", 0);
}
