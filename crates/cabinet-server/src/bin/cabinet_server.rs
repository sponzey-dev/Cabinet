use std::time::{SystemTime, UNIX_EPOCH};

use cabinet_adapters::{
    durable_knowledge_access_audit::DurableKnowledgeAccessAudit,
    in_memory_knowledge_access_rate_limit::{
        InMemoryKnowledgeAccessRateLimit, KnowledgeAccessRateLimitClock,
        KnowledgeAccessRateLimitPolicy,
    },
};
use cabinet_domain::document::DocumentBodyPolicy;
use cabinet_platform::personal_local_knowledge_ports::PersonalLocalKnowledgePorts;
use cabinet_server::adapter::{handle_request, HttpMethod, ServerRequest};
use cabinet_server::bootstrap::{ProcessEnvironmentSource, ServerBootstrapReader};
use cabinet_server::composition::build_server_composition;
use cabinet_server::e2e_http::run_self_host_e2e_http_server;
use cabinet_server::health::{build_local_dev_health_target, NoopServerHealthProductLogger};
use cabinet_server::mcp_knowledge_access_guard::McpKnowledgeAccessGuard;
use cabinet_server::mcp_knowledge_session::McpKnowledgeSession;
use cabinet_server::mcp_knowledge_tool_executor::McpKnowledgePorts;
use cabinet_server::mcp_process_configuration::McpPersonalLocalProcessConfiguration;
use cabinet_server::mcp_stdio_runtime::{run_mcp_bootstrap_stdio, run_mcp_stdio_session};
use cabinet_server::package_smoke::{
    run_self_host_server_package_smoke, SelfHostServerPackageSmokeInput,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|argument| argument == "--mcp-stdio") {
        match McpPersonalLocalProcessConfiguration::from_process_arguments(&args) {
            Ok(Some(configuration)) => {
                let result = run_personal_local_mcp_stdio(&configuration);
                if result.is_err() {
                    eprintln!("product_log_event=mcp_stdio.failed");
                    eprintln!("error_code=MCP_STDIO_RUNTIME_FAILED");
                    std::process::exit(5);
                }
            }
            Ok(None) => {
                if run_mcp_bootstrap_stdio(std::io::stdin().lock(), &mut std::io::stdout().lock())
                    .is_err()
                {
                    eprintln!("product_log_event=mcp_stdio.failed");
                    eprintln!("error_code=MCP_STDIO_RUNTIME_FAILED");
                    std::process::exit(5);
                }
            }
            Err(_) => {
                eprintln!("product_log_event=mcp_stdio.configuration_failed");
                eprintln!("error_code=MCP_STDIO_CONFIGURATION_INVALID");
                std::process::exit(5);
            }
        }
        return;
    }
    let run_e2e_http_server = args.iter().any(|argument| argument == "--e2e-http-server");
    let run_package_smoke = args
        .iter()
        .any(|argument| argument == "--self-host-package-smoke");
    let environment_source = ProcessEnvironmentSource;
    let config_input = ServerBootstrapReader::new(&environment_source)
        .read_once()
        .into_config_input();
    let config = match config_input.validate() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("product_log_event=server.config.validation_failed");
            eprintln!("error_code={}", error.code_str());
            eprintln!("message={}", error.public_message());
            std::process::exit(2);
        }
    };
    if run_e2e_http_server {
        if let Err(error) = run_self_host_e2e_http_server(config) {
            eprintln!("product_log_event=server.failed");
            eprintln!("error_code=SERVER_E2E_HTTP_FAILED");
            eprintln!("message={error}");
            std::process::exit(3);
        }
        return;
    }

    if run_package_smoke {
        match run_self_host_server_package_smoke(SelfHostServerPackageSmokeInput::new(config)) {
            Ok(report) => {
                println!("server_package_smoke=passed");
                println!("framework={}", report.framework());
                println!("route_count={}", report.route_count());
                println!("health_status_code={}", report.health_status_code());
                println!(
                    "default_profile_without_external_services={}",
                    report.default_profile_without_external_services()
                );
                println!(
                    "sensitive_output_absent={}",
                    report.sensitive_output_absent()
                );
            }
            Err(error) => {
                eprintln!("server_package_smoke=failed");
                eprintln!("error_code=SERVER_PACKAGE_SMOKE_FAILED");
                eprintln!("message={error:?}");
                std::process::exit(4);
            }
        }
        return;
    }

    let composition = build_server_composition(config.clone());
    let target =
        build_local_dev_health_target(config.clone(), NoopServerHealthProductLogger::default());
    let health_response = handle_request(
        composition.routes(),
        &target,
        ServerRequest::new(HttpMethod::Get, "/api/health", None),
    )
    .expect("local health route is registered");

    println!("Sponzey Cabinet self-host server boundary");
    println!("product_log_event=server.started");
    println!("framework={}", composition.framework().as_str());
    println!("bind_address={}", composition.config().bind_address());
    println!("public_url={}", composition.config().public_url());
    println!("route_count={}", composition.routes().routes().len());

    for route in composition.routes().routes() {
        println!(
            "route={} {} handler={}",
            route.method().as_str(),
            route.path(),
            route.route_id()
        );
    }

    println!("health_status_code={}", health_response.status_code());
    println!("health_body={}", health_response.body());
}

fn run_personal_local_mcp_stdio(
    configuration: &McpPersonalLocalProcessConfiguration,
) -> Result<(), ()> {
    let body_policy = DocumentBodyPolicy::new(10 * 1024 * 1024).map_err(|_| ())?;
    let ports = PersonalLocalKnowledgePorts::open(configuration.app_data_root(), body_policy)
        .map_err(|_| ())?;
    let rate_limit = InMemoryKnowledgeAccessRateLimit::new(
        KnowledgeAccessRateLimitPolicy::new(120, 60, 1).map_err(|_| ())?,
        SystemMcpRateLimitClock,
    );
    let mut audit = DurableKnowledgeAccessAudit::new(configuration.app_data_root().to_path_buf());
    let guard = McpKnowledgeAccessGuard::new(&rate_limit, &mut audit).map_err(|_| ())?;
    let mut session = McpKnowledgeSession::with_access_guard(
        configuration.context().clone(),
        McpKnowledgePorts::new(&ports, &ports, &ports, &ports).with_asset_metadata(&ports),
        guard,
    );
    run_mcp_stdio_session(
        &mut session,
        std::io::stdin().lock(),
        &mut std::io::stdout().lock(),
    )
    .map_err(|_| ())
}

/// Process-local monotonic-enough epoch clock, owned only by MCP composition.
struct SystemMcpRateLimitClock;
impl KnowledgeAccessRateLimitClock for SystemMcpRateLimitClock {
    fn now_seconds(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0)
    }
}
