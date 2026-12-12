use crate::generated::packets;
use crate::proto::{build_packet, read_packet, read_varint, write_mc_string};

pub const MAX_PACKET_LEN: usize = 1024;
pub const HANDSHAKE_NEXT_STATUS: i32 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Handshake,
    Status,
    Done,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    None,
    Send { len: usize },
    Close,
}

pub struct StatusServer {
    pub state: State,
}

impl StatusServer {
    pub const fn new() -> Self {
        Self { state: State::Handshake }
    }

    pub fn handle(&mut self, input: &[u8], out: &mut [u8]) -> Option<Action> {
        let (id, payload, _used) = read_packet(input)?;
        match self.state {
            State::Handshake => self.handle_handshake(id, payload),
            State::Status => self.handle_status(id, payload, out),
            State::Done => Some(Action::Close),
        }
    }

    fn handle_handshake(&mut self, id: i32, payload: &[u8]) -> Option<Action> {
        if id != packets::HANDSHAKE_SB_INTENTION {
            return None;
        }
        let mut pos = 0usize;
        let (_protocol, n) = read_varint(&payload[pos..])?;
        pos += n;
        let (host_len, n) = read_varint(&payload[pos..])?;
        if host_len < 0 {
            return None;
        }
        pos += n;
        let host_len = host_len as usize;
        if payload.len() < pos.checked_add(host_len)?.checked_add(2 + 1)? {
            return None;
        }
        pos += host_len; // server address (ignored)
        pos += 2; // server port (ignored)
        let (next_state, _n) = read_varint(&payload[pos..])?;
        if next_state != HANDSHAKE_NEXT_STATUS {
            return None;
        }
        self.state = State::Status;
        Some(Action::None)
    }

    fn handle_status(&mut self, id: i32, payload: &[u8], out: &mut [u8]) -> Option<Action> {
        match id {
            packets::STATUS_SB_STATUS_REQUEST => {
                let len = build_status_response(out)?;
                Some(Action::Send { len })
            }
            packets::STATUS_SB_PING_REQUEST => {
                if payload.len() != 8 {
                    return None;
                }
                let len = build_packet(packets::STATUS_CB_PONG_RESPONSE, payload, out)?;
                self.state = State::Done;
                Some(Action::Send { len })
            }
            _ => None,
        }
    }
}

pub fn build_status_response(out: &mut [u8]) -> Option<usize> {
    let mut body = [0u8; 256];
    let body_len = write_status_json(&mut body)?;
    build_packet(packets::STATUS_CB_STATUS_RESPONSE, &body[..body_len], out)
}

fn write_status_json(out: &mut [u8]) -> Option<usize> {
    // Minimal static JSON, no serde/alloc. Motd is the only profile string.
    let mut s = [0u8; 192];
    let mut n = 0usize;
    n += push_bytes(&mut s[n..], b"{\"version\":{\"name\":\"26.3\",\"protocol\":777},\"players\":{\"max\":1,\"online\":0},\"description\":{\"text\":\"")?;
    n += push_bytes(&mut s[n..], crate::generated::profile::MOTD.as_bytes())?;
    n += push_bytes(&mut s[n..], b"\"}}")?;
    write_mc_string(core::str::from_utf8(&s[..n]).ok()?, out)
}

fn push_bytes(dst: &mut [u8], src: &[u8]) -> Option<usize> {
    if dst.len() < src.len() {
        return None;
    }
    dst[..src.len()].copy_from_slice(src);
    Some(src.len())
}
