use std::str;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum RespValue {
    SimpleString(String),
    Error(String),
    Integer(i64),
    BulkString(Option<Vec<u8>>),
    Array(Option<Vec<RespValue>>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum RespError {
    Incomplete,
    Invalid(String),
}

pub fn parse_frame(input: &[u8]) -> Result<(RespValue, usize), RespError> {
    if input.is_empty() {
        return Err(RespError::Incomplete);
    }

    match input[0] {
        b'+' => parse_simple_string(input),
        b'-' => parse_error(input),
        b':' => parse_integer(input),
        b'$' => parse_bulk_string(input),
        b'*' => parse_array(input),
        other => Err(RespError::Invalid(format!(
            "unknown RESP type: 0x{other:02x}"
        ))),
    }
}

pub fn encode_frame(value: &RespValue) -> Vec<u8> {
    let mut out = Vec::new();
    write_frame(&mut out, value);
    out
}

fn write_frame(out: &mut Vec<u8>, value: &RespValue) {
    match value {
        RespValue::SimpleString(s) => {
            out.extend_from_slice(b"+");
            out.extend_from_slice(s.as_bytes());
            out.extend_from_slice(b"\r\n");
        }
        RespValue::Error(s) => {
            out.extend_from_slice(b"-");
            out.extend_from_slice(s.as_bytes());
            out.extend_from_slice(b"\r\n");
        }
        RespValue::Integer(v) => {
            out.extend_from_slice(b":");
            out.extend_from_slice(v.to_string().as_bytes());
            out.extend_from_slice(b"\r\n");
        }
        RespValue::BulkString(Some(data)) => {
            out.extend_from_slice(b"$");
            out.extend_from_slice(data.len().to_string().as_bytes());
            out.extend_from_slice(b"\r\n");
            out.extend_from_slice(data);
            out.extend_from_slice(b"\r\n");
        }
        RespValue::BulkString(None) => {
            out.extend_from_slice(b"$-1\r\n");
        }
        RespValue::Array(Some(items)) => {
            out.extend_from_slice(b"*");
            out.extend_from_slice(items.len().to_string().as_bytes());
            out.extend_from_slice(b"\r\n");
            for item in items {
                write_frame(out, item);
            }
        }
        RespValue::Array(None) => {
            out.extend_from_slice(b"*-1\r\n");
        }
    }
}

fn parse_simple_string(input: &[u8]) -> Result<(RespValue, usize), RespError> {
    let (line, next) = parse_line(input, 1)?;
    let text = to_utf8(line)?;
    Ok((RespValue::SimpleString(text), next))
}

fn parse_error(input: &[u8]) -> Result<(RespValue, usize), RespError> {
    let (line, next) = parse_line(input, 1)?;
    let text = to_utf8(line)?;
    Ok((RespValue::Error(text), next))
}

fn parse_integer(input: &[u8]) -> Result<(RespValue, usize), RespError> {
    let (value, next) = parse_int_line(input, 1)?;
    Ok((RespValue::Integer(value), next))
}

fn parse_bulk_string(input: &[u8]) -> Result<(RespValue, usize), RespError> {
    let (len, next) = parse_int_line(input, 1)?;
    if len == -1 {
        return Ok((RespValue::BulkString(None), next));
    }
    if len < -1 {
        return Err(RespError::Invalid("bulk string length < -1".to_string()));
    }
    let len = len as usize;
    let end = next
        .checked_add(len)
        .and_then(|v| v.checked_add(2))
        .ok_or_else(|| RespError::Invalid("bulk string length overflow".to_string()))?;
    if input.len() < end {
        return Err(RespError::Incomplete);
    }
    if input[next + len] != b'\r' || input[next + len + 1] != b'\n' {
        return Err(RespError::Invalid("bulk string missing CRLF".to_string()));
    }
    let data = input[next..next + len].to_vec();
    Ok((RespValue::BulkString(Some(data)), end))
}

fn parse_array(input: &[u8]) -> Result<(RespValue, usize), RespError> {
    let (len, mut next) = parse_int_line(input, 1)?;
    if len == -1 {
        return Ok((RespValue::Array(None), next));
    }
    if len < -1 {
        return Err(RespError::Invalid("array length < -1".to_string()));
    }

    let mut items = Vec::with_capacity(len as usize);
    for _ in 0..len {
        let (item, consumed) = parse_frame(&input[next..])?;
        items.push(item);
        next += consumed;
    }
    Ok((RespValue::Array(Some(items)), next))
}

fn parse_line(input: &[u8], start: usize) -> Result<(&[u8], usize), RespError> {
    let mut idx = start;
    while idx + 1 < input.len() {
        if input[idx] == b'\r' && input[idx + 1] == b'\n' {
            return Ok((&input[start..idx], idx + 2));
        }
        idx += 1;
    }
    Err(RespError::Incomplete)
}

fn parse_int_line(input: &[u8], start: usize) -> Result<(i64, usize), RespError> {
    let (line, next) = parse_line(input, start)?;
    let text = to_utf8(line)?;
    let value = text
        .parse::<i64>()
        .map_err(|_| RespError::Invalid("invalid integer".to_string()))?;
    Ok((value, next))
}

fn to_utf8(bytes: &[u8]) -> Result<String, RespError> {
    str::from_utf8(bytes)
        .map(|s| s.to_string())
        .map_err(|_| RespError::Invalid("invalid utf-8".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_simple_string() {
        let input = b"+OK\r\n";
        let (value, consumed) = parse_frame(input).expect("parse");
        assert_eq!(consumed, input.len());
        assert_eq!(value, RespValue::SimpleString("OK".to_string()));
    }

    #[test]
    fn parse_integer() {
        let input = b":42\r\n";
        let (value, consumed) = parse_frame(input).expect("parse");
        assert_eq!(consumed, input.len());
        assert_eq!(value, RespValue::Integer(42));
    }

    #[test]
    fn parse_bulk_string() {
        let input = b"$6\r\nfoobar\r\n";
        let (value, consumed) = parse_frame(input).expect("parse");
        assert_eq!(consumed, input.len());
        assert_eq!(value, RespValue::BulkString(Some(b"foobar".to_vec())));
    }

    #[test]
    fn parse_null_bulk_string() {
        let input = b"$-1\r\n";
        let (value, consumed) = parse_frame(input).expect("parse");
        assert_eq!(consumed, input.len());
        assert_eq!(value, RespValue::BulkString(None));
    }

    #[test]
    fn parse_array_of_bulk_strings() {
        let input = b"*2\r\n$3\r\nGET\r\n$3\r\nkey\r\n";
        let (value, consumed) = parse_frame(input).expect("parse");
        assert_eq!(consumed, input.len());
        assert_eq!(
            value,
            RespValue::Array(Some(vec![
                RespValue::BulkString(Some(b"GET".to_vec())),
                RespValue::BulkString(Some(b"key".to_vec())),
            ]))
        );
    }

    #[test]
    fn parse_incomplete_frame() {
        let input = b"$5\r\nhe";
        assert_eq!(parse_frame(input), Err(RespError::Incomplete));
    }

    #[test]
    fn encode_simple_string() {
        let value = RespValue::SimpleString("OK".to_string());
        assert_eq!(encode_frame(&value), b"+OK\r\n");
    }

    #[test]
    fn encode_array() {
        let value = RespValue::Array(Some(vec![
            RespValue::BulkString(Some(b"PING".to_vec())),
            RespValue::BulkString(Some(b"hello".to_vec())),
        ]));
        assert_eq!(encode_frame(&value), b"*2\r\n$4\r\nPING\r\n$5\r\nhello\r\n");
    }
}
