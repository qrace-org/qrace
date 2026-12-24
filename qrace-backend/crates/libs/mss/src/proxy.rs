// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The HTTP proxy that the environment gives the websocket to MSS, chosen as Python's
//! websockets does it: `ws_proxy`/`wss_proxy`, `socks_proxy`, `https_proxy`, and for a
//! ws:// address `http_proxy`, in either case, a lowercase name winning; `no_proxy` lists
//! the hosts and domains reached directly. `all_proxy` is not read, as websockets does not.

use std::collections::BTreeMap;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::rustls::{ClientConfig, RootCertStore};

/// The most bytes of a proxy's answer to a CONNECT that are read
const MAX_RESPONSE: usize = 64 * 1024;

/// A connection to the websocket server, directly or through a proxy
// a name for anything that can be read and written like a socket, so that the plain and the
// TLS connections can both be one `Box<dyn Stream>`
pub(crate) trait Stream: AsyncRead + AsyncWrite + Unpin + Send {}

impl<T: AsyncRead + AsyncWrite + Unpin + Send> Stream for T {}

/// The proxy settings of the environment
#[derive(Debug, Clone, Default)]
pub struct Proxies(BTreeMap<String, String>);

/// A proxy's address
#[derive(Debug, PartialEq, Eq)]
struct Proxy {
    is_tls: bool,
    host: String,
    port: u16,
    /// `user:password`, as written in the address
    credentials: Option<String>,
}

impl Proxies {
    /// The settings of these variables, as Python's urllib reads them
    pub fn from_vars(vars: impl IntoIterator<Item = (String, String)>) -> Self {
        // each *_proxy variable, as the scheme it names, whether its suffix is lowercase,
        // and its value
        let mut named = Vec::new();
        for (name, value) in vars {
            if let Some((scheme, is_lowercase)) = proxy_variable(&name) {
                named.push((scheme, is_lowercase, value));
            }
        }
        let mut proxies = BTreeMap::new();
        for (scheme, _, value) in &named {
            if !value.is_empty() {
                proxies.insert(scheme.clone(), value.clone());
            }
        }
        // the variables named *_proxy win over the others, and clear what they set to nothing
        for (scheme, is_lowercase, value) in &named {
            if *is_lowercase {
                if value.is_empty() {
                    proxies.remove(scheme);
                } else {
                    proxies.insert(scheme.clone(), value.clone());
                }
            }
        }
        Self(proxies)
    }

    pub fn from_environment() -> Self {
        Self::from_vars(std::env::vars_os().filter_map(|(name, value)| {
            Some((name.into_string().ok()?, value.into_string().ok()?))
        }))
    }

    /// The proxy of a websocket to `host:port`, if any
    fn get(&self, host: &str, port: u16, is_secure: bool) -> Option<&str> {
        if self.is_bypassed(host, port) {
            return None;
        }
        let schemes: &[&str] = if is_secure {
            &["wss", "socks", "https"]
        } else {
            &["ws", "socks", "https", "http"]
        };
        for scheme in schemes {
            if let Some(address) = self.0.get(*scheme) {
                return Some(address);
            }
        }
        None
    }

    fn is_bypassed(&self, host: &str, port: u16) -> bool {
        let Some(no_proxy) = self.0.get("no") else {
            return false;
        };
        if no_proxy == "*" {
            return true;
        }
        let host = host.to_lowercase();
        let with_port = format!("{host}:{port}");
        no_proxy
            .split(',')
            .any(|name| is_named_by(name, &host, &with_port))
    }
}

/// Of a `*_proxy` variable's name, the scheme it names and whether its suffix is lowercase
fn proxy_variable(name: &str) -> Option<(String, bool)> {
    let start = name.len().checked_sub("_proxy".len())?;
    let suffix = name.get(start..)?;
    if start == 0 || !suffix.eq_ignore_ascii_case("_proxy") {
        return None;
    }
    Some((name[..start].to_lowercase(), suffix == "_proxy"))
}

/// Whether an entry of `no_proxy` names the host, or a domain it is in
fn is_named_by(entry: &str, host: &str, host_with_port: &str) -> bool {
    let name = entry.trim().trim_start_matches('.').to_lowercase();
    if name.is_empty() {
        return false;
    }
    let domain = format!(".{name}");
    [host, host_with_port]
        .into_iter()
        .any(|host| host == name || host.ends_with(&domain))
}

fn parse(address: &str) -> Result<Proxy, String> {
    let refuse = |reason: String| format!("{address} isn't a valid proxy: {reason}");
    let Some((scheme, rest)) = address.split_once("://") else {
        let scheme = match address.split_once(':') {
            Some((scheme, _)) => scheme,
            None => "",
        };
        return Err(refuse(format!("scheme {scheme} isn't supported")));
    };
    let scheme = scheme.to_lowercase();
    if scheme.starts_with("socks") {
        return Err(format!(
            "connecting through a SOCKS proxy is not supported: {address}"
        ));
    }
    if scheme != "http" && scheme != "https" {
        return Err(refuse(format!("scheme {scheme} isn't supported")));
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end);
    if !matches!(tail, "" | "/") {
        return Err(refuse("path, query or fragment is meaningless".to_owned()));
    }
    let (user_info, host_port) = match authority.rsplit_once('@') {
        Some((user_info, host_port)) => (Some(user_info), host_port),
        None => (None, authority),
    };
    let Some((host, port)) = split_port(host_port) else {
        return Err(refuse("hostname isn't provided".to_owned()));
    };
    if host.is_empty() {
        return Err(refuse("hostname isn't provided".to_owned()));
    }
    let is_tls = scheme == "https";
    let default_port = if is_tls { 443 } else { 80 };
    let port = match port {
        None | Some("") => default_port,
        Some(port) => port
            .parse()
            .map_err(|_| refuse(format!("port {port} is not a port")))?,
    };
    if user_info.is_some_and(|user_info| !user_info.contains(':')) {
        return Err(refuse("username provided without password".to_owned()));
    }
    Ok(Proxy {
        is_tls,
        host: host.to_lowercase(),
        port,
        credentials: user_info.map(str::to_owned),
    })
}

/// The host and the port of `host:port`, an IPv6 host being in brackets; none for a
/// bracket that is not closed
fn split_port(host_port: &str) -> Option<(&str, Option<&str>)> {
    if let Some(bracketed) = host_port.strip_prefix('[') {
        let (host, after) = bracketed.split_once(']')?;
        return Some((host, after.strip_prefix(':')));
    }
    match host_port.split_once(':') {
        Some((host, port)) => Some((host, Some(port))),
        None => Some((host_port, None)),
    }
}

fn authority(host: &str, port: u16) -> String {
    if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// Opens a connection to the websocket server, through the environment's proxy if it
/// gives one
pub(crate) async fn connect(
    proxies: &Proxies,
    host: &str,
    port: u16,
    is_secure: bool,
) -> Result<Box<dyn Stream>, String> {
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let failed = |error: std::io::Error| error.to_string();
    let Some(address) = proxies.get(host, port, is_secure) else {
        let stream = TcpStream::connect((host, port)).await.map_err(failed)?;
        return Ok(Box::new(stream));
    };
    let proxy = parse(address)?;
    let stream = TcpStream::connect((proxy.host.as_str(), proxy.port))
        .await
        .map_err(failed)?;
    let mut stream: Box<dyn Stream> = if proxy.is_tls {
        Box::new(wrap_in_tls(stream, &proxy.host).await?)
    } else {
        Box::new(stream)
    };

    let request = connect_request(&proxy, host, port, is_secure);
    stream.write_all(request.as_bytes()).await.map_err(failed)?;
    stream.flush().await.map_err(failed)?;
    read_response(&mut stream).await?;
    Ok(stream)
}

/// The request that asks the proxy to connect to `host:port`
fn connect_request(proxy: &Proxy, host: &str, port: u16, is_secure: bool) -> String {
    let default_port = if is_secure { 443 } else { 80 };
    let target = authority(host, port);
    let host_header = if port == default_port {
        target[..target.rfind(':').unwrap_or(target.len())].to_owned()
    } else {
        target.clone()
    };
    let mut request = format!(
        "CONNECT {target} HTTP/1.1\r\nHost: {host_header}\r\nUser-Agent: bcc/{}\r\n",
        env!("CARGO_PKG_VERSION")
    );
    if let Some(credentials) = &proxy.credentials {
        request.push_str(&format!(
            "Proxy-Authorization: Basic {}\r\n",
            STANDARD.encode(credentials)
        ));
    }
    request.push_str("\r\n");
    request
}

/// Reads the proxy's answer, a byte at a time so as to take none of what follows it
async fn read_response(stream: &mut (impl AsyncRead + Unpin)) -> Result<(), String> {
    let invalid = || "did not receive a valid HTTP response from proxy".to_owned();
    let mut response = Vec::new();
    while !response.ends_with(b"\r\n\r\n") {
        if response.len() >= MAX_RESPONSE {
            return Err(invalid());
        }
        response.push(stream.read_u8().await.map_err(|_| invalid())?);
    }
    let status = status_code(&response).ok_or_else(invalid)?;
    if !(200..300).contains(&status) {
        return Err(format!("proxy rejected connection: HTTP {status}"));
    }
    Ok(())
}

/// The status code of an answer of HTTP/1.0 or 1.1
fn status_code(response: &[u8]) -> Option<u16> {
    let rest = match response.strip_prefix(b"HTTP/1.1 ") {
        Some(rest) => rest,
        None => response.strip_prefix(b"HTTP/1.0 ")?,
    };
    std::str::from_utf8(rest.get(..3)?).ok()?.parse().ok()
}

// the builder is deprecated for one that names a provider, whose ring provider is
// deprecated too: ring is the one provider this build has
#[allow(deprecated)]
async fn wrap_in_tls(stream: TcpStream, host: &str) -> Result<impl Stream + use<>, String> {
    let mut roots = RootCertStore::empty();
    roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
    let config = ClientConfig::builder()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let name = ServerName::try_from(host.to_owned()).map_err(|error| error.to_string())?;
    TlsConnector::from(Arc::new(config))
        .connect(name, stream)
        .await
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proxies(vars: &[(&str, &str)]) -> Proxies {
        Proxies::from_vars(
            vars.iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned())),
        )
    }

    #[test]
    fn the_variables_of_each_kind_of_address_are_read_in_order() {
        let all = proxies(&[
            ("HTTP_PROXY", "http://http"),
            ("Https_Proxy", "http://https"),
            ("ALL_PROXY", "http://all"),
        ]);
        assert_eq!(all.get("mss", 80, false), Some("http://https"));
        assert_eq!(all.get("mss", 443, true), Some("http://https"));
        assert_eq!(
            proxies(&[("http_proxy", "http://http")]).get("mss", 80, false),
            Some("http://http")
        );
        assert_eq!(
            proxies(&[("http_proxy", "http://http")]).get("mss", 443, true),
            None
        );
        assert_eq!(
            proxies(&[("all_proxy", "http://all")]).get("mss", 80, false),
            None
        );
        let ws = proxies(&[("WS_PROXY", "http://ws"), ("https_proxy", "http://https")]);
        assert_eq!(ws.get("mss", 80, false), Some("http://ws"));
    }

    #[test]
    fn a_lowercase_name_wins_and_clears_when_empty() {
        let both = [
            ("HTTPS_PROXY", "http://upper"),
            ("https_proxy", "http://lower"),
        ];
        assert_eq!(proxies(&both).get("mss", 80, false), Some("http://lower"));
        let cleared = [("HTTPS_PROXY", "http://upper"), ("https_proxy", "")];
        assert_eq!(proxies(&cleared).get("mss", 80, false), None);
    }

    #[test]
    fn no_proxy_lists_hosts_and_domains_reached_directly() {
        let settings = proxies(&[
            ("https_proxy", "http://proxy"),
            ("no_proxy", " .example.com, localhost ,mss:81"),
        ]);
        for (host, port, bypassed) in [
            ("example.com", 80, true),
            ("a.EXAMPLE.com", 80, true),
            ("badexample.com", 80, false),
            ("localhost", 80, true),
            ("mss", 81, true),
            ("mss", 80, false),
        ] {
            assert_eq!(
                settings.get(host, port, false).is_none(),
                bypassed,
                "{host}:{port}"
            );
        }
        let everything = proxies(&[("https_proxy", "http://proxy"), ("NO_PROXY", "*")]);
        assert_eq!(everything.get("mss", 80, false), None);
    }

    #[test]
    fn a_proxys_address_is_read_as_websockets_reads_it() {
        assert_eq!(
            parse("http://User:p%40ss@Proxy.example/"),
            Ok(Proxy {
                is_tls: false,
                host: "proxy.example".to_owned(),
                port: 80,
                credentials: Some("User:p%40ss".to_owned()),
            })
        );
        let tls = parse("https://[::1]").unwrap();
        assert_eq!(
            (tls.host.as_str(), tls.port, tls.is_tls),
            ("::1", 443, true)
        );
        for (address, reason) in [
            ("proxy:3128", "scheme proxy isn't supported"),
            ("ftp://proxy", "scheme ftp isn't supported"),
            ("http://", "hostname isn't provided"),
            ("http://proxy/path", "is meaningless"),
            ("http://user@proxy", "username provided without password"),
            ("socks5h://proxy:1080", "SOCKS"),
        ] {
            let error = parse(address).unwrap_err();
            assert!(error.contains(reason), "{address}: {error}");
        }
    }
}
