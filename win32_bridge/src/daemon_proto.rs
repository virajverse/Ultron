//! Pure, `#![forbid(unsafe_code)]`, OS-independent protocol & CLI helpers shared
//! by `ultron_connectord` and its automated test suite (`AUD-T01`).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use ultron_connector::command_runner::AbortPolicyMode;
use ultron_connector::json::{JsonVal, parse_json};
use ultron_connector::registry::SenseContext;
use ultron_connector::wire::now_unix_ms;
use ultron_organ_mouth::SpeechPriority;

#[derive(Clone, Debug, PartialEq)]
pub enum DownlinkMsg {
    AbortIntent(String),
    Speak {
        id: String,
        text: String,
        priority: SpeechPriority,
        target_body_id: Option<String>,
    },
    Action {
        intent_id: String,
        effect: String,
        x: Option<f64>,
        y: Option<f64>,
        axes: Option<Vec<f64>>,
        coords_physical: bool,
        button: Option<String>,
        text: Option<String>,
        extra_parameters: BTreeMap<String, String>,
        issued_at_tick: Option<u64>,
        is_irreversible: bool,
        allow_irreversible: bool,
        max_effort: Option<f64>,
        max_duration_ms: u64,
        abort_on_reflex: bool,
        abort_policy: AbortPolicyMode,
        coordination_group_id: Option<String>,
        target_body_selection: Option<String>,
    },
}

pub fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    let b = hex.trim().as_bytes();
    if b.len() % 2 != 0 || b.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(b.len() / 2);
    for i in (0..b.len()).step_by(2) {
        let s = std::str::from_utf8(&b[i..i + 2]).ok()?;
        out.push(u8::from_str_radix(s, 16).ok()?);
    }
    Some(out)
}

pub fn validate_body_id(body_id: &str) -> bool {
    !body_id.is_empty()
        && body_id.len() <= 64
        && body_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub fn parse_sense_context(raw: &str) -> SenseContext {
    match raw.trim().to_ascii_lowercase().as_str() {
        "bedroom" => SenseContext::Bedroom,
        "office" => SenseContext::Office,
        "public" => SenseContext::Public,
        "transit" => SenseContext::Transit,
        "industrial" => SenseContext::Industrial,
        "payment" => SenseContext::Payment,
        "simulation" => SenseContext::Simulation,
        _ => SenseContext::Public, // fail conservatively when unrecognized
    }
}

pub fn parse_abort_policy_mode(raw: Option<&str>) -> AbortPolicyMode {
    match raw.unwrap_or("HaltImmediately") {
        "ReturnToSafeState" => AbortPolicyMode::ReturnToSafeState,
        "PauseAndReport" => AbortPolicyMode::PauseAndReport,
        _ => AbortPolicyMode::HaltImmediately,
    }
}

pub fn parse_downlink_messages(json_text: &str) -> Vec<DownlinkMsg> {
    let Ok(val) = parse_json(json_text) else {
        eprintln!("warning: failed to parse /intents/wait JSON payload");
        return Vec::new();
    };
    let Some(obj) = val.as_obj() else {
        return Vec::new();
    };
    let mut out = Vec::new();

    if let Some(arr) = obj.get("aborted_intents").and_then(JsonVal::as_arr) {
        for item in arr {
            if let Some(iid) = item
                .as_obj()
                .and_then(|o| o.get("intent_id"))
                .and_then(JsonVal::as_str)
            {
                out.push(DownlinkMsg::AbortIntent(iid.to_string()));
            }
        }
    }
    if let Some(arr) = obj.get("outbound_comm").and_then(JsonVal::as_arr) {
        for (idx, item) in arr.iter().enumerate() {
            let Some(co) = item.as_obj() else { continue; };
            let target = co
                .get("target_body_selection")
                .and_then(JsonVal::as_str)
                .map(str::to_string);
            let kind = co
                .get("intent_kind")
                .and_then(JsonVal::as_str)
                .unwrap_or("Report");
            let mut parts: Vec<String> = Vec::new();
            if let Some(q) = co
                .get("question_to_ask")
                .and_then(JsonVal::as_str)
                .filter(|s| !s.trim().is_empty())
            {
                parts.push(q.trim().to_string());
            }
            if let Some(claims) = co.get("grounded_claims").and_then(JsonVal::as_arr) {
                for c in claims {
                    if let Some(clo) = c.as_obj() {
                        if let Some(stmt) = clo
                            .get("statement")
                            .and_then(JsonVal::as_str)
                            .filter(|s| !s.trim().is_empty())
                        {
                            let status = clo
                                .get("status")
                                .and_then(JsonVal::as_str)
                                .unwrap_or("Unknown");
                            if status == "Verified" {
                                parts.push(stmt.trim().to_string());
                            } else {
                                parts.push(format!("[{}] {}", status, stmt.trim()));
                            }
                        }
                    }
                }
            }
            if let Some(unknowns) = co.get("explicit_unknowns").and_then(JsonVal::as_arr) {
                let u: Vec<&str> = unknowns
                    .iter()
                    .filter_map(JsonVal::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .collect();
                if !u.is_empty() {
                    parts.push(format!("Unknown: {}", u.join("; ")));
                }
            }
            if let Some(caveats) = co.get("caveats").and_then(JsonVal::as_arr) {
                let cv: Vec<&str> = caveats
                    .iter()
                    .filter_map(JsonVal::as_str)
                    .filter(|s| !s.trim().is_empty())
                    .collect();
                if !cv.is_empty() {
                    parts.push(format!("Caveat: {}", cv.join("; ")));
                }
            }
            if !parts.is_empty() {
                let priority = if kind == "RefuseSafeHold" {
                    SpeechPriority::SafetyCritical
                } else {
                    SpeechPriority::Normal
                };
                out.push(DownlinkMsg::Speak {
                    id: format!("comm_{}_{}", now_unix_ms(), idx),
                    text: parts.join(" "),
                    priority,
                    target_body_id: target,
                });
            }
        }
    }
    if let Some(arr) = obj.get("outbound_intents").and_then(JsonVal::as_arr) {
        for item in arr {
            let Some(io) = item.as_obj() else { continue; };
            let Some(iid) = io.get("intent_id").and_then(JsonVal::as_str) else { continue; };
            let effect = io.get("desired_effect").and_then(JsonVal::as_str).unwrap_or("");
            let params = io.get("parameters").and_then(JsonVal::as_obj);
            let num_param = |k: &str| -> Option<f64> {
                params.and_then(|p| p.get(k)).and_then(|v| {
                    v.as_f64()
                        .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
                })
            };
            let str_param = |k: &str| -> Option<String> {
                params
                    .and_then(|p| p.get(k))
                    .and_then(JsonVal::as_str)
                    .map(str::to_string)
            };
            let bool_param = |k: &str| -> Option<bool> {
                params.and_then(|p| p.get(k)).and_then(|v| {
                    v.as_bool().or_else(|| {
                        v.as_str().and_then(|s| match s {
                            "true" | "1" => Some(true),
                            "false" | "0" => Some(false),
                            _ => None,
                        })
                    })
                })
            };
            let coords_physical = str_param("coord_space").as_deref() == Some("physical")
                || bool_param("coords_physical") == Some(true);
            let axes = params
                .and_then(|p| p.get("axes"))
                .and_then(JsonVal::as_arr)
                .and_then(|arr| {
                    let mut v = Vec::with_capacity(arr.len());
                    for el in arr {
                        let n = el
                            .as_f64()
                            .or_else(|| el.as_str().and_then(|s| s.parse::<f64>().ok()))?;
                        if !n.is_finite() {
                            return None;
                        }
                        v.push(n);
                    }
                    (!v.is_empty()).then_some(v)
                });
            let mut extra_parameters = BTreeMap::new();
            if let Some(p_map) = params {
                for (pk, pv) in p_map {
                    if let Some(s) = pv.as_str() {
                        extra_parameters.insert(pk.clone(), s.to_string());
                    } else if let Some(n) = pv.as_f64() {
                        extra_parameters.insert(pk.clone(), n.to_string());
                    } else if let Some(b) = pv.as_bool() {
                        extra_parameters.insert(pk.clone(), b.to_string());
                    }
                }
            }
            let button = str_param("button");
            let issued_at_tick = io.get("issued_at_tick").and_then(JsonVal::as_u64);
            let rev_str = io.get("reversibility_class").and_then(JsonVal::as_str);
            // Fail closed on missing/unrecognized reversibility_class!
            let is_irreversible =
                !matches!(rev_str, Some("Reversible") | Some("PartiallyReversible"));
            let sb = io.get("safety_bounds").and_then(JsonVal::as_obj);
            let allow_irrev = sb
                .and_then(|s| s.get("allow_irreversible"))
                .and_then(JsonVal::as_bool)
                .unwrap_or(false);
            let max_effort = sb
                .and_then(|s| s.get("max_effort_ratio"))
                .and_then(JsonVal::as_f64);
            let max_dur_ticks = sb
                .and_then(|s| s.get("max_duration_ticks"))
                .and_then(JsonVal::as_u64)
                .unwrap_or(10);
            let max_duration_ms = max_dur_ticks.saturating_mul(250).clamp(250, 30_000);
            let abort_on_reflex = sb
                .and_then(|s| s.get("abort_on_reflex"))
                .and_then(JsonVal::as_bool)
                .unwrap_or(true);
            let abort_policy =
                parse_abort_policy_mode(io.get("abort_policy").and_then(JsonVal::as_str));
            let coordination_group_id = io
                .get("coordination_group_id")
                .and_then(JsonVal::as_str)
                .map(str::to_string);
            let target_body_selection = io
                .get("target_body_selection")
                .and_then(JsonVal::as_str)
                .map(str::to_string);
            out.push(DownlinkMsg::Action {
                intent_id: iid.to_string(),
                effect: effect.to_string(),
                x: num_param("x"),
                y: num_param("y"),
                axes,
                coords_physical,
                button,
                text: str_param("text"),
                extra_parameters,
                issued_at_tick,
                is_irreversible,
                allow_irreversible: allow_irrev,
                max_effort,
                max_duration_ms,
                abort_on_reflex,
                abort_policy,
                coordination_group_id,
                target_body_selection,
            });
        }
    }
    out
}
