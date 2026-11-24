//! Use cases. They call ports and contain no transport code.

mod menu;

use menu::Menu;

/// Seam tests and transports reach the menus only through [`Bb::receive`].
#[derive(Debug, Default)]
pub struct Bb {
    menu: Menu,
}

#[derive(Debug)]
#[must_use]
pub struct Outbox {
    reply: Option<String>,
}

impl Bb {
    #[must_use]
    pub const fn new() -> Self {
        Self { menu: Menu::new() }
    }

    pub fn receive(&mut self, sender: &str, text: &str) -> Outbox {
        Outbox {
            reply: menu::dispatch(&mut self.menu, sender, text.trim()).map(str::to_owned),
        }
    }
}

impl Outbox {
    #[must_use]
    pub fn reply(&self) -> Option<&str> {
        self.reply.as_deref()
    }
}
