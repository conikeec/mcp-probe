// Floo Remote MCP Client Example
// This example shows how to connect to Floo's hosted MCP server and perform
// basic operations, modeled on examples/simple_client.rs.
//
// Floo (https://getfloo.com) lets agents build and run production web apps:
// hosting, Postgres, auth, scheduled jobs and storage, managed through MCP.
// Its MCP server is remote (Streamable HTTP) at https://api.getfloo.com/mcp
// and authenticates with a Floo API key sent as a Bearer token.
//
// Usage:
//   export FLOO_KEY="your Floo API key"
//   cargo run --example floo_remote_client
//
// The example only lists Floo's tools and calls the read-only `list_orgs`
// tool, so running it does not change anything in your Floo account.

use mcp_probe_core::{
    client::McpClient,
    messages::Implementation,
    transport::{AuthConfig, HttpSseConfig, TransportConfig},
};
use std::collections::HashMap;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::init();

    println!("🚀 Starting Floo Remote MCP Client Example");

    // 1. Read the Floo API key (never hard-code it)
    let api_key = std::env::var("FLOO_KEY").map_err(|_| {
        "FLOO_KEY is not set. Export your Floo API key first: export FLOO_KEY=\"...\""
    })?;

    // 2. Configure the transport for Floo's remote Streamable HTTP server.
    //    The HttpSse transport implements the Streamable HTTP specification
    //    and detects the single /mcp endpoint automatically. The API key goes
    //    in the Authorization header, which the transport sends on every
    //    request; it is also recorded as the bearer auth config.
    let server_url = std::env::var("FLOO_MCP_URL")
        .unwrap_or_else(|_| "https://api.getfloo.com/mcp".to_string());

    println!("📡 Connecting to Floo MCP server: {}", server_url);

    let transport_config = TransportConfig::HttpSse(HttpSseConfig {
        base_url: server_url.parse()?,
        timeout: Duration::from_secs(60),
        headers: HashMap::from([(
            "Authorization".to_string(),
            format!("Bearer {}", api_key),
        )]),
        auth: Some(AuthConfig::bearer(api_key)),
    });

    // 3. Create the MCP client with default configuration
    let mut client = McpClient::with_defaults(transport_config).await?;

    // 4. Define client information and connect (performs initialization)
    let client_info = Implementation::new("floo-remote-client", "1.0.0");

    match client.connect(client_info).await {
        Ok(server_info) => {
            println!(
                "✅ Successfully connected to MCP server: {} {}",
                server_info.implementation.name, server_info.implementation.version
            );
        }
        Err(e) => {
            eprintln!("❌ Failed to connect: {}", e);
            return Err(e.into());
        }
    }

    // 5. Discover server capabilities: list Floo's tools
    println!("\n🔍 Discovering server capabilities...");

    let response = client
        .send_request("tools/list", serde_json::json!({}))
        .await?;

    if let Some(error) = response.error {
        eprintln!("❌ tools/list failed: {}", error.message);
        return Ok(());
    }

    let empty = Vec::new();
    let tools = response
        .result
        .as_ref()
        .and_then(|result| result.get("tools"))
        .and_then(|tools| tools.as_array())
        .unwrap_or(&empty);

    println!("🔧 Found {} tools:", tools.len());
    for (i, tool) in tools.iter().enumerate() {
        println!(
            "  {}. {} - {}",
            i + 1,
            tool.get("name").and_then(|name| name.as_str()).unwrap_or("?"),
            tool.get("description")
                .and_then(|description| description.as_str())
                .unwrap_or("No description")
        );
    }

    // 6. Call a read-only Floo tool: list the organizations the key can access
    println!("\n🎯 Calling read-only tool: list_orgs");

    let response = client
        .send_request(
            "tools/call",
            serde_json::json!({
                "name": "list_orgs",
                "arguments": {}
            }),
        )
        .await?;

    match response.error {
        Some(error) => println!("⚠️  list_orgs failed: {}", error.message),
        None => {
            println!("✅ list_orgs result:");
            if let Some(result) = response.result {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&result).unwrap_or_else(|_| result.to_string())
                );
            }
        }
    }

    client.disconnect().await?;

    println!("\n🎉 Example completed successfully!");
    println!("💡 Try modifying this example to:");
    println!("   • Call list_apps or list_deploys for one of your organizations");
    println!("   • Read Floo's docs at https://getfloo.com/docs/guides/mcp");

    Ok(())
}
