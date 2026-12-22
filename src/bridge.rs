//! Explicit Messages -> Chat adapter. Unknown semantics fail closed.
use crate::{usage::Chunk, *};
use serde_json::Value as V;
use std::io;

pub fn error(status: StatusCode) -> Response {
    let kind = match status.as_u16() {
        401 => "authentication_error",
        403 => "permission_error",
        429 => "rate_limit_error",
        400..=499 => "invalid_request_error",
        _ => "api_error",
    };
    (status,Json(json!({"type":"error","error":{"type":kind,"message":format!("Messages bridge rejected request or upstream response ({status})")}}))).into_response()
}
fn fields(v: &V, allowed: &str) -> Option<()> {
    v.as_object()?
        .keys()
        .all(|k| allowed.split_whitespace().any(|a| a == k))
        .then_some(())
}
pub fn request(bytes: &Bytes) -> Option<(Bytes, bool)> {
    let mut v: V = serde_json::from_slice(bytes).ok()?;
    fields(
        &v,
        "model messages system max_tokens temperature top_p stream tools stop_sequences",
    )?;
    v["model"].as_str()?;
    if v["max_tokens"].as_u64()? == 0 {
        return None;
    }
    let mut messages = vec![];
    let obj = v.as_object_mut()?;
    let stream = obj.get("stream").map_or(Some(false), V::as_bool)?;
    if stream {
        obj.insert("stream_options".into(), json!({"include_usage":true}));
    }
    if let Some(s) = obj.remove("system") {
        messages.push(json!({"role":"system","content":s.as_str()?}));
    }
    if let Some(s) = obj.remove("stop_sequences") {
        obj.insert("stop".into(), s);
    }
    if let Some(tools) = obj.get_mut("tools") {
        for t in tools.as_array_mut()? {
            fields(t, "name description input_schema")?;
            let mut f =
                json!({"name":t["name"].as_str()?,"parameters":t["input_schema"].as_object()?});
            if let Some(d) = t.get("description") {
                f["description"] = json!(d.as_str()?);
            }
            *t = json!({"type":"function","function":f});
        }
    }
    let input = obj.remove("messages")?;
    if input.as_array()?.is_empty() {
        return None;
    }
    for m in input.as_array()? {
        fields(m, "role content")?;
        let role = m["role"].as_str()?;
        if !matches!(role, "assistant" | "user") {
            return None;
        }
        if m["content"].is_string() {
            messages.push(m.clone());
            continue;
        }
        let mut text = vec![];
        let mut calls = vec![];
        let blocks = m["content"].as_array()?;
        if blocks.is_empty() {
            return None;
        }
        for b in blocks {
            match b["type"].as_str()? {
                "text" if calls.is_empty() => {
                    fields(b, "type text")?;
                    text.push(b["text"].as_str()?);
                }
                "tool_use" if role == "assistant" => {
                    fields(b, "type id name input")?;
                    b["input"].as_object()?;
                    calls.push(json!({"id":b["id"].as_str()?,"type":"function","function":{"name":b["name"].as_str()?,"arguments":b["input"].to_string()}}));
                }
                "tool_result" if role == "user" && text.is_empty() => {
                    fields(b, "type tool_use_id content")?;
                    messages.push(json!({"role":"tool","tool_call_id":b["tool_use_id"].as_str()?,"content":b["content"].as_str()?}));
                }
                _ => return None,
            }
        }
        if !text.is_empty() || !calls.is_empty() {
            let mut out = json!({"role":role,"content":text.concat()});
            if !calls.is_empty() {
                out["tool_calls"] = json!(calls);
            }
            messages.push(out);
        }
    }
    obj.insert("messages".into(), json!(messages));
    Some((v.to_string().into(), stream))
}
fn reason(v: &V, tools: bool) -> Option<&'static str> {
    match v.as_str()? {
        "stop" if !tools => Some("end_turn"),
        "length" => Some("max_tokens"),
        "tool_calls" if tools => Some("tool_use"),
        _ => None,
    }
}
fn usage(v: &V) -> Option<V> {
    Some(
        json!({"input_tokens":v["prompt_tokens"].as_u64()?,"output_tokens":v["completion_tokens"].as_u64()?}),
    )
}
fn arguments(s: &str) -> Option<V> {
    let v: V = serde_json::from_str(s).ok()?;
    v.is_object().then_some(v)
}
fn answer(v: V) -> Option<V> {
    if v.get("error").is_some() || v["choices"].as_array()?.len() != 1 {
        return None;
    }
    let c = &v["choices"][0];
    let m = &c["message"];
    let mut blocks = vec![];
    if let Some(s) = m["content"].as_str() {
        blocks.push(json!({"type":"text","text":s}));
    }
    let mut tools = false;
    if let Some(calls) = m["tool_calls"].as_array() {
        for t in calls {
            tools = true;
            blocks.push(json!({"type":"tool_use","id":t["id"].as_str()?,"name":t["function"]["name"].as_str()?,"input":arguments(t["function"]["arguments"].as_str()?)?}));
        }
    }
    if blocks.is_empty() {
        return None;
    }
    let mut msg = json!({"id":v["id"].as_str()?,"model":v["model"].as_str()?,"role":"assistant","type":"message","content":blocks,"stop_reason":reason(&c["finish_reason"],tools)?,"stop_sequence":null});
    if !v["usage"].is_null() {
        msg["usage"] = usage(&v["usage"])?;
    }
    Some(msg)
}
pub async fn json_body(mut r: reqwest::Response) -> Option<Bytes> {
    let mut bytes = vec![];
    while let Some(b) = r.chunk().await.ok()? {
        if bytes.len() + b.len() > 4 * 1024 * 1024 {
            return None;
        }
        bytes.extend_from_slice(&b);
    }
    Some(
        answer(serde_json::from_slice(&bytes).ok()?)?
            .to_string()
            .into(),
    )
}

#[derive(Default)]
struct Events {
    started: bool,
    text: bool,
    args: Option<String>,
    stop: Option<&'static str>,
    counts: Option<V>,
    done: bool,
}
fn emit(out: &mut String, v: V) {
    out.push_str(&format!(
        "event: {}\ndata: {v}\n\n",
        v["type"].as_str().unwrap_or_default()
    ));
}
impl Events {
    fn push(&mut self, raw: &[u8]) -> Option<String> {
        let s = std::str::from_utf8(raw)
            .ok()?
            .trim_start_matches('\u{feff}');
        let data = s
            .split(['\r', '\n'])
            .filter_map(|l| l.strip_prefix("data:"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut out = String::new();
        if data.is_empty() {
            return Some(out);
        }
        if data.trim() == "[DONE]" {
            let mut d = json!({"type":"message_delta","delta":{"stop_reason":self.stop?,"stop_sequence":null}});
            if let Some(u) = self.counts.take() {
                d["usage"] = u;
            }
            emit(&mut out, d);
            emit(&mut out, json!({"type":"message_stop"}));
            self.done = true;
            return Some(out);
        }
        let v: V = serde_json::from_str(&data).ok()?;
        if v.get("error").is_some() {
            return None;
        }
        if !v["usage"].is_null() {
            self.counts = Some(usage(&v["usage"])?);
        }
        let choices = v["choices"].as_array()?;
        if choices.is_empty() {
            return Some(out);
        }
        if choices.len() != 1 || self.stop.is_some() {
            return None;
        }
        if !self.started {
            emit(
                &mut out,
                json!({"type":"message_start","message":{"id":v["id"].as_str()?,"model":v["model"].as_str()?,"type":"message","role":"assistant","content":[],"stop_reason":null,"stop_sequence":null}}),
            );
            self.started = true;
        }
        let c = &choices[0];
        let d = &c["delta"];
        if let Some(t) = d["content"].as_str().filter(|s| !s.is_empty()) {
            if self.args.is_some() {
                return None;
            }
            if !self.text {
                emit(
                    &mut out,
                    json!({"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}),
                );
                self.text = true;
            }
            emit(
                &mut out,
                json!({"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":t}}),
            );
        }
        if let Some(calls) = d["tool_calls"].as_array() {
            if calls.len() != 1 || calls[0]["index"] != 0 {
                return None;
            }
            let t = &calls[0];
            let f = &t["function"];
            let i = usize::from(self.text);
            if self.args.is_none() {
                if self.text {
                    emit(&mut out, json!({"type":"content_block_stop","index":0}));
                }
                emit(
                    &mut out,
                    json!({"type":"content_block_start","index":i,"content_block":{"type":"tool_use","id":t["id"].as_str()?,"name":f["name"].as_str()?,"input":{}}}),
                );
                self.args = Some(String::new());
            } else if !t["id"].is_null() || !f["name"].is_null() {
                return None;
            }
            if let Some(a) = f["arguments"].as_str() {
                let args = self.args.as_mut()?;
                args.push_str(a);
                if args.len() > 1048576 {
                    return None;
                }
                emit(
                    &mut out,
                    json!({"type":"content_block_delta","index":i,"delta":{"type":"input_json_delta","partial_json":a}}),
                );
            }
        }
        if !c["finish_reason"].is_null() {
            if let Some(a) = &self.args {
                arguments(a)?;
            } else if !self.text {
                return None;
            }
            self.stop = Some(reason(&c["finish_reason"], self.args.is_some())?);
            emit(
                &mut out,
                json!({"type":"content_block_stop","index":usize::from(self.text && self.args.is_some())}),
            );
        }
        Some(out)
    }
}
pub fn stream(
    input: impl Stream<Item = io::Result<Chunk>> + Send,
) -> impl Stream<Item = io::Result<Chunk>> + Send {
    async_stream::try_stream! {
        pin_mut!(input);let mut state=Events::default();
        while let Some(chunk)=input.next().await{
            let mut chunk=chunk?;
            let Some(out)=state.push(&chunk.bytes) else{
                yield Chunk::from(Bytes::from_static(b"event: error\ndata: {\"type\":\"error\",\"error\":{\"type\":\"api_error\",\"message\":\"Invalid upstream stream\"}}\n\n"));
                Err(io::Error::other("invalid chat event"))?;unreachable!()
            };
            chunk.bytes=out.into();yield chunk;
            if state.done{return}
        }
        Err(io::Error::other("missing chat terminator"))?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_data_never_completes() {
        for data in ["data: [DONE]", "data: nonsense", "data: {\"error\":{}}"] {
            assert!(Events::default().push(data.as_bytes()).is_none());
        }
        assert!(arguments("{").is_none());
        assert!(answer(json!({"choices":[]})).is_none());
        let v = json!({"model":"m","max_tokens":1,"messages":[{"role":"user","content":[{"type":"image"}]}]});
        assert!(request(&v.to_string().into()).is_none());
    }
}
