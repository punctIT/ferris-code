use common::{Effort, Sight, Thinking};

use crate::provider::Abilities;
use crate::provider::apis::groq::OPTIONAL;

const UP_TO_HIGH: [&str; 2] = [OPTIONAL, "openai/gpt-oss"];

const UP_TO_XHIGH: &str = "meta-models/muse-spark";

const ALWAYS: &str = "minimaxai/minimax-m2";

const SEE: [&str; 2] = ["qwen/qwen3.8", "meta-models/muse-spark"];

const WITHOUT_TOOLS: [&str; 2] = ["allam", "groq/compound"];

const A_PICTURE: [(&str, u32); 2] = [("qwen/", 2048), ("meta-models/", 1026)];

pub(in crate::provider) fn abilities(id: &str) -> Abilities {
    let picture = A_PICTURE.iter().find(|(family, _)| id.starts_with(family));
    Abilities {
        uses_tools: !WITHOUT_TOOLS.iter().any(|family| id.starts_with(family)),
        a_picture: picture.map(|(_, tokens)| *tokens),
    }
}

pub(super) fn thinking(id: &str) -> Thinking {
    if id.starts_with(OPTIONAL) {
        Thinking::Optional
    } else if !efforts(id).is_empty() || id.starts_with(ALWAYS) {
        Thinking::Always
    } else {
        Thinking::Never
    }
}

pub(super) fn efforts(id: &str) -> Vec<Effort> {
    if UP_TO_HIGH.iter().any(|family| id.starts_with(family)) {
        Effort::between(Effort::Low, Effort::High)
    } else if id.starts_with(UP_TO_XHIGH) {
        Effort::between(Effort::Low, Effort::XHigh)
    } else {
        Vec::new()
    }
}

pub(super) fn sight(id: &str) -> Sight {
    SEE.iter().any(|family| id.starts_with(family)).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_knows_which_models_think() {
        assert_eq!(thinking("qwen/qwen3.8-27b"), Thinking::Optional);
        assert_eq!(thinking("openai/gpt-oss-120b"), Thinking::Always);
        assert_eq!(efforts("openai/gpt-oss-120b").last(), Some(&Effort::High));
        let spark = efforts("meta-models/muse-spark-open");
        assert_eq!(spark.last(), Some(&Effort::XHigh));
        assert!(efforts("minimaxai/minimax-m2.7").is_empty());
        assert_eq!(thinking("minimaxai/minimax-m2.7"), Thinking::Always);
        assert_eq!(thinking("llama-3.3-70b-versatile"), Thinking::Never);
        assert_eq!(sight("qwen/qwen3.8-27b"), Sight::Yes);
        assert_eq!(sight("openai/gpt-oss-120b"), Sight::No);
        assert_eq!(abilities("qwen/qwen3.8-27b").a_picture, Some(2048));
        assert!(abilities("openai/gpt-oss-20b").uses_tools);
        assert!(!abilities("allam-2-7b").uses_tools);
    }
}
