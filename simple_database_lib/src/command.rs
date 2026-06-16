use crate::db::Db;
use bytes::Bytes;
use mini_redis::Frame;
use std::time::Duration;

// Internal representation of the small Redis command set this server supports.
pub(crate) enum Command {
    Ping(Option<Bytes>),
    Get(String),
    Set {
        key: String,
        value: Bytes,
        expires_in: Option<Duration>,
    },
    Del(Vec<String>),
    Exists(Vec<String>),
    Quit,
}

impl Command {
    pub(crate) fn parse(frame: Frame) -> Result<Self, String> {
        // Redis commands arrive as arrays, for example:
        // ["SET", "hello", "world"]
        let mut frames = match frame {
            Frame::Array(frames) => frames.into_iter(),
            _ => return Err("ERR expected array command".to_string()),
        };

        // Command names are case-insensitive in Redis.
        let name = frames
            .next()
            .ok_or_else(|| "ERR empty command".to_string())
            .and_then(frame_to_string)?
            .to_ascii_uppercase();

        let args: Vec<Frame> = frames.collect();

        match name.as_str() {
            "PING" => parse_ping(args),
            "GET" => parse_get(args),
            "SET" => parse_set(args),
            "DEL" => parse_keys(args).map(Command::Del),
            "EXISTS" => parse_keys(args).map(Command::Exists),
            "QUIT" => {
                expect_arg_count(&args, 0, "QUIT")?;
                Ok(Command::Quit)
            }
            _ => Err(format!("ERR unknown command '{name}'")),
        }
    }

    pub(crate) fn is_quit(&self) -> bool {
        matches!(self, Command::Quit)
    }

    pub(crate) async fn apply(self, db: &Db) -> Frame {
        // Execute a parsed command and convert the result back into a RESP frame.
        match self {
            Command::Ping(message) => match message {
                Some(message) => Frame::Bulk(message),
                None => Frame::Simple("PONG".to_string()),
            },
            Command::Get(key) => match db.get(&key).await {
                Some(value) => Frame::Bulk(value),
                None => Frame::Null,
            },
            Command::Set {
                key,
                value,
                expires_in,
            } => {
                db.set(key, value, expires_in).await;
                Frame::Simple("OK".to_string())
            }
            Command::Del(keys) => Frame::Integer(db.del(keys).await),
            Command::Exists(keys) => Frame::Integer(db.exists(keys).await),
            Command::Quit => Frame::Simple("OK".to_string()),
        }
    }
}

fn parse_ping(args: Vec<Frame>) -> Result<Command, String> {
    // PING can be called as PING or PING message.
    match args.len() {
        0 => Ok(Command::Ping(None)),
        1 => Ok(Command::Ping(Some(frame_to_bytes(
            args.into_iter().next().unwrap(),
        )?))),
        _ => Err("ERR wrong number of arguments for 'PING' command".to_string()),
    }
}

fn parse_get(args: Vec<Frame>) -> Result<Command, String> {
    expect_arg_count(&args, 1, "GET")?;
    let key = frame_to_string(args.into_iter().next().unwrap())?;
    Ok(Command::Get(key))
}

fn parse_set(args: Vec<Frame>) -> Result<Command, String> {
    // Minimum valid SET form is: SET key value
    if args.len() < 2 {
        return Err("ERR wrong number of arguments for 'SET' command".to_string());
    }

    let mut args = args.into_iter();
    let key = frame_to_string(args.next().unwrap())?;
    let value = frame_to_bytes(args.next().unwrap())?;
    let rest: Vec<Frame> = args.collect();
    let expires_in = parse_set_options(rest)?;

    Ok(Command::Set {
        key,
        value,
        expires_in,
    })
}

fn parse_set_options(args: Vec<Frame>) -> Result<Option<Duration>, String> {
    // Currently supported options:
    // EX seconds
    // PX milliseconds
    let mut expires_in = None;
    let mut args = args.into_iter();

    while let Some(option) = args.next() {
        let option = frame_to_string(option)?.to_ascii_uppercase();
        let value = args
            .next()
            .ok_or_else(|| "ERR syntax error".to_string())
            .and_then(frame_to_u64)?;

        match option.as_str() {
            "EX" => expires_in = Some(Duration::from_secs(value)),
            "PX" => expires_in = Some(Duration::from_millis(value)),
            _ => return Err(format!("ERR unsupported SET option '{option}'")),
        }
    }

    Ok(expires_in)
}

fn parse_keys(args: Vec<Frame>) -> Result<Vec<String>, String> {
    // DEL and EXISTS both accept one or more keys.
    if args.is_empty() {
        return Err("ERR expected at least one key".to_string());
    }

    args.into_iter().map(frame_to_string).collect()
}

fn expect_arg_count(args: &[Frame], expected: usize, command: &str) -> Result<(), String> {
    if args.len() == expected {
        Ok(())
    } else {
        Err(format!(
            "ERR wrong number of arguments for '{command}' command"
        ))
    }
}

fn frame_to_string(frame: Frame) -> Result<String, String> {
    // Command names and keys need to be valid UTF-8 strings.
    match frame {
        Frame::Bulk(bytes) => String::from_utf8(bytes.to_vec())
            .map_err(|_| "ERR command contains invalid UTF-8".to_string()),
        Frame::Simple(value) => Ok(value),
        Frame::Integer(value) => Ok(value.to_string()),
        _ => Err("ERR expected bulk string".to_string()),
    }
}

fn frame_to_bytes(frame: Frame) -> Result<Bytes, String> {
    // Values stay as bytes so SET can store more than plain text.
    match frame {
        Frame::Bulk(bytes) => Ok(bytes),
        Frame::Simple(value) => Ok(Bytes::from(value)),
        Frame::Integer(value) => Ok(Bytes::from(value.to_string())),
        _ => Err("ERR expected bulk string".to_string()),
    }
}

fn frame_to_u64(frame: Frame) -> Result<u64, String> {
    // Expiration durations must be positive integer values.
    frame_to_string(frame).and_then(|value| {
        value
            .parse()
            .map_err(|_| "ERR value is not an integer or out of range".to_string())
    })
}
