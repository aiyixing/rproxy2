use hyper::body::HttpBody;
use hyper::client::connect::HttpConnector;
use hyper::{Client, Request, Response};
use hyper_tls::HttpsConnector;
use std::net::SocketAddr;

pub async fn handle_proxy_request(
    req: Request<impl HttpBody + Send + 'static>,
    client: &Client<HttpsConnector<HttpConnector>>,
) -> Result<Response<hyper::Body>, Box<dyn std::error::Error + Send + Sync>> {
    let uri = req.uri().to_string();
    log::info!("Proxying request to: {}", uri);
    
    let response = client.request(req).await?;
    Ok(response)
}
