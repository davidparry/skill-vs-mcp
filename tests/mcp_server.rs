//! Integration tests for the MCP transport layer: boot the real server (real
//! engine, seeded catalog, standard discounts) over an in-memory duplex
//! transport and drive it with a real MCP client, exactly as an external MCP
//! host would over stdio.

use std::sync::Arc;

use activity_recommender_mcp::catalog::StaticCatalog;
use activity_recommender_mcp::clock::FixedClock;
use activity_recommender_mcp::discounts::StandardDiscountPolicy;
use activity_recommender_mcp::model::{AgeBand, Generation, RecommendationResponse};
use activity_recommender_mcp::recommend::RecommendationEngine;
use activity_recommender_mcp::server::RecommendationServer;

use chrono::NaiveDate;
use rmcp::ServiceExt;
use rmcp::model::CallToolRequestParams;
use rmcp::service::{RoleClient, RunningService};
use serde_json::json;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

/// Serve the fully wired server on one end of an in-memory pipe and return a
/// connected client for the other end.
async fn connected_client(today: NaiveDate) -> RunningService<RoleClient, ()> {
    let (server_transport, client_transport) = tokio::io::duplex(4096);

    let engine = RecommendationEngine::new(
        FixedClock(today),
        StaticCatalog::seeded(),
        StandardDiscountPolicy,
    );
    let server = RecommendationServer::new(Arc::new(engine));

    tokio::spawn(async move {
        let service = server
            .serve(server_transport)
            .await
            .expect("server should start");
        let _ = service.waiting().await;
    });

    ().serve(client_transport)
        .await
        .expect("client should connect and initialize")
}

#[tokio::test]
async fn server_exposes_the_recommend_activities_tool() {
    let client = connected_client(date(2026, 7, 18)).await;

    let tools = client.list_all_tools().await.expect("list_tools should succeed");
    let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
    assert_eq!(names, vec!["recommend_activities"]);

    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn tool_call_over_the_wire_returns_the_authoritative_scenario_result() {
    let client = connected_client(date(2026, 7, 18)).await;

    let result = client
        .call_tool(
            CallToolRequestParams::new("recommend_activities").with_arguments(
                json!({
                    "birth_date": "1990-05-15",
                    "zip_code": "90210",
                    "interests": ["hiking", "music"],
                    "max_budget": 100.0,
                })
                .as_object()
                .cloned()
                .unwrap(),
            ),
        )
        .await
        .expect("tool call should succeed");

    assert_ne!(result.is_error, Some(true));

    // The server serializes the response as a JSON text block; decode it back
    // into the typed response the way a strict client would.
    let text = result
        .content
        .first()
        .and_then(|block| block.as_text())
        .expect("expected a text content block");
    let response: RecommendationResponse =
        serde_json::from_str(&text.text).expect("content should be a RecommendationResponse");

    assert_eq!(response.current_date, date(2026, 7, 18));
    assert_eq!(response.age, 36);
    assert_eq!(response.age_band, AgeBand::Adult);
    assert_eq!(response.generation, Generation::Millennial);

    let names: Vec<&str> = response
        .recommendations
        .iter()
        .map(|r| r.activity.as_str())
        .collect();
    assert_eq!(
        names,
        vec!["Guided Nature Walk", "Mountain Hiking Tour", "Jazz Club Evening"]
    );

    client.cancel().await.expect("clean shutdown");
}

#[tokio::test]
async fn tool_call_with_invalid_arguments_is_rejected() {
    let client = connected_client(date(2026, 7, 18)).await;

    // Missing required fields: the schema-validated deserialization must fail
    // rather than produce a bogus recommendation.
    let outcome = client
        .call_tool(
            CallToolRequestParams::new("recommend_activities").with_arguments(
                json!({ "zip_code": "90210" }).as_object().cloned().unwrap(),
            ),
        )
        .await;

    match outcome {
        Err(_) => {}
        Ok(result) => assert_eq!(result.is_error, Some(true), "expected an error result"),
    }

    client.cancel().await.expect("clean shutdown");
}
