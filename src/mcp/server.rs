//! The four tools (spec E) over stdio. Each one reads the Mac at that moment with the same domain
//! the window uses; `cerrar_app` also asks the permission in `config.toml`.

use std::sync::{Arc, Mutex, PoisonError};

use rmcp::{
    ErrorData, Peer, RoleServer, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{Implementation, ServerCapabilities, ServerConfig},
    schemars::JsonSchema,
    tool, tool_handler, tool_router,
};
use serde::Deserialize;

use super::{
    answers::{apps_text, explain_text, summary_text},
    close_tool::{CloseCall, close_app},
    fresh_snapshot::FreshSnapshot,
};
use crate::domain::{agent::Agent, lookup::find_by_name, protection::Guard, snapshot::Snapshot};

const INSTRUCTIONS: &str = "monitoring mira esta Mac: qué apps usan la memoria y el procesador, \
qué es cada una y si se puede cerrar. Empieza por `resumen`. Para cerrar, `cerrar_app`: depende del \
permiso que Johel puso en ~/.config/monitoring/config.toml, y lo de macOS nunca se cierra.";
const UNKNOWN_AGENT: &str = "Un agente";

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct ExplainRequest {
    /// El nombre de la app como lo da `apps` (por ejemplo «Slack»), o el de un proceso.
    #[serde(rename = "nombre")]
    name: String,
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
struct CloseRequest {
    /// El nombre de la app como lo da `apps` (por ejemplo «Slack»), o el de un proceso.
    #[serde(rename = "nombre")]
    name: String,
    /// `true` lo cierra al instante y se pierde lo que no esté guardado. Por defecto, `false`: como Cmd+Q.
    #[serde(rename = "forzar", default)]
    is_forced: bool,
}

#[derive(Clone)]
pub struct MonitoringServer {
    mac: Arc<Mutex<FreshSnapshot>>,
    tool_router: ToolRouter<Self>,
}

impl MonitoringServer {
    pub fn new() -> Self {
        Self {
            mac: Arc::new(Mutex::new(FreshSnapshot::new())),
            tool_router: Self::tool_router(),
        }
    }

    /// Reads the Mac off the async runtime (it can take a second) and answers with that reading.
    async fn answer(
        &self,
        answer: impl FnOnce(&Snapshot) -> String + Send + 'static,
    ) -> Result<String, ErrorData> {
        let mac = Arc::clone(&self.mac);
        tokio::task::spawn_blocking(move || {
            let snapshot = mac.lock().unwrap_or_else(PoisonError::into_inner).read();
            answer(&snapshot)
        })
        .await
        .map_err(|error| ErrorData::internal_error(format!("No pude leer la Mac: {error}"), None))
    }
}

#[tool_router]
impl MonitoringServer {
    #[tool(
        description = "Cómo está la Mac ahora: el semáforo (verde, amarillo o rojo) con qué hacer, la memoria en uso, el swap, el procesador y las 10 apps que más memoria usan."
    )]
    async fn resumen(&self) -> Result<String, ErrorData> {
        self.answer(summary_text).await
    }

    #[tool(
        description = "Todas las apps abiertas, agrupadas como en la ventana (apps, proyectos de Claude Code o Codex, lo que quedó sin dueño, Sistema), con memoria, procesador y cuántos procesos tiene cada una."
    )]
    async fn apps(&self) -> Result<String, ErrorData> {
        self.answer(apps_text).await
    }

    #[tool(
        description = "Qué es una app o un proceso en una línea, si se puede cerrar y qué pasa si se cierra."
    )]
    async fn explicar(
        &self,
        Parameters(request): Parameters<ExplainRequest>,
    ) -> Result<String, ErrorData> {
        self.answer(
            move |snapshot| match find_by_name(&snapshot.apps, &request.name) {
                Some(target) => {
                    let guard = Guard::for_agent(
                        &snapshot.apps,
                        std::process::id(),
                        std::os::unix::process::parent_id(),
                    );
                    explain_text(target, &guard)
                }
                None => format!(
                    "No encontré «{}». Usa la herramienta `apps` para ver los nombres.",
                    request.name
                ),
            },
        )
        .await
    }

    #[tool(
        description = "Cierra una app como Cmd+Q (o la fuerza con forzar = true), si el permiso de config.toml lo deja. Lo de macOS, monitoring y la sesión que llama nunca se cierran. Devuelve qué pasó o por qué no."
    )]
    async fn cerrar_app(
        &self,
        Parameters(request): Parameters<CloseRequest>,
        client: Peer<RoleServer>,
    ) -> Result<String, ErrorData> {
        let agent = client
            .peer_info()
            .map(|info| {
                let name = &info.client_info.name;
                Agent::from_client_name(name)
                    .map_or_else(|| name.clone(), |agent| agent.short_label().to_string())
            })
            .unwrap_or_else(|| UNKNOWN_AGENT.to_string());
        self.answer(move |snapshot| {
            let call = CloseCall {
                name: &request.name,
                is_forced: request.is_forced,
                agent: &agent,
            };
            close_app(snapshot, &call)
        })
        .await
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for MonitoringServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("monitoring", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}
