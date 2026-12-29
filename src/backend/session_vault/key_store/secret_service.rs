use super::super::Key;
use super::key_from;
use anyhow::Context;
use gtk::glib::variant::{ObjectPath, ToVariant};
use gtk::{gio, glib};
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

const BUS_NAME: &str = "org.freedesktop.secrets";
const SERVICE_PATH: &str = "/org/freedesktop/secrets";
const SERVICE: &str = "org.freedesktop.Secret.Service";
const COLLECTION: &str = "org.freedesktop.Secret.Collection";
const ITEM: &str = "org.freedesktop.Secret.Item";
const PROMPT: &str = "org.freedesktop.Secret.Prompt";
const NOTHING: &str = "/";
const ITEM_LABEL: &str = "ProBlox: key of the saved Roblox sign-in";
const ITEM_ATTRIBUTES: [(&str, &str); 2] = [
    ("application", "org.xylarblox.XylarBlox"),
    ("purpose", "session-key"),
];
const ANSWER_WITHIN_MILLISECONDS: i32 = 10_000;
const TIME_TO_UNLOCK: Duration = Duration::from_secs(120);

type Secret = (ObjectPath, Vec<u8>, Vec<u8>, String);

pub fn load_or_create(new_key: impl Fn() -> anyhow::Result<Key>) -> anyhow::Result<Key> {
    let keyring = Keyring::open()?;
    match keyring.saved_key()? {
        Some(key) => Ok(key),
        None => {
            let key = new_key()?;
            keyring.save(&key)?;
            keyring
                .saved_key()?
                .filter(|saved| *saved == key)
                .context("the keyring didn't keep the key")
        }
    }
}

struct Keyring {
    bus: gio::DBusConnection,
    session: ObjectPath,
}

impl Keyring {
    fn open() -> anyhow::Result<Self> {
        let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE)?;
        let answer = call(
            &bus,
            SERVICE_PATH,
            SERVICE,
            "OpenSession",
            Some(&("plain", "".to_variant()).to_variant()),
        )?;
        let session = answer
            .child_value(1)
            .get()
            .context("the keyring opened no session")?;
        Ok(Self { bus, session })
    }

    fn saved_key(&self) -> anyhow::Result<Option<Key>> {
        let attributes: HashMap<&str, &str> = ITEM_ATTRIBUTES.into();
        let (unlocked, locked): (Vec<ObjectPath>, Vec<ObjectPath>) = self
            .ask_service("SearchItems", &(attributes,).to_variant())?
            .get()
            .context("the keyring answered in an unknown way")?;
        let item = match (unlocked.first(), locked.first()) {
            (Some(item), _) => item,
            (None, Some(item)) => {
                self.unlock(item)?;
                item
            }
            (None, None) => return Ok(None),
        };
        let answer = call(
            &self.bus,
            item.as_str(),
            ITEM,
            "GetSecret",
            Some(&(&self.session,).to_variant()),
        )?;
        let ((_, _, key, _),): (Secret,) = answer.get().context("the keyring gave no key")?;
        key_from(&key).map(Some)
    }

    fn save(&self, key: &Key) -> anyhow::Result<()> {
        let (collection,): (ObjectPath,) = self
            .ask_service("ReadAlias", &("default",).to_variant())?
            .get()
            .context("the keyring answered in an unknown way")?;
        anyhow::ensure!(
            collection.as_str() != NOTHING,
            "there is no default keyring"
        );
        self.unlock(&collection)?;

        let attributes: HashMap<&str, &str> = ITEM_ATTRIBUTES.into();
        let properties: HashMap<&str, glib::Variant> = HashMap::from([
            ("org.freedesktop.Secret.Item.Label", ITEM_LABEL.to_variant()),
            (
                "org.freedesktop.Secret.Item.Attributes",
                attributes.to_variant(),
            ),
        ]);
        let secret: Secret = (
            self.session.clone(),
            Vec::new(),
            key.to_vec(),
            "application/octet-stream".to_owned(),
        );
        let (_, prompt): (ObjectPath, ObjectPath) = call(
            &self.bus,
            collection.as_str(),
            COLLECTION,
            "CreateItem",
            Some(&(properties, secret, true).to_variant()),
        )?
        .get()
        .context("the keyring answered in an unknown way")?;
        self.answer_prompt(&prompt)
    }

    fn unlock(&self, object: &ObjectPath) -> anyhow::Result<()> {
        let (_, prompt): (Vec<ObjectPath>, ObjectPath) = self
            .ask_service("Unlock", &(vec![object.clone()],).to_variant())?
            .get()
            .context("the keyring answered in an unknown way")?;
        self.answer_prompt(&prompt)
    }

    fn answer_prompt(&self, prompt: &ObjectPath) -> anyhow::Result<()> {
        if prompt.as_str() == NOTHING {
            return Ok(());
        }
        let context = glib::MainContext::new();
        let dismissed = context.with_thread_default(|| self.show_prompt(&context, prompt))??;
        anyhow::ensure!(!dismissed, "the keyring wasn't unlocked");
        Ok(())
    }

    fn show_prompt(
        &self,
        context: &glib::MainContext,
        prompt: &ObjectPath,
    ) -> anyhow::Result<bool> {
        let main_loop = glib::MainLoop::new(Some(context), false);
        let dismissed = Rc::new(Cell::new(true));
        let _answer = self.bus.subscribe_to_signal(
            Some(BUS_NAME),
            Some(PROMPT),
            Some("Completed"),
            Some(prompt.as_str()),
            None,
            gio::DBusSignalFlags::NONE,
            glib::clone!(
                #[strong]
                main_loop,
                #[strong]
                dismissed,
                move |signal| {
                    dismissed.set(signal.parameters.child_value(0).get().unwrap_or(true));
                    main_loop.quit();
                }
            ),
        );
        call(
            &self.bus,
            prompt.as_str(),
            PROMPT,
            "Prompt",
            Some(&("",).to_variant()),
        )?;
        let time_is_up = glib::timeout_source_new(
            TIME_TO_UNLOCK,
            None,
            glib::Priority::DEFAULT,
            glib::clone!(
                #[strong]
                main_loop,
                move || {
                    main_loop.quit();
                    glib::ControlFlow::Break
                }
            ),
        );
        time_is_up.attach(Some(context));
        main_loop.run();
        time_is_up.destroy();
        Ok(dismissed.get())
    }

    fn ask_service(
        &self,
        method: &str,
        parameters: &glib::Variant,
    ) -> anyhow::Result<glib::Variant> {
        call(&self.bus, SERVICE_PATH, SERVICE, method, Some(parameters))
    }
}

fn call(
    bus: &gio::DBusConnection,
    path: &str,
    interface: &str,
    method: &str,
    parameters: Option<&glib::Variant>,
) -> anyhow::Result<glib::Variant> {
    bus.call_sync(
        Some(BUS_NAME),
        path,
        interface,
        method,
        parameters,
        None,
        gio::DBusCallFlags::NONE,
        ANSWER_WITHIN_MILLISECONDS,
        gio::Cancellable::NONE,
    )
    .map_err(|error| anyhow::anyhow!("{}", error.message()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs a running keyring and leaves a key in it"]
    fn the_keyring_gives_the_same_key_back() {
        let first = load_or_create(|| Ok([5; 32])).unwrap();
        assert_eq!(first, load_or_create(|| Ok([6; 32])).unwrap());
    }
}
