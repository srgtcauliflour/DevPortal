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

    #[test]
    fn wireguard_peer_can_complete_initiation_and_response() {
        let desktop_secret = StaticSecret::from([0x11; 32]);
        let iphone_secret = StaticSecret::from([0x22; 32]);
        let desktop_public = PublicKey::from(&desktop_secret);
        let iphone_public = PublicKey::from(&iphone_secret);

        // WireGuard's per-peer Tunn is symmetric: one peer initiates and
        // the other authenticates/responds using its own static key.
        let mut desktop_peer =
            Tunn::new(desktop_secret, iphone_public, None, None, 1, None);
        let mut iphone_peer =
            Tunn::new(iphone_secret, desktop_public, None, None, 2, None);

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
    }
}
