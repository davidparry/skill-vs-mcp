//! Binary entrypoint.
//!
//! Composition root: this is the *only* place that names concrete
//! implementations. It wires the real system clock, seeded catalog, and standard
//! discount policy into the engine, hands the engine to the MCP server, and
//! serves it over stdio.

use std::sync::Arc;

use activity_recommender_mcp::catalog::StaticCatalog;
use activity_recommender_mcp::clock::SystemClock;
use activity_recommender_mcp::discounts::StandardDiscountPolicy;
use activity_recommender_mcp::recommend::RecommendationEngine;
use activity_recommender_mcp::server::RecommendationServer;

use rmcp::ServiceExt;
use rmcp::transport::stdio;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let engine = RecommendationEngine::new(
        SystemClock,
        StaticCatalog::seeded(),
        StandardDiscountPolicy,
    );
    let server = RecommendationServer::new(Arc::new(engine));

    let service = server.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
