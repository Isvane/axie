use async_trait::async_trait;
use pingora::prelude::*;

pub struct AxieProxy {
    upstream_addr: String,
}

#[async_trait]
impl ProxyHttp for AxieProxy {
    type CTX = ();
    fn new_ctx(&self) -> () {
        ()
    }

    async fn upstream_peer(&self, _session: &mut Session, _ctx: &mut ()) -> Result<Box<HttpPeer>> {
        let peer = Box::new(HttpPeer::new(&self.upstream_addr, false, String::new()));
        Ok(peer)
    }

    async fn upstream_request_filter(
        &self,
        session: &mut Session,
        upstream_request: &mut RequestHeader,
        _ctx: &mut (),
    ) -> Result<()> {
        upstream_request.insert_header("Host", &self.upstream_addr)?;
        // Extract just the IP
        if let Some(inet) = session.client_addr().and_then(|addr| addr.as_inet()) {
            upstream_request.insert_header("X-Forwarded-For", inet.ip().to_string())?;
        }
        upstream_request.insert_header("X-Forwarded-For", "http")?;
        Ok(())
    }
}

fn main() {
    let mut server = Server::new(None).expect("Failed to create Pingora server");
    server.bootstrap();

    let upstream_addr = std::env::var("UPSTREAM_ADDR").unwrap_or_else(|_| "web:3000".to_string());
    let listen_addr = std::env::var("LISTEN_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());

    let mut proxy_service = http_proxy_service(&server.configuration, AxieProxy { upstream_addr });
    proxy_service.add_tcp(&listen_addr);

    server.add_service(proxy_service);
    server.run_forever();
}
