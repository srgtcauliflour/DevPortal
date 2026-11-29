#![cfg(target_os = "linux")]

use base64::{engine::general_purpose::STANDARD, Engine as _};
use boringtun::{
    noise::{Tunn, TunnResult},
    x25519::{PublicKey, StaticSecret},
};
use std::{
    io::{self, Write},
    net::{SocketAddr, UdpSocket},
    process::{Child, Command, ExitStatus, Output, Stdio},
    time::{Duration, Instant},
};
use uuid::Uuid;

const PEER_ADDR: &str = "198.18.10.2";
const HOST_ADDR: &str = "198.18.10.1";
const WG_PORT: &str = "51820";
const SESSION_SECONDS: u64 = 190;
const PACKET_INTERVAL: Duration = Duration::from_millis(250);

struct TestNetwork {
    namespace: String,
    host_veth: String,
    key_file: String,
}

impl Drop for TestNetwork {
    fn drop(&mut self) {
        let _ = Command::new("sudo")
            .args(["ip", "link", "del", self.host_veth.as_str()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = Command::new("sudo")
            .args(["ip", "netns", "del", self.namespace.as_str()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = Command::new("sudo")
            .args(["rm", "-f", self.key_file.as_str()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

struct ManagedChild(Option<Child>);

impl ManagedChild {
    fn new(child: Child) -> Self {
        Self(Some(child))
    }

    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.0.as_mut().expect("child already consumed").try_wait()
    }

    fn finish(mut self) -> io::Result<Output> {
        self.0
            .take()
            .expect("child already consumed")
            .wait_with_output()
    }
}

impl Drop for ManagedChild {
    fn drop(&mut self) {
        if let Some(child) = self.0.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn sudo(args: &[String]) -> String {
    let output = Command::new("sudo")
        .args(args)
        .output()
        .unwrap_or_else(|error| panic!("failed to start sudo: {error}"));
    assert!(
        output.status.success(),
        "sudo {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn sudo_with_input(args: &[String], input: &[u8]) {
    let mut child = Command::new("sudo")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("failed to start sudo: {error}"));
    child
        .stdin
        .take()
        .expect("sudo stdin")
        .write_all(input)
        .expect("write root-owned test key");
    let output = child.wait_with_output().expect("wait for sudo");
    assert!(
        output.status.success(),
        "sudo {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn ip(args: &[&str]) -> Vec<String> {
    args.iter().map(|value| (*value).to_owned()).collect()
}

fn in_namespace(namespace: &str, args: &[&str]) -> Vec<String> {
    let mut values = vec![
        "ip".to_owned(),
        "netns".to_owned(),
        "exec".to_owned(),
        namespace.to_owned(),
    ];
    values.extend(args.iter().map(|value| (*value).to_owned()));
    values
}

fn create_test_network() -> (TestNetwork, StaticSecret, StaticSecret) {
    assert!(
        std::env::var_os("DEVPORTAL_WG_INTEROP").is_some(),
        "set DEVPORTAL_WG_INTEROP=1 to run the privileged Linux kernel interoperability test"
    );

    let id = Uuid::new_v4().simple().to_string();
    let namespace = format!("devportal-{}", &id[..8]);
    let host_veth = format!("dph{}", &id[..8]);
    let peer_veth = format!("dpp{}", &id[..8]);
    let key_file = std::env::temp_dir()
        .join(format!("devportal-wg-{}-key", &id[..8]))
        .to_string_lossy()
        .into_owned();

    let network = TestNetwork {
        namespace,
        host_veth,
        key_file,
    };

    // Deterministic keys are confined to this disposable integration test.
    let desktop_secret = StaticSecret::from([0x44; 32]);
    let iphone_secret = StaticSecret::from([0x22; 32]);
    let iphone_public = PublicKey::from(&iphone_secret);

    let key_contents = format!("{}\n", STANDARD.encode(desktop_secret.to_bytes()));
    sudo_with_input(&ip(&["tee", &network.key_file]), key_contents.as_bytes());
    sudo(&ip(&["chmod", "600", &network.key_file]));

    sudo(&ip(&["modprobe", "wireguard"]));
    sudo(&ip(&["ip", "netns", "add", &network.namespace]));
    sudo(&ip(&[
        "ip",
        "link",
        "add",
        &network.host_veth,
        "type",
        "veth",
        "peer",
        "name",
        &peer_veth,
    ]));
    sudo(&ip(&[
        "ip",
        "link",
        "set",
        &peer_veth,
        "netns",
        &network.namespace,
    ]));
    sudo(&ip(&[
        "ip",
        "address",
        "add",
        "198.18.10.1/24",
        "dev",
        &network.host_veth,
    ]));
    sudo(&ip(&["ip", "link", "set", &network.host_veth, "up"]));
    sudo(&in_namespace(
        &network.namespace,
        &["ip", "link", "set", "lo", "up"],
    ));
    sudo(&in_namespace(
        &network.namespace,
        &["ip", "address", "add", "198.18.10.2/24", "dev", &peer_veth],
    ));
    sudo(&in_namespace(
        &network.namespace,
        &["ip", "link", "set", &peer_veth, "up"],
    ));
    sudo(&in_namespace(
        &network.namespace,
        &["ip", "link", "add", "wg0", "type", "wireguard"],
    ));

    let peer_key = STANDARD.encode(iphone_public.as_bytes());
    sudo(&in_namespace(
        &network.namespace,
        &[
            "wg",
            "set",
            "wg0",
            "private-key",
            &network.key_file,
            "listen-port",
            WG_PORT,
            "peer",
            &peer_key,
            "allowed-ips",
            "10.77.0.2/32",
            "persistent-keepalive",
            "25",
        ],
    ));
    sudo(&in_namespace(
        &network.namespace,
        &["ip", "address", "add", "10.77.0.1/24", "dev", "wg0"],
    ));
    sudo(&in_namespace(
        &network.namespace,
        &["ip", "link", "set", "wg0", "up"],
    ));

    (network, iphone_secret, desktop_secret)
}

fn checksum(bytes: &[u8]) -> u16 {
    let (words, remainder) = bytes.as_chunks::<2>();
    let mut sum = words
        .iter()
        .fold(0u32, |sum, word| sum + u16::from_be_bytes(*word) as u32);
    if let [last] = remainder {
        sum += u32::from(*last) << 8;
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

fn ipv4_icmp_echo_reply(packet: &[u8]) -> Option<Vec<u8>> {
    if packet.len() < 28 || packet[0] >> 4 != 4 || packet[9] != 1 {
        return None;
    }
    let header_len = usize::from(packet[0] & 0x0f) * 4;
    let total_len = usize::from(u16::from_be_bytes([packet[2], packet[3]]));
    if header_len < 20 || total_len > packet.len() || total_len < header_len + 8 {
        return None;
    }
    if packet[header_len] != 8 || packet[header_len + 1] != 0 {
        return None;
    }

    let mut reply = packet[..total_len].to_vec();
    for offset in 0..4 {
        reply.swap(12 + offset, 16 + offset);
    }
    reply[header_len] = 0;
    reply[header_len + 2..header_len + 4].fill(0);
    let icmp_checksum = checksum(&reply[header_len..]);
    reply[header_len + 2..header_len + 4].copy_from_slice(&icmp_checksum.to_be_bytes());
    reply[10..12].fill(0);
    let header_checksum = checksum(&reply[..header_len]);
    reply[10..12].copy_from_slice(&header_checksum.to_be_bytes());
    Some(reply)
}

fn send_tunnel_result(
    tunnel: &mut Tunn,
    socket: &UdpSocket,
    peer: SocketAddr,
    result: TunnResult<'_>,
) -> Result<bool, String> {
    match result {
        TunnResult::Done => Ok(false),
        TunnResult::WriteToNetwork(packet) => {
            socket
                .send_to(packet, peer)
                .map_err(|error| error.to_string())?;
            Ok(false)
        }
        TunnResult::WriteToTunnelV4(packet, _) => {
            let Some(reply) = ipv4_icmp_echo_reply(packet) else {
                return Ok(false);
            };
            let mut encrypted = vec![0u8; reply.len() + 128];
            match tunnel.encapsulate(&reply, &mut encrypted) {
                TunnResult::WriteToNetwork(packet) => {
                    socket
                        .send_to(packet, peer)
                        .map_err(|error| error.to_string())?;
                    Ok(true)
                }
                TunnResult::Err(error) => {
                    Err(format!("BoringTun failed to encrypt echo reply: {error:?}"))
                }
                other => Err(format!(
                    "unexpected echo reply encapsulation result: {other:?}"
                )),
            }
        }
        TunnResult::WriteToTunnelV6(_, _) => Err("unexpected IPv6 packet in IPv4 test".to_owned()),
        TunnResult::Err(error) => Err(format!("BoringTun rejected WireGuard datagram: {error:?}")),
    }
}

fn send_timer_packet(
    tunnel: &mut Tunn,
    socket: &UdpSocket,
    peer: SocketAddr,
) -> Result<(), String> {
    let mut buffer = [0u8; 2048];
    if let TunnResult::WriteToNetwork(packet) = tunnel.update_timers(&mut buffer) {
        socket
            .send_to(packet, peer)
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

#[test]
fn boringtun_sustains_interoperability_with_linux_kernel_wireguard() {
    if std::env::var_os("DEVPORTAL_WG_INTEROP").is_none() {
        eprintln!("skipping privileged kernel interoperability test outside its CI job");
        return;
    }

    let (_network, iphone_secret, desktop_secret) = create_test_network();
    let desktop_public = PublicKey::from(&desktop_secret);
    let peer: SocketAddr = format!("{PEER_ADDR}:{WG_PORT}").parse().unwrap();
    let socket = UdpSocket::bind(format!("{HOST_ADDR}:0")).expect("bind test UDP socket");
    socket
        .set_read_timeout(Some(Duration::from_millis(25)))
        .expect("set UDP receive timeout");
    let mut tunnel = Tunn::new(iphone_secret, desktop_public, None, Some(25), 1, None);

    let mut handshake = [0u8; 2048];
    let initiation = match tunnel.format_handshake_initiation(&mut handshake, false) {
        TunnResult::WriteToNetwork(packet) => packet.to_vec(),
        other => panic!("could not create WireGuard handshake initiation: {other:?}"),
    };
    socket
        .send_to(&initiation, peer)
        .expect("send handshake initiation");

    let mut next_timer = Instant::now() + PACKET_INTERVAL;
    let handshake_deadline = Instant::now() + Duration::from_secs(15);
    let mut datagram = [0u8; 65536];
    while tunnel.time_since_last_handshake().is_none() {
        assert!(
            Instant::now() < handshake_deadline,
            "Linux kernel WireGuard did not complete the handshake"
        );
        if Instant::now() >= next_timer {
            send_timer_packet(&mut tunnel, &socket, peer).expect("update handshake timers");
            next_timer = Instant::now() + PACKET_INTERVAL;
        }
        if let Ok((length, source)) = socket.recv_from(&mut datagram) {
            let result = tunnel.decapsulate(Some(source.ip()), &datagram[..length], &mut handshake);
            send_tunnel_result(&mut tunnel, &socket, peer, result)
                .unwrap_or_else(|error| panic!("handshake processing failed: {error}"));
        }
    }

    let ping = Command::new("sudo")
        .args([
            "ip",
            "netns",
            "exec",
            _network.namespace.as_str(),
            "ping",
            "-n",
            "-q",
            "-i",
            "1",
            "-c",
            &SESSION_SECONDS.to_string(),
            "-W",
            "1",
            "10.77.0.2",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start sustained kernel-to-BoringTun traffic");
    let mut ping = ManagedChild::new(ping);
    let deadline = Instant::now() + Duration::from_secs(SESSION_SECONDS + 30);
    next_timer = Instant::now() + PACKET_INTERVAL;

    loop {
        assert!(
            Instant::now() < deadline,
            "sustained interoperability traffic exceeded its deadline"
        );
        if Instant::now() >= next_timer {
            send_timer_packet(&mut tunnel, &socket, peer).expect("update session timers");
            next_timer = Instant::now() + PACKET_INTERVAL;
        }

        if let Ok((length, source)) = socket.recv_from(&mut datagram) {
            let result = tunnel.decapsulate(Some(source.ip()), &datagram[..length], &mut handshake);
            send_tunnel_result(&mut tunnel, &socket, peer, result)
                .unwrap_or_else(|error| panic!("sustained packet processing failed: {error}"));
        }

        if let Some(status) = ping.try_wait().expect("poll ping process") {
            let output = ping.finish().expect("collect ping output");
            let text = String::from_utf8_lossy(&output.stdout);
            assert!(
                status.success(),
                "ping failed: {text} {}",
                String::from_utf8_lossy(&output.stderr)
            );
            let received = text
                .split_whitespace()
                .collect::<Vec<_>>()
                .windows(2)
                .find(|pair| pair[1] == "received,")
                .and_then(|pair| pair[0].parse::<u64>().ok())
                .expect("parse ping packet count");
            assert!(
                received >= SESSION_SECONDS * 95 / 100,
                "too many packets lost during sustained WireGuard session: {text}"
            );
            break;
        }
    }
}
