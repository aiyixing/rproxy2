use hyper::client::connect::HttpConnector;
use hyper::{Body, Client, Request, Response, Server, StatusCode};
use hyper_tls::HttpsConnector;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::oneshot;

use crate::auth::AuthConfig;
use crate::config::Config;
use crate::metrics::Metrics;
use crate::proxy::handle_proxy_request;

struct ServerState {
    client: Client<HttpsConnector<HttpConnector>>,
    auth_config: Option<AuthConfig>,
    ip_whitelist: Option<Vec<String>>,
    metrics: Metrics,
}

async fn handle_request(
    req: Request<Body>,
    state: Arc<ServerState>,
) -> Result<Response<Body>, Box<dyn std::error::Error + Send + Sync>> {
    state.metrics.increment_total_requests();
    
    if req.uri().path() == "/health" {
        state.metrics.increment_total_responses();
        return Ok(Response::builder()
            .status(StatusCode::OK)
            .body(Body::from("{\"status\": \"ok\"}"))?);
    }
    
    if let Some(auth_config) = &state.auth_config {
        if !auth_config.authenticate(&req) {
            state.metrics.increment_total_errors();
            return Ok(AuthConfig::unauthorized_response());
        }
    }
    
    let result = handle_proxy_request(req, &state.client).await;
    
    match &result {
        Ok(_) => state.metrics.increment_total_responses(),
        Err(_) => state.metrics.increment_total_errors(),
    }
    
    result
}

pub async fn start_servers(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    let https = HttpsConnector::new();
    let client = Client::builder().build(https);
    
    let auth_config = config.auth.as_ref().map(|a| {
        AuthConfig::new(&a.username, &a.password)
    });
    
    let ip_whitelist = config.ip_whitelist.clone();
    let metrics = Metrics::new();
    
    let state = Arc::new(ServerState {
        client,
        auth_config,
        ip_whitelist,
        metrics,
    });
    
    let mut server_handles = Vec::new();
    
    for server_config in config.servers {
        let addr: SocketAddr = format!("{}:{}", server_config.address, server_config.port)
            .parse()?;
        
        let state = state.clone();
        
        let server = Server::bind(&addr)
            .serve(hyper::service::make_service_fn(move |_conn| {
                let state = state.clone();
                async move {
                    Ok::<_, hyper::Error>(hyper::service::service_fn(move |req| {
                        let state = state.clone();
                        async move {
                            handle_request(req, state).await
                        }
                    }))
                }
            }));
        
        log::info!("Starting {:?} server on {}", server_config.protocol, addr);
        
        let (tx, rx) = oneshot::channel();
        let graceful = server.with_graceful_shutdown(async { 
            rx.await.ok(); 
        });
        
        server_handles.push(tx);
        
        tokio::spawn(async move {
            if let Err(e) = graceful.await {
                log::error!("Server error: {:?}", e);
            }
        });
    }
    
    tokio::signal::ctrl_c().await?;
    log::info!("Shutting down servers...");
    
    for tx in server_handles {
        tx.send(()).ok();
    }
    
    Ok(())
}
