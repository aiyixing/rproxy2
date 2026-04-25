use rustls_pemfile::{certs, pkcs8_private_keys};
use std::fs::File;
use std::io::BufReader;

pub fn load_tls_config(
    cert_file: &str,
    key_file: &str,
) -> Result<rustls::ServerConfig, Box<dyn std::error::Error>> {
    let cert_file = File::open(cert_file)?;
    let mut cert_reader = BufReader::new(cert_file);
    let certs = certs(&mut cert_reader)
        .filter_map(|r| r.ok())
        .collect();
    
    let key_file = File::open(key_file)?;
    let mut key_reader = BufReader::new(key_file);
    let mut keys = pkcs8_private_keys(&mut key_reader)
        .filter_map(|r| r.ok());
    
    let key = keys.next().ok_or("No private key found")?;
    
    let mut config = rustls::ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, rustls::pki_types::PrivateKeyDer::Pkcs8(key))?;
    
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    
    Ok(config)
}
