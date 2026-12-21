use std::{collections::HashSet, io};

use axum::body::Bytes;
use futures_util::{Stream, StreamExt, pin_mut};
use serde_json::Value;

use crate::usage::{Chunk, Tokens};

const MAX_EVENT_BYTES: usize = 1024 * 1024;

pub fn validated(
    upstream: impl Stream<Item = reqwest::Result<Bytes>> + Send,
    report_error: impl Fn(&'static str) + Send,
) -> impl Stream<Item = Result<Chunk, io::Error>> + Send {
    async_stream::try_stream! {
        pin_mut!(upstream);
        let mut event = Vec::new();
        let mut tools_seen = HashSet::new();
        let mut pending_cr = false;
        let mut line_is_empty = true;

        loop {
            let next = upstream.next().await;
            let eof = next.is_none();
            let chunk = match next {
                Some(Ok(chunk)) => chunk,
                Some(Err(err)) => {
                    report_error("upstream_body_error");
                    Err(io::Error::other(err))?
                }
                None => Bytes::new(),
            };
            // A CR at a chunk boundary is kept pending so CRLF stays in the same event.
            for byte in chunk.iter().copied().map(Some).chain(eof.then_some(None)) {
                if pending_cr && byte != Some(b'\n') {
                    if line_is_empty {
                        yield finish_event(&mut event, &mut tools_seen, &report_error)?;
                    }
                    line_is_empty = true;
                }
                pending_cr = byte == Some(b'\r');
                let Some(byte) = byte else { break };
                event.push(byte);
                if event.len() > MAX_EVENT_BYTES {
                    let reason = "sse_event_too_large";
                    report_error(reason);
                    Err(io::Error::other(reason))?;
                }
                match byte {
                    b'\n' => {
                        if line_is_empty {
                            yield finish_event(&mut event, &mut tools_seen, &report_error)?;
                        }
                        line_is_empty = true;
                    }
                    b'\r' => {}
                    _ => line_is_empty = false,
                }
            }
            if eof {
                if !event.is_empty() {
                    yield Chunk::from(Bytes::from(event));
                }
                break;
            }
        }
    }
}

fn finish_event(
    event: &mut Vec<u8>,
    tools_seen: &mut HashSet<u64>,
    report_error: &impl Fn(&'static str),
) -> io::Result<Chunk> {
    let event = Bytes::from(std::mem::take(event));
    let mut data = Vec::new();
    let fields = event.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&event);
    for line in fields.split(|byte| matches!(byte, b'\r' | b'\n')) {
        if let Some(value) = line.strip_prefix(b"data:") {
            data.extend_from_slice(value.strip_prefix(b" ").unwrap_or(value));
            data.push(b'\n');
        }
    }
    let Ok(chunk) = serde_json::from_slice::<Value>(&data) else {
        return Ok(event.into());
    };
    if let Some(choices) = chunk["choices"].as_array() {
        for choice in choices {
            let index = choice["index"].as_u64().unwrap_or(0);
            if choice["delta"]["tool_calls"]
                .as_array()
                .is_some_and(|calls| {
                    calls.iter().any(|call| {
                        [
                            &call["id"],
                            &call["function"]["name"],
                            &call["function"]["arguments"],
                        ]
                        .iter()
                        .any(|field| field.as_str().is_some_and(|text| !text.is_empty()))
                    })
                })
            {
                tools_seen.insert(index);
            }
            if choice["finish_reason"] == "tool_calls" && !tools_seen.remove(&index) {
                let reason = "empty_tool_calls";
                report_error(reason);
                return Err(io::Error::other(reason));
            }
        }
    }
    Ok(Chunk {
        bytes: event,
        tokens: Tokens::from_json(&chunk),
    })
}
