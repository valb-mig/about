use about_core::agent::{Fault, Talk};

use super::Reader;
use super::wire;
use crate::pipe::Pipe;

impl Talk for Pipe<Reader> {
    fn send(&mut self, text: &str) -> Result<(), Fault> {
        self.put(&wire::text(text))
    }

    fn stop(&mut self) -> Result<(), Fault> {
        self.put(&wire::request("stop", "interrupt"))
    }

    fn end(&mut self, errand: &str) -> Result<(), Fault> {
        self.put(&wire::end(errand))
    }

    fn tell(&mut self, call: &str, text: &str) -> Result<(), Fault> {
        let reply = self.script().tell(call, text);
        reply.map_or(Ok(()), |reply| self.put(&reply))
    }

    fn answer(&mut self, ask: &str, allow: bool) -> Result<(), Fault> {
        let Some(input) = self.script().take(ask) else {
            return Ok(());
        };
        let reply = if allow {
            wire::allow(ask, input)
        } else {
            wire::deny(ask)
        };
        self.put(&reply)
    }
}
