use async_graphql::{Object, SimpleObject, ID};

#[derive(SimpleObject)]
pub struct McpTool {
    pub id: ID,
    pub name: String,
    pub description: String,
    pub version: String,
}

#[derive(SimpleObject)]
pub struct Skill {
    pub id: ID,
    pub name: String,
    pub description: String,
    pub version: String,
}

pub struct ResourceQuery;

impl Default for ResourceQuery {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl ResourceQuery {
    async fn mcp_tools(&self) -> Vec<McpTool> {
        vec![]
    }

    async fn mcp_tool(&self, _id: ID) -> Option<McpTool> {
        None
    }

    async fn skills(&self) -> Vec<Skill> {
        vec![]
    }

    async fn skill(&self, _id: ID) -> Option<Skill> {
        None
    }
}

pub struct ResourceMutation;

impl Default for ResourceMutation {
    fn default() -> Self {
        Self
    }
}

#[Object]
impl ResourceMutation {
    async fn register_mcp_tool(&self, _name: String, _description: String) -> McpTool {
        McpTool {
            id: ID::from("1"),
            name: _name,
            description: _description,
            version: "1.0.0".to_string(),
        }
    }

    async fn register_skill(&self, _name: String, _description: String) -> Skill {
        Skill {
            id: ID::from("1"),
            name: _name,
            description: _description,
            version: "1.0.0".to_string(),
        }
    }
}
