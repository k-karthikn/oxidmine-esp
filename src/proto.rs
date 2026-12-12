pub fn read_varint(buf: &[u8]) -> Option<(i32, usize)> {
    let mut result = 0u32;
    let mut shift = 0;

    for (i, &byte) in buf.iter().enumerate().take(5) {
        result |= ((byte & 0x7F) as u32) << shift;
        if (byte & 0x80) == 0 {
            return Some((result as i32, i + 1));
        }
        shift += 7;
    }
    None
}

pub fn write_varint(value: i32, buf: &mut [u8]) -> Option<usize> {
    let mut v = value as u32;
    let mut i = 0;

    while i < 5 {
        if i >= buf.len() {
            return None;
        }
        if (v & !0x7F) == 0 {
            buf[i] = v as u8;
            return Some(i + 1);
        }
        buf[i] = ((v & 0x7F) | 0x80) as u8;
        v >>= 7;
        i += 1;
    }

    None
}

/// Reads a framed uncompressed packet: [VarInt len][VarInt id][payload].
/// Returns (packet_id, payload, total_bytes_consumed).
pub fn read_packet(buf: &[u8]) -> Option<(i32, &[u8], usize)> {
    let (len, len_len) = read_varint(buf)?;
    if len < 0 {
        return None;
    }
    let len = len as usize;
    let total = len_len.checked_add(len)?;
    if buf.len() < total {
        return None;
    }
    let body = &buf[len_len..total];
    let (id, id_len) = read_varint(body)?;
    Some((id, &body[id_len..], total))
}

pub fn build_packet(packet_id: i32, payload: &[u8], out: &mut [u8]) -> Option<usize> {
    let mut id_buf = [0u8; 5];
    let id_len = write_varint(packet_id, &mut id_buf)?;

    let total_len = id_len.checked_add(payload.len())?;
    if total_len > i32::MAX as usize {
        return None;
    }

    let mut len_buf = [0u8; 5];
    let len_len = write_varint(total_len as i32, &mut len_buf)?;

    let total = len_len.checked_add(total_len)?;
    if out.len() < total {
        return None;
    }

    out[..len_len].copy_from_slice(&len_buf[..len_len]);
    let mut pos = len_len;
    out[pos..pos + id_len].copy_from_slice(&id_buf[..id_len]);
    pos += id_len;
    out[pos..pos + payload.len()].copy_from_slice(payload);
    Some(pos + payload.len())
}

pub fn write_mc_string(value: &str, out: &mut [u8]) -> Option<usize> {
    let bytes = value.as_bytes();
    let len_len = write_varint(bytes.len() as i32, out)?;
    let total = len_len.checked_add(bytes.len())?;
    if out.len() < total {
        return None;
    }
    out[len_len..total].copy_from_slice(bytes);
    Some(total)
}

pub fn read_mc_string(buf: &[u8]) -> Option<(&str, usize)> {
    let (len, len_len) = read_varint(buf)?;
    if len < 0 {
        return None;
    }
    let len = len as usize;
    let total = len_len.checked_add(len)?;
    if buf.len() < total {
        return None;
    }
    let s = core::str::from_utf8(&buf[len_len..total]).ok()?;
    Some((s, total))
}
