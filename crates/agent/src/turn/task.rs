use std::sync::Arc;

use common::Sight;

use crate::context::{Budget, Window};
use crate::pictures::Album;
use crate::provider::{ChatMessage, Endpoint, Question, Thought, ToolSpec, without_calls};
use crate::tools::{Toolbox, make_picture_spec};
use crate::turn::Painter;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub endpoint: Endpoint,
    pub name: String,
    pub budget: Budget,
    pub longest_answer: Option<u32>,
    pub thought: Option<Thought>,
    pub sight: Sight,
}

#[derive(Debug, Clone)]
pub struct Task {
    pub model: Model,
    pub history: Vec<ChatMessage>,
    pub tools: Option<Toolbox>,
    pub painter: Option<Painter>,
    pub album: Arc<Album>,
    pub is_aside: bool,
}

impl Task {
    pub(super) fn talk(&self) -> Vec<ChatMessage> {
        let talk = self.history.clone();
        if self.tools.is_none() && self.painter.is_none() {
            without_calls(talk)
        } else {
            talk
        }
    }

    pub(super) fn specs(&self) -> Vec<ToolSpec> {
        let tools = self.tools.as_ref();
        let mut specs = tools.map(Toolbox::specs).unwrap_or_default();
        specs.extend(self.painter.as_ref().map(|_| make_picture_spec()));
        specs
    }

    pub(super) fn question<'a>(
        &'a self,
        window: &'a Window,
        tools: &'a [ToolSpec],
        sees: bool,
    ) -> Question<'a> {
        Question {
            model: &self.model.name,
            messages: window.messages(),
            tools,
            longest_answer: self.model.longest_answer,
            thought: self.model.thought,
            album: sees.then_some(&*self.album),
        }
    }
}
