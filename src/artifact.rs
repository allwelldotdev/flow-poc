use serde::{Deserialize, Serialize};
// use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug)]
pub enum ArtifactType {
    Document,
    Audio,
    Video,
    Code,
    AiAgent,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ArtifactMetadata {
    pub id: String,
    pub name: String,
    pub description: String,
    pub artifact_type: ArtifactType,
    pub created_at: u64, // this will be a Unix timestamp
    pub tags: Vec<String>,
    // more fields like author, version, to be added later...
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Artifact {
    pub metadata: ArtifactMetadata,
    pub content: Vec<u8>, // file content as bytes
}
