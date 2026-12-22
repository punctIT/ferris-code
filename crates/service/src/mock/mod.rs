mod replies;
mod sample_data;
mod script;
mod worker;
mod world;

use std::sync::mpsc::{Receiver, Sender};

use common::{ClientRequest, ServerEvent};

use crate::mock::worker::Worker;

pub type ClientId = u64;

pub enum Input {
    Joined(ClientId, Sender<ServerEvent>),
    Asked(ClientId, ClientRequest),
    Left(ClientId),
}

pub fn run(inputs: &Receiver<Input>) {
    Worker::new(sample_data::world()).run(inputs);
}
