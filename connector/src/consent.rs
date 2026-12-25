//! 16-Capability Revocable Consent Matrix & Privacy Auto-Redaction (`docs/07 §4.1`).

use std::collections::BTreeMap;

use crate::registry::SenseContext;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConsentDecision {
    Allow,
    Ask,
    Deny,
}

impl ConsentDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Ask => "ask",
            Self::Deny => "deny",
        }
    }

    pub fn from_str_strict(s: &str) -> Option<Self> {
        match s {
            "allow" => Some(Self::Allow),
            "ask" => Some(Self::Ask),
            "deny" => Some(Self::Deny),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CapabilityKey {
    CameraRgb,
    CameraDepth,
    ScreenCapture,
    MicAmbient,
    MicStt,
    SpeakerTts,
    MouseKeyboard,
    AccessibilityUi,
    ClipboardRead,
    FileRead,
    FileWrite,
    NotificationsRead,
    SmsComms,
    LocationGps,
    NetworkControl,
    IrreversibleActuation,
}

impl CapabilityKey {
    pub const ALL: [CapabilityKey; 16] = [
        Self::CameraRgb,
        Self::CameraDepth,
        Self::ScreenCapture,
        Self::MicAmbient,
        Self::MicStt,
        Self::SpeakerTts,
        Self::MouseKeyboard,
        Self::AccessibilityUi,
        Self::ClipboardRead,
        Self::FileRead,
        Self::FileWrite,
        Self::NotificationsRead,
        Self::SmsComms,
        Self::LocationGps,
        Self::NetworkControl,
        Self::IrreversibleActuation,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::CameraRgb => "camera_rgb",
            Self::CameraDepth => "camera_depth",
            Self::ScreenCapture => "screen_capture",
            Self::MicAmbient => "mic_ambient",
            Self::MicStt => "mic_stt",
            Self::SpeakerTts => "speaker_tts",
            Self::MouseKeyboard => "mouse_keyboard",
            Self::AccessibilityUi => "accessibility_ui",
            Self::ClipboardRead => "clipboard_read",
            Self::FileRead => "file_read",
            Self::FileWrite => "file_write",
            Self::NotificationsRead => "notifications_read",
            Self::SmsComms => "sms_comms",
            Self::LocationGps => "location_gps",
            Self::NetworkControl => "network_control",
            Self::IrreversibleActuation => "irreversible_actuation",
        }
    }

    pub fn from_str_strict(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrivacyCheck {
    Permitted,
    Masked {
        channel_health: &'static str,
        reason: &'static str,
    },
    Denied {
        reason: &'static str,
    },
}

const SENSITIVE_WINDOW_TOKENS: &[&str] = &[
    "password",
    "passphrase",
    "keychain",
    "bitwarden",
    "1password",
    "keepass",
    "lastpass",
    "vault",
    "banking",
    "netbanking",
    "bank",
    "hdfc",
    "icici",
    "sbi",
    "bhim",
    "upi",
    "paytm",
    "phonepe",
    "gpay",
    "stripe",
    "paypal",
    "razorpay",
    "checkout",
    "wallet",
    "crypto",
    "card",
    "cvv",
    "cvv2",
    "otp",
    "pin",
    "myotp",
    "enterpin",
    "login",
    "log in",
    "signin",
    "sign in",
    "incognito",
    "private browsing",
    "पासवर्ड",
    "बैंक",
];

fn normalize_for_privacy(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        // Strip zero-width / format evasion chars (`\u{200B}`, `\u{200C}`, `\u{200D}`, `\u{FEFF}`).
        if matches!(ch, '\u{200B}'..='\u{200F}' | '\u{FEFF}' | '\u{00AD}') {
            continue;
        }
        // Fold ASCII fullwidth variants (`U+FF01..=U+FF5E` -> `0x21..=0x7E`).
        let folded = if ('\u{FF01}'..='\u{FF5E}').contains(&ch) {
            char::from_u32((ch as u32) - 0xFEE0).unwrap_or(ch)
        } else {
            ch
        };
        for lc in folded.to_lowercase() {
            out.push(lc);
        }
    }
    out
}

pub fn is_sensitive_window_title(title: Option<&str>) -> bool {
    let Some(t) = title else {
        return false;
    };
    let lower = normalize_for_privacy(t);
    SENSITIVE_WINDOW_TOKENS.iter().any(|tok| {
        if tok.is_ascii() && tok.len() <= 3 {
            lower
                .split(|c: char| !c.is_alphanumeric())
                .any(|w| w == *tok)
        } else {
            lower.contains(tok)
        }
    })
}

#[derive(Clone, Debug)]
pub struct ConsentMatrix {
    /// Fail-closed default: `Ask` for sensitive capabilities, `Deny` for `IrreversibleActuation`.
    decisions: BTreeMap<CapabilityKey, ConsentDecision>,
}

impl Default for ConsentMatrix {
    fn default() -> Self {
        let mut decisions = BTreeMap::new();
        for cap in CapabilityKey::ALL {
            let def = match cap {
                CapabilityKey::IrreversibleActuation => ConsentDecision::Deny,
                // Ambient microphone MUST default fail-closed to Ask (never silently Allow!).
                // Offline local SpeakerTts stays Allow; cloud egress TTS is gated separately by NetworkControl.
                CapabilityKey::SpeakerTts => ConsentDecision::Allow,
                _ => ConsentDecision::Ask,
            };
            decisions.insert(cap, def);
        }
        Self { decisions }
    }
}

impl ConsentMatrix {
    pub fn from_profile_defaults(defaults: &BTreeMap<String, String>) -> Self {
        let mut m = Self::default();
        for (k, v) in defaults {
            if let (Some(cap), Some(dec)) = (
                CapabilityKey::from_str_strict(k),
                ConsentDecision::from_str_strict(v),
            ) {
                m.decisions.insert(cap, dec);
            }
        }
        m
    }

    pub fn set(&mut self, cap: CapabilityKey, dec: ConsentDecision) {
        self.decisions.insert(cap, dec);
    }

    pub fn get(&self, cap: CapabilityKey) -> ConsentDecision {
        self.decisions
            .get(&cap)
            .copied()
            .unwrap_or(ConsentDecision::Deny)
    }

    pub fn revoke(&mut self, cap: CapabilityKey) {
        self.decisions.insert(cap, ConsentDecision::Deny);
    }

    /// Evaluates consent + dynamic privacy context + foreground window title redaction.
    pub fn check_capture(
        &self,
        cap: CapabilityKey,
        context: SenseContext,
        active_window_title: Option<&str>,
    ) -> PrivacyCheck {
        match self.get(cap) {
            ConsentDecision::Deny => {
                return PrivacyCheck::Denied {
                    reason: "consent_revoked",
                };
            }
            ConsentDecision::Ask => {
                return PrivacyCheck::Denied {
                    reason: "consent_required",
                };
            }
            ConsentDecision::Allow => {}
        }

        let sensitive_cap = matches!(
            cap,
            CapabilityKey::ScreenCapture
                | CapabilityKey::ClipboardRead
                | CapabilityKey::CameraRgb
                | CapabilityKey::CameraDepth
                | CapabilityKey::MicAmbient
                | CapabilityKey::MicStt
                | CapabilityKey::AccessibilityUi
                | CapabilityKey::NotificationsRead
                | CapabilityKey::SmsComms
                | CapabilityKey::LocationGps
        );
        if sensitive_cap && context.is_privacy_sensitive() {
            return PrivacyCheck::Masked {
                channel_health: "Occluded",
                reason: "privacy_masked",
            };
        }
        if matches!(
            cap,
            CapabilityKey::ScreenCapture
                | CapabilityKey::ClipboardRead
                | CapabilityKey::AccessibilityUi
                | CapabilityKey::NotificationsRead
                | CapabilityKey::CameraRgb
                | CapabilityKey::CameraDepth
                | CapabilityKey::MicAmbient
                | CapabilityKey::MicStt
        ) && is_sensitive_window_title(active_window_title)
        {
            return PrivacyCheck::Masked {
                channel_health: "Occluded",
                reason: "privacy_masked",
            };
        }
        PrivacyCheck::Permitted
    }

    /// Evaluates actuation consent with explicit `Deny` NEVER bypassed by `human_confirmed`.
    pub fn check_actuation(
        &self,
        cap: CapabilityKey,
        irreversible: bool,
        human_confirmed: bool,
    ) -> PrivacyCheck {
        self.check_actuation_in_context(cap, irreversible, human_confirmed, SenseContext::Office, None)
    }

    pub fn check_actuation_in_context(
        &self,
        cap: CapabilityKey,
        irreversible: bool,
        human_confirmed: bool,
        context: SenseContext,
        active_window_title: Option<&str>,
    ) -> PrivacyCheck {
        if irreversible {
            match self.get(CapabilityKey::IrreversibleActuation) {
                ConsentDecision::Deny => {
                    return PrivacyCheck::Denied {
                        reason: "irreversible_consent_denied",
                    };
                }
                ConsentDecision::Ask if !human_confirmed => {
                    return PrivacyCheck::Denied {
                        reason: "irreversible_consent_required",
                    };
                }
                _ => {}
            }
        }
        if context.is_privacy_sensitive()
            && matches!(
                cap,
                CapabilityKey::MouseKeyboard
                    | CapabilityKey::AccessibilityUi
                    | CapabilityKey::FileWrite
                    | CapabilityKey::SmsComms
                    | CapabilityKey::NetworkControl
            )
            && !human_confirmed
        {
            return PrivacyCheck::Masked {
                channel_health: "Occluded",
                reason: "privacy_masked",
            };
        }
        if is_sensitive_window_title(active_window_title)
            && matches!(
                cap,
                CapabilityKey::MouseKeyboard
                    | CapabilityKey::AccessibilityUi
                    | CapabilityKey::FileWrite
                    | CapabilityKey::SmsComms
                    | CapabilityKey::NetworkControl
            )
            && !human_confirmed
        {
            return PrivacyCheck::Masked {
                channel_health: "Occluded",
                reason: "privacy_masked",
            };
        }
        match self.get(cap) {
            ConsentDecision::Allow => PrivacyCheck::Permitted,
            ConsentDecision::Ask if human_confirmed => PrivacyCheck::Permitted,
            ConsentDecision::Ask => PrivacyCheck::Denied {
                reason: "consent_required",
            },
            ConsentDecision::Deny => PrivacyCheck::Denied {
                reason: "consent_revoked",
            },
        }
    }

    /// Persists consent matrix atomically (CRC-32C framed).
    pub fn save_atomic(&self, path: impl AsRef<std::path::Path>) -> Result<(), String> {
        use std::io::Write;
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("create consent dir failed: {}", e))?;
            }
        }
        let entries: Vec<String> = self
            .decisions
            .iter()
            .map(|(k, v)| {
                format!(
                    "{}:{}",
                    crate::json::json_escape(k.as_str()),
                    crate::json::json_escape(v.as_str())
                )
            })
            .collect();
        let body = format!("{{\"schema_ver\":1,\"decisions\":{{{}}}}}", entries.join(","));
        let crc = crate::wire::crc32c(body.as_bytes());
        let mut raw = Vec::with_capacity(8 + body.len());
        raw.extend_from_slice(b"CSNT");
        raw.extend_from_slice(&crc.to_le_bytes());
        raw.extend_from_slice(body.as_bytes());
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&tmp)
            .map_err(|e| format!("open tmp consent failed: {}", e))?;
        f.write_all(&raw)
            .and_then(|_| f.flush())
            .and_then(|_| f.sync_all())
            .map_err(|e| {
                let _ = std::fs::remove_file(&tmp);
                format!("write tmp consent failed: {}", e)
            })?;
        drop(f);
        std::fs::rename(&tmp, path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("rename consent failed: {}", e)
        })
    }

    pub fn load_verified(path: impl AsRef<std::path::Path>) -> Result<Self, String> {
        let raw = std::fs::read(path.as_ref())
            .map_err(|e| format!("read consent failed: {}", e))?;
        if raw.len() < 8 || &raw[0..4] != b"CSNT" {
            return Err("invalid CSNT consent header".to_string());
        }
        let expected = u32::from_le_bytes(raw[4..8].try_into().unwrap());
        let payload = &raw[8..];
        if crate::wire::crc32c(payload) != expected {
            return Err("consent CRC mismatch".to_string());
        }
        let text = std::str::from_utf8(payload).map_err(|_| "consent invalid UTF-8")?;
        let val = crate::json::parse_json(text)?;
        let root = val.as_obj().ok_or("consent root must be object")?;
        crate::json::reject_unknown_fields(root, &["schema_ver", "decisions"], "ConsentMatrix")?;
        let map = root
            .get("decisions")
            .and_then(crate::json::JsonVal::as_obj)
            .ok_or("missing decisions map")?;
        let mut out = Self::default();
        for (k, v) in map {
            let cap = CapabilityKey::from_str_strict(k)
                .ok_or_else(|| format!("unknown capability '{}'", k))?;
            let dec = v
                .as_str()
                .and_then(ConsentDecision::from_str_strict)
                .ok_or_else(|| format!("invalid consent decision for '{}'", k))?;
            out.decisions.insert(cap, dec);
        }
        Ok(out)
    }
}
