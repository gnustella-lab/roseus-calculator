use std::time::{Duration, Instant};

use crate::error::CalcError;

/// Port of `EvaluationBudget` (`lib/evaluation-budget.vala`).
///
/// A budget bounds the work an evaluation may perform. A default budget is
/// unlimited; search and other untrusted callers can opt into tighter limits.
#[derive(Debug, Clone, Default)]
pub struct EvaluationBudget {
    pub deadline: Option<Instant>,
    pub max_steps: u64,
    pub max_factorial: u64,
    pub max_power_exponent: u64,
    pub max_permutation: u64,
    steps: u64,
    cancelled: bool,
}

impl EvaluationBudget {
    pub fn with_timeout(timeout: Duration) -> Self {
        EvaluationBudget {
            deadline: Some(Instant::now() + timeout),
            ..EvaluationBudget::default()
        }
    }

    pub fn for_search(timeout: Duration) -> Self {
        EvaluationBudget {
            max_steps: 100_000,
            max_factorial: 10_000,
            max_power_exponent: 100_000,
            max_permutation: 10_000,
            ..EvaluationBudget::with_timeout(timeout)
        }
    }

    pub fn cancel(&mut self) {
        self.cancelled = true;
    }

    pub fn check(&self) -> Result<(), CalcError> {
        if self.cancelled {
            return Err(CalcError::TimedOut);
        }
        if let Some(deadline) = self.deadline {
            if Instant::now() >= deadline {
                return Err(CalcError::TimedOut);
            }
        }
        Ok(())
    }

    pub fn charge(&mut self, count: u64) -> Result<(), CalcError> {
        self.check()?;
        if self.max_steps > 0 {
            self.steps = self.steps.saturating_add(count);
            if self.steps > self.max_steps {
                return Err(CalcError::ResourceLimit(
                    "Evaluation requires too many steps".to_string(),
                ));
            }
        }
        Ok(())
    }

    pub fn check_factorial(&self, value: u64) -> Result<(), CalcError> {
        if self.max_factorial > 0 && value > self.max_factorial {
            return Err(CalcError::ResourceLimit(
                "Factorial is too large".to_string(),
            ));
        }
        Ok(())
    }

    pub fn check_power_exponent(&self, exponent: u64) -> Result<(), CalcError> {
        if self.max_power_exponent > 0 && exponent > self.max_power_exponent {
            return Err(CalcError::ResourceLimit(
                "Exponent is too large".to_string(),
            ));
        }
        Ok(())
    }
}
