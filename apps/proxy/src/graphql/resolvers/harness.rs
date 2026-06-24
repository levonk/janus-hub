use async_graphql::{Object, SimpleObject, ID};

#[derive(SimpleObject)]
pub struct HarnessExecution {
    pub id: ID,
    pub status: String,
    pub result: String,
    pub started_at: String,
    pub completed_at: Option<String>,
}

pub struct HarnessQuery;

impl Default for HarnessQuery {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl HarnessQuery {
    async fn harness_executions(&self) -> Vec<HarnessExecution> {
        vec![]
    }

    async fn harness_execution(&self, _id: ID) -> Option<HarnessExecution> {
        None
    }
}

pub struct HarnessMutation;

impl Default for HarnessMutation {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl HarnessMutation {
    async fn execute_harness(&self, _subroutine: String, _params: String) -> HarnessExecution {
        HarnessExecution {
            id: ID::from("1"),
            status: "running".to_string(),
            result: "".to_string(),
            started_at: chrono::Utc::now().to_rfc3339(),
            completed_at: None,
        }
    }
}
