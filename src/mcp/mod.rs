//! `monitoring mcp`: the MCP server over stdio, with four tools (spec E).

mod answers;
mod close_tool;
mod fresh_snapshot;
mod server;

use rmcp::{ServiceExt, transport::stdio};

pub fn run() -> anyhow::Result<()> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(async {
            let service = server::MonitoringServer::new().serve(stdio()).await?;
            service.waiting().await?;
            anyhow::Ok(())
        })
}
