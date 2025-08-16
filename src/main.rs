use flow::{Artifact, ArtifactMetadata, ArtifactType, StorageService};

fn main() {
    // Create storage service
    let storage = StorageService::new("flow_db").expect("Failed to open database");

    // Create a new artifact
    let new_artifact = Artifact {
        metadata: ArtifactMetadata {
            id: "doc-01".to_string(),
            name: "My First Document".to_string(),
            description: "A simple text document.".to_string(),
            artifact_type: ArtifactType::Document,
            created_at: 1678886400,
            tags: vec!["rust".to_string(), "poc".to_string()],
        },
        content: "Hello, Flow!".as_bytes().to_vec(),
    };

    // Save the artifact
    storage
        .save_artifact(&new_artifact)
        .expect("Failed to save artifact");

    // Retrieve the artifact
    if let Some(retrieved_artifact) = storage
        .get_artifact(&"doc-01".to_string())
        .expect("Failed to get artifact")
    {
        println!("Retrieved artifact: {:#?}", retrieved_artifact);
        println!(
            "Content: {}",
            String::from_utf8_lossy(&retrieved_artifact.content)
        );
    }
}
