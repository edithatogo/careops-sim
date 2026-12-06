//! Dynamic clinical pathway stage engine and directed workflow graphs.
//!
//! Replaces rigid hardcoded stage enums with data-driven pathway definitions
//! supporting sequential, branching, and looping stage transitions.

pub use super::stage::StageId;
use crate::space::CapabilitySet;
use crate::staffing::ProcedureSpec;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Transition rule governing next stage after current stage completes.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionRule {
    /// Proceed directly to specified next stage.
    Next(StageId),
    /// Branch probabilistically among weighted candidate stages.
    Branch(Vec<(f64, StageId)>),
    /// Complete episode and transition to egress sink.
    Complete { egress_destination: String },
}

/// Definition of a clinical pathway stage.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StageDefinition {
    pub id: StageId,
    pub name: String,
    pub required_space: CapabilitySet,
    pub procedure_spec: Option<ProcedureSpec>,
    pub baseline_duration_ticks: u64,
    pub transition: TransitionRule,
}

impl StageDefinition {
    pub fn new(
        id: impl Into<StageId>,
        name: impl Into<String>,
        required_space: CapabilitySet,
        procedure_spec: Option<ProcedureSpec>,
        baseline_duration_ticks: u64,
        transition: TransitionRule,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            required_space,
            procedure_spec,
            baseline_duration_ticks,
            transition,
        }
    }
}

/// Directed pathway graph describing an entire clinical episode workflow.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PathwayGraph {
    pub initial_stage: Option<StageId>,
    pub stages: BTreeMap<StageId, StageDefinition>,
}

impl PathwayGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_initial_stage(&mut self, stage_id: impl Into<StageId>) {
        self.initial_stage = Some(stage_id.into());
    }

    pub fn add_stage(&mut self, stage: StageDefinition) {
        self.stages.insert(stage.id.clone(), stage);
    }

    pub fn get_stage(&self, id: &StageId) -> Option<&StageDefinition> {
        self.stages.get(id)
    }

    /// Validate graph integrity:
    /// 1. Initial stage must exist.
    /// 2. All transition target stages must exist in graph.
    /// 3. At least one terminal (Complete) state must be reachable.
    pub fn validate(&self) -> Result<(), String> {
        let initial = self
            .initial_stage
            .as_ref()
            .ok_or_else(|| "Pathway graph has no initial stage specified".to_string())?;

        if !self.stages.contains_key(initial) {
            return Err(format!(
                "Initial stage {:?} is not registered in graph",
                initial
            ));
        }

        let mut has_terminal = false;

        for (stage_id, stage) in &self.stages {
            match &stage.transition {
                TransitionRule::Next(next_id) => {
                    if !self.stages.contains_key(next_id) {
                        return Err(format!(
                            "Stage {:?} transitions to unregistered stage {:?}",
                            stage_id, next_id
                        ));
                    }
                }
                TransitionRule::Branch(branches) => {
                    if branches.is_empty() {
                        return Err(format!("Stage {:?} has empty branch list", stage_id));
                    }
                    let total_weight: f64 = branches.iter().map(|(w, _)| *w).sum();
                    if total_weight <= 0.0 {
                        return Err(format!(
                            "Stage {:?} branches have zero total weight",
                            stage_id
                        ));
                    }
                    for (_, target_id) in branches {
                        if !self.stages.contains_key(target_id) {
                            return Err(format!(
                                "Stage {:?} branches to unregistered stage {:?}",
                                stage_id, target_id
                            ));
                        }
                    }
                }
                TransitionRule::Complete { .. } => {
                    has_terminal = true;
                }
            }
        }

        if !has_terminal {
            return Err("Pathway graph has no terminal (Complete) transitions".to_string());
        }

        Ok(())
    }
}

/// Recorded episode interval for a patient in a stage.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StageEpisodeRecord {
    pub stage_id: StageId,
    pub queue_entry_tick: u64,
    pub start_tick: Option<u64>,
    pub completion_tick: Option<u64>,
    pub allocated_space_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pathway_graph_validation() {
        let mut graph = PathwayGraph::new();
        let s1 = StageDefinition::new(
            "triage",
            "Triage Assessment",
            CapabilitySet::new(),
            None,
            300,
            TransitionRule::Next("assessment".into()),
        );
        let s2 = StageDefinition::new(
            "assessment",
            "Doctor Assessment",
            CapabilitySet::new(),
            None,
            1800,
            TransitionRule::Complete {
                egress_destination: "home".into(),
            },
        );

        graph.add_stage(s1);
        graph.add_stage(s2);
        graph.set_initial_stage("triage");

        assert!(graph.validate().is_ok());

        // Test missing stage error
        let mut broken_graph = graph.clone();
        broken_graph.add_stage(StageDefinition::new(
            "orphan",
            "Missing Next",
            CapabilitySet::new(),
            None,
            100,
            TransitionRule::Next("nonexistent".into()),
        ));
        assert!(broken_graph.validate().is_err());
    }
}
