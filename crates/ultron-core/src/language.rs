//! Pure Language Translation Boundary (`docs/04 §5`, Laws 14, 20).
//!
//! `Language != Intelligence`, `Language != Reasoning`, `Language != Meaning`.
//! - Inbound: validates candidate propositions + ambiguity markers without mutating World/Goals.
//! - Outbound: packages strictly Mind-authorized grounded assertions + explicit `Unknown` flags.
//! - Never routes non-linguistic physical actuation!

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{
    BodyId, EpistemicStatus, GroundedAssertion, LanguageInboundCandidate, LanguageOutboundSpec,
    OutboundCommKind, ReliabilityOrUnknown,
};

/// Inbound translation gate: keeps external claims strictly flagged as unverified hypotheses.
pub struct InboundProposal {
    pub surface_text: String,
    pub candidate_tokens: Vec<String>,
    pub treat_as_unverified_hypothesis: bool,
    pub ambiguity_markers: Vec<String>,
    pub is_question: bool,
    pub encoding_confidence: ReliabilityOrUnknown,
}

pub fn prepare_inbound_for_mind(candidate: &LanguageInboundCandidate) -> InboundProposal {
    let mut tokens = Vec::new();
    for p in &candidate.candidate_propositions {
        if let Some(s) = &p.subject_hint {
            tokens.push(s.clone());
        }
        tokens.push(p.predicate_hint.clone());
        if let Some(o) = &p.object_hint {
            tokens.push(o.clone());
        }
    }
    if tokens.is_empty() && !candidate.surface_text.trim().is_empty() {
        let split = crate::lexicon::tokenize_surface(&candidate.surface_text);
        if split.is_empty() {
            tokens.push(candidate.surface_text.trim().to_string());
        } else {
            tokens.extend(split);
        }
    }
    InboundProposal {
        surface_text: candidate.surface_text.clone(),
        candidate_tokens: tokens,
        // External statements crossing the boundary NEVER bypass Mind verification (`docs/03 §4.2`, `docs/06 §5.15`)!
        treat_as_unverified_hypothesis: true,
        ambiguity_markers: candidate.ambiguity_markers.clone(),
        is_question: candidate.is_question,
        encoding_confidence: candidate.encoding_confidence,
    }
}

/// Outbound translation builder ensuring unverified claims are NEVER presented as Verified facts.
pub fn build_outbound_spec(
    intent_kind: OutboundCommKind,
    claims: Vec<GroundedAssertion>,
    explicit_unknowns: Vec<String>,
    caveats: Vec<String>,
    question_to_ask: Option<String>,
) -> LanguageOutboundSpec {
    build_outbound_spec_for_body(
        intent_kind,
        claims,
        explicit_unknowns,
        caveats,
        question_to_ask,
        None,
    )
}

pub fn build_outbound_spec_for_body(
    intent_kind: OutboundCommKind,
    claims: Vec<GroundedAssertion>,
    explicit_unknowns: Vec<String>,
    mut caveats: Vec<String>,
    question_to_ask: Option<String>,
    target_body_selection: Option<BodyId>,
) -> LanguageOutboundSpec {
    for c in &claims {
        if matches!(
            c.status,
            EpistemicStatus::Hypothesis
                | EpistemicStatus::Stale
                | EpistemicStatus::Contradicted
                | EpistemicStatus::Unknown
                | EpistemicStatus::Superseded
        ) {
            caveats.push(alloc::format!(
                "non_verified_claim:{}:{:?}",
                c.statement, c.status
            ));
        }
    }
    LanguageOutboundSpec {
        intent_kind,
        grounded_claims: claims,
        explicit_unknowns,
        caveats,
        question_to_ask,
        target_body_selection,
    }
}
