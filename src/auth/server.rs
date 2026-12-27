/// Minimal TCP server that listens for the OAuth redirect on localhost.
/// Returns the full query string (e.g. "code=...&state=...").
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

use anyhow::{bail, Context};

/// How long the user has to finish the login in the browser.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(120);

pub fn wait_for_redirect(port: u16) -> anyhow::Result<String> {
    let listener = TcpListener::bind(format!("127.0.0.1:{}", port))
        .with_context(|| format!("Cannot bind to port {port} for OAuth redirect"))?;
    accept_redirect(&listener, LOGIN_TIMEOUT)
}

/// Accept connections until one carries Google's answer. Browsers also open
/// connections of their own (preconnect, favicon); those must not end the login.
fn accept_redirect(listener: &TcpListener, timeout: Duration) -> anyhow::Result<String> {
    // accept() has no timeout of its own, so poll it
    listener.set_nonblocking(true).context("Cannot configure listener")?;
    let deadline = Instant::now() + timeout;

    while Instant::now() < deadline {
        match listener.accept() {
            Ok((stream, _)) => {
                if let Some(query) = answer(stream) {
                    return Ok(query);
                }
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(e).context("Cannot accept the OAuth redirect"),
        }
    }

    bail!("No answer from the browser within {} seconds — please start the login again", timeout.as_secs())
}

/// Answer one browser request. Returns its query string if it is Google's
/// redirect, that is, if it carries a `code` or an `error`.
fn answer(mut stream: TcpStream) -> Option<String> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;

    let mut request_line = String::new();
    BufReader::new(&stream).read_line(&mut request_line).ok()?;

    // "GET /?code=...&state=... HTTP/1.1"
    let query = request_line
        .split_whitespace()
        .nth(1)
        .and_then(|path| path.split_once('?'))
        .map(|(_, q)| q.to_string())
        .unwrap_or_default();
    let has = |name: &str| url::form_urlencoded::parse(query.as_bytes()).any(|(k, _)| k == name);

    let (status, headline, text) = if has("error") {
        ("200 OK", "Login not completed", "Google did not grant access. Details are in the terminal.")
    } else if has("code") {
        ("200 OK", "Login received ✓", "You can close this tab and return to the terminal.")
    } else {
        ("404 Not Found", "Not found", "")
    };
    let html = format!("<html><body><h2>{headline}</h2><p>{text}</p></body></html>");
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
        html.len(),
    );
    // The page is a courtesy; the login does not depend on it
    let _ = stream.write_all(response.as_bytes());

    (has("code") || has("error")).then_some(query)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    /// Send the requests one after another; returns the result and the pages.
    fn run(requests: &[&str]) -> (anyhow::Result<String>, Vec<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let requests: Vec<String> = requests.iter().map(|r| r.to_string()).collect();
        let client = std::thread::spawn(move || {
            requests
                .iter()
                .map(|path| {
                    let mut stream = TcpStream::connect(addr).unwrap();
                    write!(stream, "GET {path} HTTP/1.1\r\n\r\n").unwrap();
                    let mut page = String::new();
                    // The server may reset the connection after its answer
                    let _ = stream.read_to_string(&mut page);
                    page
                })
                .collect()
        });
        let result = accept_redirect(&listener, Duration::from_secs(10));
        (result, client.join().unwrap())
    }

    #[test]
    fn other_browser_requests_do_not_end_the_login() {
        let (result, pages) = run(&["/favicon.ico", "/?state=s&code=c"]);
        assert_eq!(result.unwrap(), "state=s&code=c");
        assert!(pages[1].contains("Login received"), "{}", pages[1]);
    }

    #[test]
    fn a_denied_login_is_not_shown_as_success() {
        let (result, pages) = run(&["/?error=access_denied&state=s"]);
        assert_eq!(result.unwrap(), "error=access_denied&state=s");
        assert!(pages[0].contains("Login not completed"), "{}", pages[0]);
    }

    #[test]
    fn waiting_ends_at_the_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let err = accept_redirect(&listener, Duration::from_millis(50)).unwrap_err();
        assert!(err.to_string().contains("start the login again"), "{err}");
    }
}
