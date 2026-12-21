pub mod mock;
mod mock_data;
mod mock_script;

use common::{ClientRequest, ServerEvent};

pub trait Backend {
    fn send(&self, request: ClientRequest);

    fn try_recv(&self) -> Option<ServerEvent>;
}

pub type Waker = Box<dyn Fn() + Send + 'static>;
