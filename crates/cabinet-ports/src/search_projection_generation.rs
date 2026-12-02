/// Pure lifecycle for rebuildable search generations. Storage adapters persist the chosen state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchProjectionGeneration {
    Absent,
    Building {
        active: Option<String>,
        shadow: String,
    },
    ShadowReady {
        active: Option<String>,
        shadow: String,
    },
    Validating {
        active: Option<String>,
        shadow: String,
    },
    Active(String),
    Degraded {
        active: String,
    },
    Rebuilding {
        active: String,
        shadow: String,
    },
    RecoveryRequired {
        active: Option<String>,
        failed_shadow: String,
    },
}

/// Input event to the pure search-generation lifecycle; I/O occurs after the returned transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationEvent {
    BuildRequested,
    BuildSucceeded,
    BuildFailed,
    ValidationRequested,
    ValidationSucceeded,
    ValidationFailed,
    CorruptionDetected,
    RebuildRequested,
    RecoveryRequested,
}

impl SearchProjectionGeneration {
    pub const fn absent() -> Self {
        Self::Absent
    }

    pub fn active(value: &str) -> Result<Self, GenerationError> {
        generation(value).map(Self::Active)
    }

    pub fn transition(self, event: GenerationEvent) -> Result<Self, GenerationError> {
        match (self, event) {
            (Self::Absent, GenerationEvent::BuildRequested) => Ok(Self::Building {
                active: None,
                shadow: "initial-shadow".to_string(),
            }),
            (Self::Active(active), GenerationEvent::BuildRequested) => Ok(Self::Building {
                shadow: shadow_name(&active),
                active: Some(active),
            }),
            (Self::Building { active, shadow }, GenerationEvent::BuildSucceeded) => {
                Ok(Self::ShadowReady { active, shadow })
            }
            (
                Self::Building {
                    active: None,
                    shadow,
                },
                GenerationEvent::BuildFailed,
            ) => Ok(Self::RecoveryRequired {
                active: None,
                failed_shadow: shadow,
            }),
            (
                Self::Building {
                    active: Some(active),
                    ..
                },
                GenerationEvent::BuildFailed,
            ) => Ok(Self::Degraded { active }),
            (Self::ShadowReady { active, shadow }, GenerationEvent::ValidationRequested) => {
                Ok(Self::Validating { active, shadow })
            }
            (Self::Validating { shadow, .. }, GenerationEvent::ValidationSucceeded) => {
                Ok(Self::Active(shadow))
            }
            (
                Self::Validating {
                    active: Some(active),
                    ..
                },
                GenerationEvent::ValidationFailed,
            ) => Ok(Self::Active(active)),
            (
                Self::Validating {
                    active: None,
                    shadow,
                },
                GenerationEvent::ValidationFailed,
            ) => Ok(Self::RecoveryRequired {
                active: None,
                failed_shadow: shadow,
            }),
            (Self::Active(active), GenerationEvent::CorruptionDetected) => {
                Ok(Self::Degraded { active })
            }
            (Self::Degraded { active }, GenerationEvent::RebuildRequested) => {
                Ok(Self::Rebuilding {
                    shadow: shadow_name(&active),
                    active,
                })
            }
            (Self::Rebuilding { active, shadow }, GenerationEvent::BuildSucceeded) => {
                Ok(Self::ShadowReady {
                    active: Some(active),
                    shadow,
                })
            }
            (Self::Rebuilding { active, .. }, GenerationEvent::BuildFailed) => {
                Ok(Self::Degraded { active })
            }
            (
                Self::RecoveryRequired {
                    active,
                    failed_shadow,
                },
                GenerationEvent::RecoveryRequested,
            ) => Ok(Self::Building {
                active,
                shadow: retry_shadow_name(&failed_shadow),
            }),
            _ => Err(GenerationError::InvalidTransition),
        }
    }
}

fn generation(value: &str) -> Result<String, GenerationError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(GenerationError::InvalidGeneration);
    }
    Ok(value.to_string())
}

fn shadow_name(active: &str) -> String {
    format!("{active}-shadow")
}

fn retry_shadow_name(failed_shadow: &str) -> String {
    format!("{failed_shadow}-retry")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationError {
    InvalidGeneration,
    InvalidTransition,
}
