#![cfg(target_os = "linux")]

use boringtun::{
    noise::{Tunn, TunnResult},
    x25519::{PublicKey, StaticSecret},
};
use nix::sys::socket::{
    bind, recv, sendto, socket, AddressFamily, MsgFlags, NetlinkAddr, SockFlag, SockProtocol,
    SockType,
};
use std::{
    io,
    net::{Ipv4Addr, SocketAddr, UdpSocket},
    os::fd::AsRawFd,
    process::{Child, Command, ExitStatus, Output, Stdio},
    time::{Duration, Instant},
};
use uuid::Uuid;

const PEER_ADDR: &str = "127.0.0.1";
const HOST_ADDR: &str = "127.0.0.1";
const WG_PORT: &str = "51820";
const SESSION_SECONDS: u64 = 190;
const PACKET_INTERVAL: Duration = Duration::from_millis(250);

struct TestNetwork {
    interface: String,
}

impl Drop for TestNetwork {
    fn drop(&mut self) {
        let _ = Command::new("sudo")
            .args(["ip", "link", "del", self.interface.as_str()])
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

const NLM_F_REQUEST: u16 = 1;
const NLM_F_ACK: u16 = 4;
const NLMSG_ERROR: u16 = 2;
const GENL_ID_CTRL: u16 = 0x10;
const CTRL_CMD_GETFAMILY: u8 = 3;
const CTRL_ATTR_FAMILY_ID: u16 = 1;
const CTRL_ATTR_FAMILY_NAME: u16 = 2;
const WG_CMD_SET_DEVICE: u8 = 1;
const WGDEVICE_A_IFNAME: u16 = 2;
const WGDEVICE_A_PRIVATE_KEY: u16 = 3;
const WGDEVICE_A_LISTEN_PORT: u16 = 7;
const WGDEVICE_A_PEERS: u16 = 9;
const WGPEER_A_PUBLIC_KEY: u16 = 1;
const WGPEER_A_ENDPOINT: u16 = 4;
const WGPEER_A_PERSISTENT_KEEPALIVE_INTERVAL: u16 = 5;
const WGPEER_A_ALLOWEDIPS: u16 = 9;
const WGALLOWEDIP_A_FAMILY: u16 = 1;
const WGALLOWEDIP_A_IPADDR: u16 = 2;
const WGALLOWEDIP_A_CIDR_MASK: u16 = 3;
const NLA_F_NESTED: u16 = 1 << 15;

fn append_attr(attrs: &mut Vec<u8>, kind: u16, payload: &[u8]) {
    let length = u16::try_from(4 + payload.len()).expect("netlink attribute is short");
    attrs.extend_from_slice(&length.to_le_bytes());
    attrs.extend_from_slice(&kind.to_le_bytes());
    attrs.extend_from_slice(payload);
    while !attrs.len().is_multiple_of(4) {
        attrs.push(0);
    }
}

fn append_nested_attr(attrs: &mut Vec<u8>, kind: u16, payload: &[u8]) {
    append_attr(attrs, kind | NLA_F_NESTED, payload);
}

fn netlink_message(family: u16, command: u8, version: u8, sequence: u32, attrs: &[u8]) -> Vec<u8> {
    let length = u32::try_from(16 + 4 + attrs.len()).expect("netlink message is short");
    let mut message = Vec::with_capacity(length as usize);
    message.extend_from_slice(&length.to_le_bytes());
    message.extend_from_slice(&family.to_le_bytes());
    message.extend_from_slice(&(NLM_F_REQUEST | NLM_F_ACK).to_le_bytes());
    message.extend_from_slice(&sequence.to_le_bytes());
    message.extend_from_slice(&0u32.to_le_bytes());
    message.push(command);
    message.push(version);
    message.extend_from_slice(&0u16.to_le_bytes());
    message.extend_from_slice(attrs);
    message
}

fn find_attr(mut bytes: &[u8], target: u16) -> Option<&[u8]> {
    while bytes.len() >= 4 {
        let length = usize::from(u16::from_le_bytes([bytes[0], bytes[1]]));
        let kind = u16::from_le_bytes([bytes[2], bytes[3]]) & !NLA_F_NESTED;
        if length < 4 || length > bytes.len() {
            return None;
        }
        if kind == target {
            return Some(&bytes[4..length]);
        }
        let aligned = (length + 3) & !3;
        if aligned > bytes.len() {
            return None;
        }
        bytes = &bytes[aligned..];
    }
    None
}

fn exchange_netlink(fd: i32, request: &[u8], sequence: u32) -> Result<Vec<Vec<u8>>, String> {
    let kernel = NetlinkAddr::new(0, 0);
    sendto(fd, request, &kernel, MsgFlags::empty()).map_err(|error| error.to_string())?;
    let mut replies = Vec::new();
    let mut acknowledged = false;
    let mut buffer = vec![0u8; 8192];

    while !acknowledged {
        let received =
            recv(fd, &mut buffer, MsgFlags::empty()).map_err(|error| error.to_string())?;
        let mut offset = 0;
        while offset + 16 <= received {
            let length =
                u32::from_le_bytes(buffer[offset..offset + 4].try_into().unwrap()) as usize;
            if length < 16 || offset + length > received {
                return Err("malformed generic-netlink response".to_owned());
            }
            let kind = u16::from_le_bytes(buffer[offset + 4..offset + 6].try_into().unwrap());
            let reply_sequence =
                u32::from_le_bytes(buffer[offset + 8..offset + 12].try_into().unwrap());
            if reply_sequence == sequence && kind == NLMSG_ERROR {
                if length < 20 {
                    return Err("truncated generic-netlink acknowledgement".to_owned());
                }
                let error =
                    i32::from_ne_bytes(buffer[offset + 16..offset + 20].try_into().unwrap());
                if error != 0 {
                    return Err(format!(
                        "generic-netlink request failed: {}",
                        io::Error::from_raw_os_error(-error)
                    ));
                }
                acknowledged = true;
            } else if reply_sequence == sequence {
                replies.push(buffer[offset..offset + length].to_vec());
            }
            offset += (length + 3) & !3;
        }
    }
    Ok(replies)
}

fn configure_kernel_wireguard(
    interface: &str,
    private_key: &[u8; 32],
    listen_port: u16,
    peer_public_key: &[u8; 32],
    endpoint: SocketAddr,
) -> Result<(), String> {
    let fd = socket(
        AddressFamily::Netlink,
        SockType::Raw,
        SockFlag::empty(),
        Some(SockProtocol::NetlinkGeneric),
    )
    .map_err(|error| error.to_string())?;
    bind(fd.as_raw_fd(), &NetlinkAddr::new(0, 0)).map_err(|error| error.to_string())?;

    let mut family_attrs = Vec::new();
    append_attr(&mut family_attrs, CTRL_ATTR_FAMILY_NAME, b"wireguard\0");
    let family_request = netlink_message(GENL_ID_CTRL, CTRL_CMD_GETFAMILY, 2, 1, &family_attrs);
    let family_replies = exchange_netlink(fd.as_raw_fd(), &family_request, 1)?;
    let family_id = family_replies
        .iter()
        .filter(|message| message.len() >= 20)
        .find_map(|message| {
            let attrs = &message[20..];
            find_attr(attrs, CTRL_ATTR_FAMILY_ID).and_then(|value| {
                (value.len() >= 2).then(|| u16::from_le_bytes([value[0], value[1]]))
            })
        })
        .ok_or_else(|| "kernel did not return WireGuard generic-netlink family ID".to_owned())?;

    let mut allowed_ip = Vec::new();
    append_attr(&mut allowed_ip, WGALLOWEDIP_A_FAMILY, &2u16.to_le_bytes());
    append_attr(
        &mut allowed_ip,
        WGALLOWEDIP_A_IPADDR,
        &Ipv4Addr::new(10, 77, 0, 2).octets(),
    );
    append_attr(&mut allowed_ip, WGALLOWEDIP_A_CIDR_MASK, &[32]);
    let mut allowed_ips = Vec::new();
    append_nested_attr(&mut allowed_ips, 0, &allowed_ip);

    let mut peer = Vec::new();
    append_attr(&mut peer, WGPEER_A_PUBLIC_KEY, peer_public_key);
    append_attr(&mut peer, WGPEER_A_ENDPOINT, &ipv4_sockaddr(endpoint)?);
    append_attr(
        &mut peer,
        WGPEER_A_PERSISTENT_KEEPALIVE_INTERVAL,
        &25u16.to_le_bytes(),
    );
    append_nested_attr(&mut peer, WGPEER_A_ALLOWEDIPS, &allowed_ips);
    let mut peers = Vec::new();
    append_nested_attr(&mut peers, 0, &peer);

    let mut device = Vec::new();
    let mut interface_name = interface.as_bytes().to_vec();
    interface_name.push(0);
    append_attr(&mut device, WGDEVICE_A_IFNAME, &interface_name);
    append_attr(&mut device, WGDEVICE_A_PRIVATE_KEY, private_key);
    append_attr(
        &mut device,
        WGDEVICE_A_LISTEN_PORT,
        &listen_port.to_le_bytes(),
    );
    append_nested_attr(&mut device, WGDEVICE_A_PEERS, &peers);
    let request = netlink_message(family_id, WG_CMD_SET_DEVICE, 1, 2, &device);
    exchange_netlink(fd.as_raw_fd(), &request, 2).map(|_| ())
}

fn ipv4_sockaddr(endpoint: SocketAddr) -> Result<[u8; 16], String> {
    let SocketAddr::V4(endpoint) = endpoint else {
        return Err("expected an IPv4 WireGuard endpoint".to_owned());
    };
    let mut address = [0u8; 16];
    address[0..2].copy_from_slice(&2u16.to_ne_bytes());
    address[2..4].copy_from_slice(&endpoint.port().to_be_bytes());
    address[4..8].copy_from_slice(&endpoint.ip().octets());
    Ok(address)
}

fn ip(args: &[&str]) -> Vec<String> {
    args.iter().map(|value| (*value).to_owned()).collect()
}

fn create_test_network() -> (TestNetwork, StaticSecret, StaticSecret) {
    assert!(
        std::env::var_os("DEVPORTAL_WG_INTEROP").is_some(),
        "set DEVPORTAL_WG_INTEROP=1 to run the privileged Linux kernel interoperability test"
    );

    let id = Uuid::new_v4().simple().to_string();
    let interface = format!("dpwg{}", &id[..8]);
    let network = TestNetwork { interface };

    // Deterministic keys are confined to this disposable integration test.
    let desktop_secret = StaticSecret::from([0x44; 32]);
    let iphone_secret = StaticSecret::from([0x22; 32]);

    sudo(&ip(&["modprobe", "wireguard"]));
    sudo(&ip(&[
        "ip",
        "link",
        "add",
        &network.interface,
        "type",
        "wireguard",
    ]));
    sudo(&ip(&[
        "ip",
        "address",
        "add",
        "10.77.0.1/24",
        "dev",
        &network.interface,
    ]));
    sudo(&ip(&["ip", "link", "set", &network.interface, "up"]));
    sudo(&ip(&[
        "ip",
        "route",
        "add",
        "10.77.0.2/32",
        "dev",
        &network.interface,
    ]));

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
#[ignore = "requires root Linux generic-netlink access and DEVPORTAL_WG_INTEROP=1"]
fn boringtun_sustains_interoperability_with_linux_kernel_wireguard() {
    assert!(
        std::env::var_os("DEVPORTAL_WG_INTEROP").is_some(),
        "set DEVPORTAL_WG_INTEROP=1 to run the privileged kernel interoperability test"
    );

    let (_network, iphone_secret, desktop_secret) = create_test_network();
    let desktop_public = PublicKey::from(&desktop_secret);
    let peer: SocketAddr = format!("{PEER_ADDR}:{WG_PORT}").parse().unwrap();
    let socket = UdpSocket::bind(format!("{HOST_ADDR}:0")).expect("bind test UDP socket");
    let iphone_public = PublicKey::from(&iphone_secret);
    configure_kernel_wireguard(
        &_network.interface,
        &desktop_secret.to_bytes(),
        WG_PORT.parse().unwrap(),
        iphone_public.as_bytes(),
        socket.local_addr().expect("read BoringTun UDP address"),
    )
    .unwrap_or_else(|error| panic!("configure kernel WireGuard peer: {error}"));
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
            "ping",
            "-I",
            _network.interface.as_str(),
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
