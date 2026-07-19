//! MCP transport adapter.
//!
//! This is a thin layer: it exposes the injected [`Recommender`] as an MCP tool
//! and does no business logic of its own. It depends on the `Recommender`
//! abstraction (via `Arc<dyn Recommender>`), never on a concrete engine, so it
//! can be constructed with any recommender — real or a test double.

use std::sync::Arc;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, ServerCapabilities, ServerInfo};
use rmcp::{ErrorData as McpError, ServerHandler, tool, tool_handler, tool_router};

use crate::model::RecommendationRequest;
use crate::recommend::Recommender;

/// MCP server exposing the recommendation capability.
#[derive(Clone)]
pub struct RecommendationServer {
    engine: Arc<dyn Recommender>,
    // Read by the `#[tool_handler]`-generated `ServerHandler` impl, which the
    // dead-code lint cannot see through.
    #[allow(dead_code)]
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl RecommendationServer {
    /// Construct the server around any [`Recommender`] implementation.
    pub fn new(engine: Arc<dyn Recommender>) -> Self {
        Self {
            engine,
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "Recommend budget-appropriate activities for a customer based on their \
        birth date, ZIP code, interests, and maximum budget. Returns the customer's age, age \
        band, generation, and a ranked list of discounted activities. The server determines the \
        current date itself."
    )]
    async fn recommend_activities(
        &self,
        Parameters(request): Parameters<RecommendationRequest>,
    ) -> Result<CallToolResult, McpError> {
        let response = self.engine.recommend(&request);
        Ok(CallToolResult::success(vec![ContentBlock::json(&response)?]))
    }
}

#[tool_handler]
impl ServerHandler for RecommendationServer {
    fn get_info(&self) -> ServerInfo {
        // `ServerInfo` is `#[non_exhaustive]`; build from `Default` (which supplies the
        // protocol version and build-env server info) and override what we care about.
        let mut info = ServerInfo::default();
        info.capabilities = ServerCapabilities::builder().enable_tools().build();
        info.instructions = Some(
            "Provides deterministic activity recommendations. Call `recommend_activities` \
            with the customer's birth date, ZIP code, interests, and maximum budget."
                .to_string(),
        );
        info
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AgeBand, Generation, RecommendationResponse};
    use chrono::NaiveDate;

    /// Minimal test double: returns a canned response and records that it was called.
    struct StubRecommender;

    impl Recommender for StubRecommender {
        fn recommend(&self, _request: &RecommendationRequest) -> RecommendationResponse {
            RecommendationResponse {
                current_date: NaiveDate::from_ymd_opt(2026, 7, 18).unwrap(),
                age: 42,
                age_band: AgeBand::MiddleAge,
                generation: Generation::GenerationX,
                recommendations: vec![],
            }
        }
    }

    fn request() -> RecommendationRequest {
        RecommendationRequest {
            birth_date: NaiveDate::from_ymd_opt(1984, 1, 1).unwrap(),
            zip_code: "90210".to_string(),
            interests: vec!["hiking".to_string()],
            max_budget: 100.0,
        }
    }

    #[tokio::test]
    async fn tool_wraps_recommender_output_as_successful_json_content() {
        let server = RecommendationServer::new(Arc::new(StubRecommender));
        let result = server
            .recommend_activities(Parameters(request()))
            .await
            .expect("tool call should succeed");

        assert_ne!(result.is_error, Some(true));
        assert!(!result.content.is_empty(), "expected JSON content in the result");
    }

    #[test]
    fn server_is_constructible_from_a_trait_object() {
        // Compile-time proof that the transport depends only on the abstraction.
        let _server = RecommendationServer::new(Arc::new(StubRecommender));
    }
}
