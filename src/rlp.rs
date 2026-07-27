#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

impl Item {
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Item::Bytes(data) => encode_bytes(data),
            Item::List(items) => {
                let mut payload = Vec::new();
                for item in items {
                    payload.extend(item.encode());
                }
                encode_payload(&payload, 0xc0)
            }
        }
    }
}

pub fn encode_bytes(data: &[u8]) -> Vec<u8> {
    if data.len() == 1 && data[0] < 0x80 {
        return vec![data[0]];
    }
    let mut out = encode_length(data.len(), 0x80);
    out.extend_from_slice(data);
    out
}

fn encode_payload(payload: &[u8], offset: u8) -> Vec<u8> {
    let mut out = encode_length(payload.len(), offset);
    out.extend_from_slice(payload);
    out
}

fn encode_length(len: usize, offset: u8) -> Vec<u8> {
    if len <= 55 {
        return vec![offset + len as u8];
    }
    let len_bytes = usize_bytes(len);
    let mut out = Vec::with_capacity(1 + len_bytes.len());
    out.push(offset + 55 + len_bytes.len() as u8);
    out.extend(len_bytes);
    out
}

fn usize_bytes(mut value: usize) -> Vec<u8> {
    let mut buf = Vec::new();
    while value > 0 {
        buf.push((value & 0xff) as u8);
        value >>= 8;
    }
    buf.reverse();
    buf
}

pub fn parse_items(input: &str) -> Result<Vec<Item>, String> {
    let mut stack: Vec<Vec<Item>> = vec![Vec::new()];
    let mut token = String::new();
    for ch in input.chars() {
        match ch {
            '[' => {
                flush_token(&mut token, &mut stack)?;
                stack.push(Vec::new());
            }
            ']' => {
                flush_token(&mut token, &mut stack)?;
                if stack.len() == 1 {
                    return Err("unexpected closing bracket".to_string());
                }
                let items = stack.pop().ok_or("missing list")?;
                stack
                    .last_mut()
                    .ok_or("missing parent list")?
                    .push(Item::List(items));
            }
            ',' => flush_token(&mut token, &mut stack)?,
            c if c.is_whitespace() => flush_token(&mut token, &mut stack)?,
            c => token.push(c),
        }
    }
    flush_token(&mut token, &mut stack)?;
    if stack.len() != 1 {
        return Err("unclosed list".to_string());
    }
    stack.pop().ok_or("missing root list".to_string())
}

fn flush_token(token: &mut String, stack: &mut [Vec<Item>]) -> Result<(), String> {
    if token.is_empty() {
        return Ok(());
    }
    let bytes = parse_hex(token)?;
    let current = stack.last_mut().ok_or("missing root list")?;
    current.push(Item::Bytes(bytes));
    token.clear();
    Ok(())
}

pub fn parse_hex(input: &str) -> Result<Vec<u8>, String> {
    let raw = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input);
    if raw.len() % 2 != 0 {
        return Err(format!("odd-length hex: {input}"));
    }
    let mut out = Vec::with_capacity(raw.len() / 2);
    let bytes = raw.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let hi = hex_value(bytes[index])?;
        let lo = hex_value(bytes[index + 1])?;
        out.push((hi << 4) | lo);
        index += 2;
    }
    Ok(out)
}

fn hex_value(byte: u8) -> Result<u8, String> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(format!("invalid hex character: {}", byte as char)),
    }
}

pub fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
