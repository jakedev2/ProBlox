use super::request::test_server;
use anyhow::{Context, ensure};
use gtk::{gdk, glib};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::LazyLock;
use std::thread;
use std::time::Duration;

const DOWNLOADS_AT_ONCE: usize = 6;
const LARGEST_IMAGE: u64 = 8 * 1024 * 1024;
const MOST_REMEMBERED_IMAGES: usize = if cfg!(windows) { 36 } else { 400 };
const PAUSE_BEFORE_ASKING_AGAIN: Duration = Duration::from_millis(700);
const IMAGE_HOST: &str = ".rbxcdn.com";

type Waiting = Box<dyn FnOnce(&gdk::Texture)>;

struct Download {
    url: String,
    answer: async_channel::Sender<anyhow::Result<gdk::Texture>>,
}

static DOWNLOADS: LazyLock<async_channel::Sender<Download>> = LazyLock::new(|| {
    let (sender, receiver) = async_channel::unbounded::<Download>();
    for _ in 0..DOWNLOADS_AT_ONCE {
        let receiver = receiver.clone();
        thread::spawn(move || {
            while let Ok(download) = receiver.recv_blocking() {
                let _ = download
                    .answer
                    .send_blocking(fetch_patiently(&download.url));
            }
        });
    }
    sender
});

thread_local! {
    static REMEMBERED: RefCell<HashMap<String, gdk::Texture>> = RefCell::default();
    static WAITING: RefCell<HashMap<String, Vec<Waiting>>> = RefCell::default();
}

pub fn show(url: &str, when_ready: impl FnOnce(&gdk::Texture) + 'static) {
    if url.is_empty() {
        return;
    }
    if let Some(texture) = REMEMBERED.with_borrow(|images| images.get(url).cloned()) {
        when_ready(&texture);
        return;
    }
    let is_first = WAITING.with_borrow_mut(|waiting| {
        let waiting = waiting.entry(url.to_owned()).or_default();
        waiting.push(Box::new(when_ready));
        waiting.len() == 1
    });
    if !is_first {
        return;
    }

    let (sender, receiver) = async_channel::bounded(1);
    let url = url.to_owned();
    let _ = DOWNLOADS.send_blocking(Download {
        url: url.clone(),
        answer: sender,
    });
    glib::spawn_future_local(async move {
        let image = receiver.recv().await;
        let waiting = WAITING
            .with_borrow_mut(|waiting| waiting.remove(&url))
            .unwrap_or_default();
        match image {
            Ok(Ok(texture)) => {
                REMEMBERED.with_borrow_mut(|images| {
                    if images.len() >= MOST_REMEMBERED_IMAGES
                        && let Some(key) = images.keys().next().cloned()
                    {
                        images.remove(&key);
                    }
                    images.insert(url, texture.clone());
                });
                for show in waiting {
                    show(&texture);
                }
            }
            Ok(Err(error)) => eprintln!("Couldn't show a Roblox picture: {error:#}"),
            Err(_) => {}
        }
    });
}

fn fetch_patiently(url: &str) -> anyhow::Result<gdk::Texture> {
    fetch(url).or_else(|_| {
        thread::sleep(PAUSE_BEFORE_ASKING_AGAIN);
        fetch(url)
    })
}

fn fetch(url: &str) -> anyhow::Result<gdk::Texture> {
    ensure!(
        is_from_roblox(url) || test_server().is_some_and(|server| url.starts_with(&server)),
        "it isn't on Roblox's image servers"
    );
    let bytes = super::super::req_agent::api_agent()
        .get(url)
        .call()?
        .body_mut()
        .with_config()
        .limit(LARGEST_IMAGE)
        .read_to_vec()?;
    gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes)).context("it isn't a picture")
}

fn is_from_roblox(url: &str) -> bool {
    glib::Uri::parse(url, glib::UriFlags::NONE).is_ok_and(|url| {
        url.scheme() == "https" && url.host().is_some_and(|host| host.ends_with(IMAGE_HOST))
    })
}

#[cfg(test)]
mod tests {
    use super::is_from_roblox;

    #[test]
    fn only_loads_pictures_from_robloxs_servers() {
        assert!(is_from_roblox("https://tr.rbxcdn.com/a/420/420/Hat/Png"));
        for url in [
            "http://tr.rbxcdn.com/a",
            "https://tr.rbxcdn.com.evil.example/a",
            "https://evil.example/.rbxcdn.com",
            "file:///etc/passwd",
        ] {
            assert!(!is_from_roblox(url));
        }
    }
}
