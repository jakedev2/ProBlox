use super::Session;
use anyhow::{Context, bail};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::sync::LazyLock;
use std::time::Duration;
use ureq::Agent;
use ureq::http::Response;

const USER_AGENT: &str = "ProBlox";
const ANSWER_TIMEOUT: Duration = Duration::from_secs(15);
const CSRF_HEADER: &str = "x-csrf-token";
const CHALLENGE_HEADER: &str = "rblx-challenge-id";
const TEST_SERVER_VARIABLE: &str = "XYLARBLOX_TEST_ROBLOX_WEB";

static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    Agent::new_with_config(
        Agent::config_builder()
            .user_agent(USER_AGENT)
            .timeout_global(Some(ANSWER_TIMEOUT))
            .http_status_as_error(false)
            .max_redirects(0)
            .build(),
    )
});

pub fn test_server() -> Option<String> {
    cfg!(debug_assertions)
        .then(|| std::env::var(TEST_SERVER_VARIABLE).ok())
        .flatten()
}

pub fn get<T: DeserializeOwned>(
    session: Option<&Session>,
    service: &str,
    path: &str,
) -> anyhow::Result<T> {
    let mut request = AGENT.get(address(service, path));
    if let Some(session) = session {
        request = request.header("Cookie", session.cookie());
    }
    let answer = request.call().context("Roblox can't be reached")?;
    read(answer)
}

pub fn post<T: DeserializeOwned>(
    session: Option<&Session>,
    service: &str,
    path: &str,
    body: &Value,
) -> anyhow::Result<T> {
    let answer = send(session, service, path, body, None)?;
    let csrf_token = answer
        .headers()
        .get(CSRF_HEADER)
        .and_then(|token| token.to_str().ok())
        .map(str::to_owned);
    match csrf_token {
        Some(token) if answer.status() == 403 && session.is_some() => {
            read(send(session, service, path, body, Some(&token))?)
        }
        _ => read(answer),
    }
}

fn send(
    session: Option<&Session>,
    service: &str,
    path: &str,
    body: &Value,
    csrf_token: Option<&str>,
) -> anyhow::Result<Response<ureq::Body>> {
    let mut request = AGENT.post(address(service, path));
    if let Some(session) = session {
        request = request.header("Cookie", session.cookie());
    }
    if let Some(token) = csrf_token {
        request = request.header(CSRF_HEADER, token);
    }
    request.send_json(body).context("Roblox can't be reached")
}

fn read<T: DeserializeOwned>(mut answer: Response<ureq::Body>) -> anyhow::Result<T> {
    let status = answer.status().as_u16();
    if answer.headers().contains_key(CHALLENGE_HEADER) {
        bail!("Roblox wants an extra check first. Do this once on roblox.com.");
    }
    match status {
        200..=299 => answer
            .body_mut()
            .read_json()
            .context("Roblox's answer couldn't be read"),
        401 => {
            bail!("Roblox no longer accepts the saved sign-in. Open Roblox and sign in again.")
        }
        429 => bail!("Roblox asks to slow down. Try again in a minute."),
        _ => {
            let reason = answer.body_mut().read_json::<Value>().ok();
            bail!(
                "{}",
                reason
                    .as_ref()
                    .and_then(|reason| reason["errors"][0]["message"].as_str())
                    .filter(|message| !message.is_empty())
                    .map_or_else(|| format!("Roblox answered {status}."), str::to_owned)
            )
        }
    }
}

fn address(service: &str, path: &str) -> String {
    match test_server() {
        Some(server) => format!("{server}/{service}/{path}"),
        None => format!("https://{service}.roblox.com/{path}"),
    }
}

pub fn escaped(text: &str) -> String {
    gtk::glib::Uri::escape_string(text, None, false).to_string()
}
