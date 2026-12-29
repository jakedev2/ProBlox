use super::notify_icon::{HiddenWindow, NotifyIcon};
use std::time::Duration;

const SHOWN_FOR: Duration = Duration::from_secs(10);

pub fn notify(title: &str, body: &str) {
    let (title, body) = (title.to_owned(), body.to_owned());
    std::thread::spawn(move || {
        if let Err(error) = show(&title, &body) {
            eprintln!("Couldn't show a notification: {error}");
        }
    });
}

fn show(title: &str, body: &str) -> std::io::Result<()> {
    let window = HiddenWindow::without_messages()?;
    let icon = NotifyIcon::add(&window, "ProBlox")?;
    icon.show_message(title, body)?;
    std::thread::sleep(SHOWN_FOR);
    Ok(())
}
