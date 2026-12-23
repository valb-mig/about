use std::process::Command;

use about_core::agent::{Fault, Sink, Talk};

use super::bridge::Bridge;
use super::{Opening, Reader};
use crate::pipe::Pipe;

struct Chat {
    pipe: Pipe<Reader>,
    bridge: Option<Bridge>,
}

pub fn open(command: Command, opening: Opening, sink: Sink) -> Result<Box<dyn Talk>, Fault> {
    let name = opening.name;
    let (bridge, listener) = Bridge::build().ok().unzip();
    let servers = bridge.iter().map(Bridge::server).collect();
    let reader = Reader::new(opening, servers);
    let pipe = Pipe::open(command, name, reader, sink)?;
    if let (Some(bridge), Some(listener)) = (&bridge, listener) {
        bridge.listen(listener, pipe.line());
    }
    Ok(Box::new(Chat { pipe, bridge }))
}

impl Talk for Chat {
    fn send(&mut self, text: &str) -> Result<(), Fault> {
        self.pipe.play(|reader| {
            reader.send(text);
            Vec::new()
        })
    }

    fn stop(&mut self) -> Result<(), Fault> {
        self.pipe.play(Reader::stop)
    }

    fn end(&mut self, _: &str) -> Result<(), Fault> {
        Ok(())
    }

    fn tell(&mut self, call: &str, text: &str) -> Result<(), Fault> {
        if let Some(bridge) = &self.bridge {
            bridge.tell(call, text);
        }
        Ok(())
    }

    fn answer(&mut self, ask: &str, allow: bool) -> Result<(), Fault> {
        self.pipe.play(|reader| {
            reader.answer(ask, allow);
            Vec::new()
        })
    }
}
