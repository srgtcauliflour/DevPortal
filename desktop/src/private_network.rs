//! Protocol-engine compatibility tests for DevPortal's planned private overlay.
//!
//! This is deliberately a test harness only. It does not create a host TUN
//! interface, listen on UDP, configure routes, or expose a VPN service.

#[cfg(test)]
mod tests {
    use boringtun::{
        noise::{Tunn, TunnResult},
        x25519::{PublicKey, StaticSecret},
    };
    use std::net::Ipv4Addr;

    fn ipv4_udp_packet(source: Ipv4Addr, destination: Ipv4Addr, marker: u8) -> Vec<u8> {
        let mut packet = vec![0u8; 28];
        packet[0] = 0x45; // IPv4, 20-byte header.
        packet[2..4].copy_from_slice(&(packet.len() as u16).to_be_bytes());
        packet[8] = 64; // TTL.
        packet[9] = 17; // UDP.
        packet[12..16].copy_from_slice(&source.octets());
        packet[16..20].copy_from_slice(&destination.octets());
        packet[20..22].copy_from_slice(&1234u16.to_be_bytes());
        packet[22..24].copy_from_slice(&4321u16.to_be_bytes());
        packet[24..26].copy_from_slice(&8u16.to_be_bytes());
        packet[26] = marker;
        packet
    }

    #[test]
    fn wireguard_peers_complete_handshake_and_exchange_encrypted_ipv4_packets() {
        let desktop_secret = StaticSecret::from([0x11; 32]);
        let iphone_secret = StaticSecret::from([0x22; 32]);
        let desktop_public = PublicKey::from(&desktop_secret);
        let iphone_public = PublicKey::from(&iphone_secret);

        // WireGuard's per-peer Tunn is symmetric: one peer initiates and
        // the other authenticates/responds using its own static key.
        let mut desktop_peer = Tunn::new(desktop_secret, iphone_public, None, None, 1, None);
        let mut iphone_peer = Tunn::new(iphone_secret, desktop_public, None, None, 2, None);

        let mut packet = [0u8; 256];
        let initiation = match iphone_peer.format_handshake_initiation(&mut packet, false) {
            TunnResult::WriteToNetwork(bytes) => bytes.to_vec(),
            TunnResult::Err(error) => panic!("handshake initiation failed: {error:?}"),
            other => panic!("unexpected initiation result: {other:?}"),
        };

        let mut response_buffer = [0u8; 256];
        let response = match desktop_peer.decapsulate(None, &initiation, &mut response_buffer) {
            TunnResult::WriteToNetwork(bytes) => bytes.to_vec(),
            TunnResult::Err(error) => panic!("desktop rejected peer initiation: {error:?}"),
            other => panic!("unexpected responder result: {other:?}"),
        };

        let mut completion_buffer = [0u8; 256];
        match iphone_peer.decapsulate(None, &response, &mut completion_buffer) {
            TunnResult::Err(error) => panic!("iPhone rejected desktop response: {error:?}"),
            TunnResult::Done | TunnResult::WriteToNetwork(_) => {}
            other => panic!("unexpected initiator completion result: {other:?}"),
        }

        let iphone_packet = ipv4_udp_packet(
            Ipv4Addr::new(10, 77, 0, 2),
            Ipv4Addr::new(10, 77, 0, 1),
            0xA5,
        );
        let mut encrypted_buffer = [0u8; 256];
        let encrypted = match iphone_peer.encapsulate(&iphone_packet, &mut encrypted_buffer) {
            TunnResult::WriteToNetwork(bytes) => bytes.to_vec(),
            TunnResult::Err(error) => panic!("iPhone packet encryption failed: {error:?}"),
            other => panic!("unexpected iPhone encapsulation result: {other:?}"),
        };

        let mut decrypted_buffer = [0u8; 256];
        match desktop_peer.decapsulate(None, &encrypted, &mut decrypted_buffer) {
            TunnResult::WriteToTunnelV4(bytes, _) => {
                assert_eq!(bytes, iphone_packet.as_slice());
            }
            TunnResult::Err(error) => panic!("desktop packet authentication failed: {error:?}"),
            other => panic!("unexpected desktop decapsulation result: {other:?}"),
        }

        let desktop_packet = ipv4_udp_packet(
            Ipv4Addr::new(10, 77, 0, 1),
            Ipv4Addr::new(10, 77, 0, 2),
            0x5A,
        );
        let mut encrypted_buffer = [0u8; 256];
        let encrypted = match desktop_peer.encapsulate(&desktop_packet, &mut encrypted_buffer) {
            TunnResult::WriteToNetwork(bytes) => bytes.to_vec(),
            TunnResult::Err(error) => panic!("desktop packet encryption failed: {error:?}"),
            other => panic!("unexpected desktop encapsulation result: {other:?}"),
        };

        let mut decrypted_buffer = [0u8; 256];
        match iphone_peer.decapsulate(None, &encrypted, &mut decrypted_buffer) {
            TunnResult::WriteToTunnelV4(bytes, _) => {
                assert_eq!(bytes, desktop_packet.as_slice());
            }
            TunnResult::Err(error) => panic!("iPhone packet authentication failed: {error:?}"),
            other => panic!("unexpected iPhone decapsulation result: {other:?}"),
        }
    }
}
