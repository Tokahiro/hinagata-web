//! `expenses-server health`: the health check of the container, which has no shell or curl.

use std::error::Error;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(3);

const OK: &[u8] = b"HTTP/1.1 200 ";

/// Calls `/health` on the server that listens on `address`.
pub(crate) fn ask(mut address: SocketAddr) -> Result<(), Box<dyn Error>> {
    // 0.0.0.0 is valid for listening, but not for connecting.
    if address.ip().is_unspecified() {
        address.set_ip(match address.ip() {
            IpAddr::V4(_) => Ipv4Addr::LOCALHOST.into(),
            IpAddr::V6(_) => Ipv6Addr::LOCALHOST.into(),
        });
    }
    let mut answer = [0; OK.len()];
    let mut call = || {
        let mut stream = TcpStream::connect_timeout(&address, TIMEOUT)?;
        stream.set_read_timeout(Some(TIMEOUT))?;
        write!(
            stream,
            "GET /health HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
        )?;
        stream.read_exact(&mut answer)
    };
    call().map_err(|error| format!("http://{address} does not answer: {error}"))?;
    if answer == OK {
        Ok(())
    } else {
        Err(format!("http://{address} is not healthy").into())
    }
}
