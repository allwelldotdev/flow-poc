use sled::Db;
use std::error::Error;

use crate::Artifact;

pub struct StorageService {
    db: Db,
}

impl StorageService {
    // Open local db
    pub fn new(db_path: &str) -> Result<Self, Box<dyn Error>> {
        let db = sled::open(db_path)?;
        Ok(Self { db })
    }

    // Save artifact to db
    pub fn save_artifact(&self, artifact: &Artifact) -> Result<(), Box<dyn Error>> {
        let key = artifact.metadata.id.as_bytes();
        let value = serde_json::to_vec(artifact)?;
        self.db.insert(key, value)?;
        Ok(())
    }

    // Retrieve artifact from db
    pub fn get_artifact(&self, id: &String) -> Result<Option<Artifact>, Box<dyn Error>> {
        let key = id.as_bytes();
        let result = self.db.get(key)?;

        match result {
            Some(ivec) => {
                let artifact: Artifact = serde_json::from_slice(&ivec)?;
                Ok(Some(artifact))
            }
            None => Ok(None),
        }
    }
}
