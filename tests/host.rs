extern crate std;

use oxidmine_esp::generated::{packets, profile};
use oxidmine_esp::proto::{build_packet, read_packet, read_varint, write_varint};
use oxidmine_esp::status::{Action, State, StatusServer, build_status_response};

#[test]
fn varint_roundtrip_examples() {
    let cases = [0i32, 1, 2, 127, 128, 255, 2147483647, -1, -2147483648];
    for v in cases {
        let mut buf = [0u8; 5];
        let n = write_varint(v, &mut buf).expect("encode");
        let (dec, used) = read_varint(&buf[..n]).expect("decode");
        assert_eq!(dec, v);
        assert_eq!(used, n);
    }
}

#[test]
fn varint_rejects_short_buffer() {
    let mut buf = [0u8; 1];
    assert_eq!(write_varint(300, &mut buf), None);
}

#[test]
fn packet_roundtrip() {
    let payload = [1u8, 2, 3, 4];
    let mut out = [0u8; 32];
    let n = build_packet(99, &payload, &mut out).expect("build");
    let (id, p, used) = read_packet(&out[..n]).expect("read");
    assert_eq!(id, 99);
    assert_eq!(p, &payload);
    assert_eq!(used, n);
}

#[test]
fn status_flow_ping_pong() {
    let mut server = StatusServer::new();
    let mut out = [0u8; 512];

    // Handshake: protocol 777, host "localhost", port 25565, next_state=1 (status)
    let mut hs_payload = [0u8; 64];
    let mut hp = 0usize;
    hp += write_varint(profile::PROTOCOL_VERSION, &mut hs_payload[hp..]).unwrap();
    hp += oxidmine_esp::proto::write_mc_string("localhost", &mut hs_payload[hp..]).unwrap();
    hs_payload[hp..hp + 2].copy_from_slice(&25565u16.to_be_bytes());
    hp += 2;
    hp += write_varint(1, &mut hs_payload[hp..]).unwrap();
    let mut hs = [0u8; 128];
    let hs_len = build_packet(packets::HANDSHAKE_SB_INTENTION, &hs_payload[..hp], &mut hs).unwrap();

    let action = server.handle(&hs[..hs_len], &mut out).expect("handshake");
    assert_eq!(action, Action::None);
    assert_eq!(server.state, State::Status);

    // Status request
    let mut req = [0u8; 16];
    let req_len = build_packet(packets::STATUS_SB_STATUS_REQUEST, &[], &mut req).unwrap();
    let action = server.handle(&req[..req_len], &mut out).expect("status req");
    let Action::Send { len } = action else { panic!("expected send") };
    let (id, payload, _) = read_packet(&out[..len]).expect("status response packet");
    assert_eq!(id, packets::STATUS_CB_STATUS_RESPONSE);
    let (json, _) = oxidmine_esp::proto::read_mc_string(payload).expect("json string");
    assert!(json.contains("\"protocol\":777"));
    assert!(json.contains("\"name\":\"26.3\""));
    assert!(json.contains("oxidmine-esp"));
    assert_eq!(server.state, State::Status);

    // Ping request with 8-byte payload
    let ping_payload = 123456789i64.to_be_bytes();
    let mut ping = [0u8; 32];
    let ping_len = build_packet(packets::STATUS_SB_PING_REQUEST, &ping_payload, &mut ping).unwrap();
    let action = server.handle(&ping[..ping_len], &mut out).expect("ping");
    let Action::Send { len } = action else { panic!("expected pong send") };
    let (id, payload, _) = read_packet(&out[..len]).expect("pong packet");
    assert_eq!(id, packets::STATUS_CB_PONG_RESPONSE);
    assert_eq!(payload, &ping_payload);
    assert_eq!(server.state, State::Done);
}

#[test]
fn builds_status_response_directly() {
    let mut out = [0u8; 512];
    let n = build_status_response(&mut out).expect("status response");
    let (id, payload, _) = read_packet(&out[..n]).unwrap();
    assert_eq!(id, packets::STATUS_CB_STATUS_RESPONSE);
    let (json, _) = oxidmine_esp::proto::read_mc_string(payload).unwrap();
    assert!(json.contains("\"max\":1"));
}
