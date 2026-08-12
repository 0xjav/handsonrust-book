use serde::{Deserialize, Serialize};

const MAX_INACTIVITY_DAYS: f64 = 365.0;

#[derive(Debug, Deserialize)]
pub struct DormancySignals {
    pub days_since_proposal: u32,
    pub days_since_treasury_activity: u32,
    pub days_since_signer_activity: u32,
    /// Voter participation in the most recent proposal, from 0 through 1.
    pub recent_voter_participation: f64,
    pub governance_reachable: bool,
}

#[derive(Debug, Serialize)]
pub struct DormancyAssessment {
    pub score: u8,
    pub classification: &'static str,
    pub reasons: Vec<&'static str>,
}

pub fn assess(signals: &DormancySignals) -> Result<DormancyAssessment, &'static str> {
    if !(0.0..=1.0).contains(&signals.recent_voter_participation) {
        return Err("recent_voter_participation must be between 0 and 1");
    }

    let inactivity = |days: u32| (f64::from(days) / MAX_INACTIVITY_DAYS).min(1.0);
    let mut weighted_score = inactivity(signals.days_since_proposal) * 30.0
        + inactivity(signals.days_since_treasury_activity) * 20.0
        + inactivity(signals.days_since_signer_activity) * 15.0
        + (1.0 - signals.recent_voter_participation) * 20.0;

    if !signals.governance_reachable {
        weighted_score += 15.0;
    }

    let score = weighted_score.round().clamp(0.0, 100.0) as u8;
    let classification = match score {
        0..=39 => "active",
        40..=69 => "needs review",
        _ => "potentially dormant",
    };

    let mut reasons = Vec::new();
    if signals.days_since_proposal >= 180 {
        reasons.push("no recent governance proposals");
    }
    if signals.days_since_treasury_activity >= 180 {
        reasons.push("no recent treasury activity");
    }
    if signals.days_since_signer_activity >= 180 {
        reasons.push("no recent signer activity");
    }
    if signals.recent_voter_participation < 0.1 {
        reasons.push("low recent voter participation");
    }
    if !signals.governance_reachable {
        reasons.push("governance may be unable to execute");
    }

    Ok(DormancyAssessment {
        score,
        classification,
        reasons,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_dao_scores_low() {
        let result = assess(&DormancySignals {
            days_since_proposal: 7,
            days_since_treasury_activity: 2,
            days_since_signer_activity: 10,
            recent_voter_participation: 0.65,
            governance_reachable: true,
        })
        .unwrap();
        assert_eq!(result.classification, "active");
        assert!(result.score < 40);
    }

    #[test]
    fn inactive_unreachable_dao_is_only_potentially_dormant() {
        let result = assess(&DormancySignals {
            days_since_proposal: 500,
            days_since_treasury_activity: 500,
            days_since_signer_activity: 500,
            recent_voter_participation: 0.0,
            governance_reachable: false,
        })
        .unwrap();
        assert_eq!(result.score, 100);
        assert_eq!(result.classification, "potentially dormant");
        assert_eq!(result.reasons.len(), 5);
    }

    #[test]
    fn rejects_invalid_participation() {
        let result = assess(&DormancySignals {
            days_since_proposal: 0,
            days_since_treasury_activity: 0,
            days_since_signer_activity: 0,
            recent_voter_participation: 1.1,
            governance_reachable: true,
        });
        assert!(result.is_err());
    }
}
