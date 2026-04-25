use hyper::client::connect::HttpConnector;
use hyper::{Body, Client, Request, Response};
use hyper_tls::HttpsConnector;

pub async fn handle_proxy_request(
    req: Request<Body>,
    client: &Client<HttpsConnector<HttpConnector>>,
) -> Result<Response<Body>, Box<dyn std::error::Error + Send + Sync>> {
    let uri = req.uri().to_string();
    log::info!("Proxying request to: {}", uri);
    
    let response = client.request(req).await?;
    Ok(response)
}
