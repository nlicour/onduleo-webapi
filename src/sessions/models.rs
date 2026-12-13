use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum PhaseSeance {
    Echauffement,
    Technique,
    Physique,
    RetourAuCalme,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlocExercice {
    pub exercice_id: String,
    pub repetitions: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlocSession {
    pub phase: PhaseSeance,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    pub repetitions: u32,
    pub exercice: Vec<BlocExercice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bipalme: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monopalme: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planche: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tuba: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    /// ISO 8601
    pub date: String,
    pub duree_min: u32,
    /// UN seul objectif principal par séance
    pub objectif: String,
    pub poll_size: u32,
    /// RPE cible 4-8
    pub rpe_cible: u8,
    pub blocs: Vec<BlocSession>,
    /// Bilan post-séance
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rpe_reel: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}
