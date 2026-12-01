//! Layered profile pack architecture: Jurisdiction and Site profiles.
//!
//! Enforces strict separation of domain policies, legal breach targets,
//! and facility layouts from engine core algorithms.

use crate::priority::{DomainPriorityCategory, PriorityRecord};
use crate::space::SpaceProfile;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Jurisdiction profile defining region-wide policies, legal triage breach windows, and credentials.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JurisdictionProfile {
    pub jurisdiction_id: String,
    pub name: String,
    pub version: String,
    /// Priority classifications by domain setting (e.g. "emergency" -> ATS 1-5).
    pub priority_schemes: BTreeMap<DomainPriorityCategory, Vec<PriorityRecord>>,
    /// Available transport modalities in this jurisdiction.
    pub transport_fleet: Vec<String>,
    /// Authorized clinical credential/staff roles.
    pub clinical_roles: Vec<String>,
}

impl JurisdictionProfile {
    /// Load a jurisdiction profile from a JSON file.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let content = fs::read_to_string(path.as_ref()).map_err(|e| {
            format!(
                "Failed to read jurisdiction profile {}: {}",
                path.as_ref().display(),
                e
            )
        })?;
        serde_json::from_str(&content).map_err(|e| {
            format!(
                "Failed to parse jurisdiction profile JSON {}: {}",
                path.as_ref().display(),
                e
            )
        })
    }

    /// Retrieve priority record for a given setting and code.
    pub fn get_priority(
        &self,
        setting: &DomainPriorityCategory,
        code: &str,
    ) -> Option<&PriorityRecord> {
        self.priority_schemes
            .get(setting)?
            .iter()
            .find(|p| p.code == code)
    }
}

/// Site profile defining physical facility layout, spaces with capabilities, and staff allocations.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SiteProfile {
    pub site_id: String,
    pub name: String,
    pub jurisdiction_id: String,
    pub version: String,
    /// Physical rooms and spaces available at this site.
    pub spaces: Vec<SpaceProfile>,
    /// Baseline staffed capacity by clinical role.
    pub staffing_pools: BTreeMap<String, u32>,
    /// Valid egress destinations configured from this site.
    pub egress_destinations: Vec<String>,
}

impl SiteProfile {
    /// Load a site profile from a JSON file.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let content = fs::read_to_string(path.as_ref()).map_err(|e| {
            format!(
                "Failed to read site profile {}: {}",
                path.as_ref().display(),
                e
            )
        })?;
        serde_json::from_str(&content).map_err(|e| {
            format!(
                "Failed to parse site profile JSON {}: {}",
                path.as_ref().display(),
                e
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jurisdiction_and_site_profile_serde() {
        let mut schemes = BTreeMap::new();
        schemes.insert(
            DomainPriorityCategory::Emergency,
            vec![
                PriorityRecord::new(
                    "ATS1",
                    DomainPriorityCategory::Emergency,
                    "Resuscitation",
                    5,
                    0,
                    10.0,
                ),
                PriorityRecord::new(
                    "ATS2",
                    DomainPriorityCategory::Emergency,
                    "Emergency",
                    4,
                    600,
                    5.0,
                ),
            ],
        );

        let jp = JurisdictionProfile {
            jurisdiction_id: "test_jurisdiction".into(),
            name: "Test State Health".into(),
            version: "1.0.0".into(),
            priority_schemes: schemes,
            transport_fleet: vec!["road_ambulance".into(), "air_rescue".into()],
            clinical_roles: vec!["nurse".into(), "doctor".into()],
        };

        let json = serde_json::to_string(&jp).unwrap();
        let loaded: JurisdictionProfile = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.jurisdiction_id, "test_jurisdiction");
        assert_eq!(
            loaded
                .get_priority(&DomainPriorityCategory::Emergency, "ATS1")
                .unwrap()
                .preemption_tier,
            5
        );
    }
}
