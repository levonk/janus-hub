use super::context::GraphQLContext;
use super::resolvers::{TaskQuery, TaskMutation};
use super::subscriptions::TaskSubscription;

pub type JanusSchema = async_graphql::Schema<TaskQuery, TaskMutation, TaskSubscription>;

pub fn build_schema() -> JanusSchema {
    async_graphql::Schema::build(
        TaskQuery,
        TaskMutation,
        TaskSubscription,
    )
    .data(GraphQLContext::new())
    .limit_complexity(1000) // Limit query complexity to prevent expensive queries
    .finish()
}
