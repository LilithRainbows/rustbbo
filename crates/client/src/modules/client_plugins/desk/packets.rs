use plugins::api::PacketsHost;
use plugins::packets::{Incoming, Outgoing, PacketName};

use super::{Desk, Wish};

const LONGEST: usize = 16 << 10;

impl PacketsHost for Desk<'_, '_> {
    fn send(&mut self, name: Outgoing, body: &[u8]) {
        if name.is_fixed() || body.len() > LONGEST {
            log::warn!("plugin {} cannot send {name:?}", self.package.about.id);
            return;
        }
        self.ctx.bus.outbox.send_body(name.name(), body);
    }

    fn inject(&mut self, name: Incoming, body: &[u8]) {
        if name.is_fixed() || body.len() > LONGEST {
            log::warn!("plugin {} cannot inject {name:?}", self.package.about.id);
            return;
        }
        self.ctx.inject(name.name(), body);
    }

    fn block(&mut self, name: PacketName) {
        if self.kept.blocked.insert(name) {
            self.wishes.push(Wish::Listen);
        }
    }

    fn unblock(&mut self, name: PacketName) {
        if self.kept.blocked.remove(&name) {
            self.wishes.push(Wish::Listen);
        }
    }
}
