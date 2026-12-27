mod talk;

use anthropic::error::ApiErrorKind;
use anthropic::types::beta::messages::{
    BetaCacheControl, BetaContentBlockDelta, BetaContentBlockStartEventContentBlock,
    BetaEffortLevel, BetaFallbacksParam, BetaMessage, BetaMessageStreamEvent, BetaOutputConfig,
    BetaStopReason, BetaThinkingConfigAdaptive, BetaThinkingConfigBetweenTools,
    BetaThinkingConfigDisabled, BetaThinkingConfigParam, BetaThinkingDisplayMode,
    MessageCreateParams,
};
use anthropic::types::models::{CapabilitySupport, ModelInfo, ModelInfoLifecycle, ModelListParams};
use anthropic::{CallError, Client, StreamError};
use common::{Effort, LimitOf, Sight, Thinking};

use crate::provider::apis::claude::talk::Talk;
use crate::provider::transport::rate_limits;
use crate::provider::{
    Answer, Call, Endpoint, Failure, Heard, Question, RemoteModel, Thought, Usage,
};

const LONGEST_ANSWER: u32 = 64_000;
const IF_UNKNOWN: u32 = 8192;
const MOST_MODELS: i64 = 1000;

const QUIET_BETWEEN_TOOLS: &str = "claude-sonnet-5-5";
const FALLBACK: &str = "server-side-fallback-2026-07-01";
const WITH_FALLBACK: [&str; 7] = [
    "claude-fable-5-1",
    "claude-fable-5-2",
    "claude-opus-5",
    "claude-opus-5-5",
    "claude-opus-5-6",
    "claude-sonnet-5-5",
    "claude-sonnet-5-6",
];

fn client(http: &reqwest::Client, endpoint: &Endpoint) -> Result<Client, Failure> {
    let key = endpoint.key.as_ref().ok_or(Failure::KeyRejected)?;
    let client = Client::builder()
        .api_key(key.reveal())
        .base_url(endpoint.address())
        .http_client(http.clone())
        .max_retries(0)
        .build();
    client.map_err(|_| {
        Failure::Refused("The key or the address has characters that can't be sent.".into())
    })
}

pub(in crate::provider) async fn models(
    http: &reqwest::Client,
    endpoint: &Endpoint,
) -> Result<Vec<RemoteModel>, Failure> {
    let client = client(http, endpoint)?;
    let list = client
        .models()
        .list(ModelListParams::new().limit(MOST_MODELS))
        .await
        .map_err(|err| explain(&err))?;
    let size = |tokens: Option<i64>| tokens.and_then(|n| u32::try_from(n).ok());
    let models = list
        .data
        .into_iter()
        .filter(|model| !matches!(model.lifecycle, ModelInfoLifecycle::Retired))
        .map(|model| RemoteModel {
            draws: false,
            thinking: thinking(&model),
            efforts: efforts(&model),
            sight: sight(&model),
            context_window: size(model.max_input_tokens),
            longest_answer: size(model.max_tokens),
            name: Some(model.display_name).filter(|name| !name.trim().is_empty()),
            id: model.id,
        });
    Ok(models.collect())
}

fn sight(model: &ModelInfo) -> Sight {
    let can = model.capabilities.as_ref();
    can.map_or(Sight::Unknown, |can| can.image_input.supported.into())
}

fn thinking(model: &ModelInfo) -> Thinking {
    let Some(can) = model.capabilities.as_ref().map(|can| &can.thinking) else {
        return Thinking::Never;
    };
    let types = &can.types;
    let offered = |kind: &Option<CapabilitySupport>| kind.as_ref().is_some_and(|k| k.supported);
    if !can.supported || !types.adaptive.supported {
        Thinking::Never
    } else if offered(&types.disabled) || offered(&types.between_tools) {
        Thinking::Optional
    } else {
        Thinking::Always
    }
}

fn efforts(model: &ModelInfo) -> Vec<Effort> {
    let Some(can) = model.capabilities.as_ref().map(|can| &can.effort) else {
        return Vec::new();
    };
    if !can.supported || thinking(model) == Thinking::Never {
        return Vec::new();
    }
    let levels = [
        (Effort::Low, can.low.supported),
        (Effort::Medium, can.medium.supported),
        (Effort::High, can.high.supported),
        (
            Effort::XHigh,
            can.xhigh.as_ref().is_some_and(|k| k.supported),
        ),
        (Effort::Max, can.max.supported),
    ];
    let offered = levels.into_iter().filter(|(_, offered)| *offered);
    offered.map(|(effort, _)| effort).collect()
}

fn aloud() -> BetaThinkingConfigParam {
    let how = BetaThinkingConfigAdaptive::new().display(BetaThinkingDisplayMode::Summarized);
    BetaThinkingConfigParam::Adaptive(how)
}

fn think(request: MessageCreateParams, model: &str, thought: Thought) -> MessageCreateParams {
    let how = match thought {
        Thought::At(effort) => {
            let effort = BetaOutputConfig::new().effort(level(effort));
            return request.output_config(effort).thinking(aloud());
        }
        Thought::Usual => aloud(),
        Thought::Off if model.starts_with(QUIET_BETWEEN_TOOLS) => {
            BetaThinkingConfigParam::BetweenTools(BetaThinkingConfigBetweenTools::new())
        }
        Thought::Off => BetaThinkingConfigParam::Disabled(BetaThinkingConfigDisabled::new()),
    };
    request.thinking(how)
}

fn level(effort: Effort) -> BetaEffortLevel {
    match effort {
        Effort::Minimal | Effort::Low => BetaEffortLevel::Low,
        Effort::Medium => BetaEffortLevel::Medium,
        Effort::High => BetaEffortLevel::High,
        Effort::XHigh => BetaEffortLevel::XHigh,
        Effort::Max => BetaEffortLevel::Max,
    }
}

fn request(question: &Question<'_>, talk: &Talk) -> Result<MessageCreateParams, Failure> {
    let longest = question.longest_answer.unwrap_or(IF_UNKNOWN);
    let longest = i64::from(longest.min(LONGEST_ANSWER));
    let mut request = MessageCreateParams::new(question.model, talk.messages()?, longest)
        .cache_control(BetaCacheControl::ephemeral());
    if !talk.system.is_empty() {
        request = request.system(talk.system.as_str());
    }
    if !question.tools.is_empty() {
        request = request.tools(talk.tools()?);
    }
    if let Some(thought) = question.thought {
        request = think(request, question.model, thought);
    }
    if WITH_FALLBACK.contains(&question.model) {
        request = request
            .add_beta(FALLBACK)
            .fallbacks(BetaFallbacksParam::Default);
    }
    Ok(request)
}

pub(in crate::provider) async fn ask(
    http: &reqwest::Client,
    endpoint: &Endpoint,
    question: Question<'_>,
    hear: &mut (dyn FnMut(Heard) + Send),
) -> Result<Answer, Failure> {
    let talk = Talk::new(&question);
    let client = client(http, endpoint)?;
    let mut stream = client
        .beta()
        .messages()
        .create_stream(request(&question, &talk)?)
        .accumulate()
        .await
        .map_err(|err| explain(&err))?;
    hear(Heard::Started {
        limits: rate_limits::read(stream.headers(), LimitOf::RequestsPerMinute),
    });
    let mut content = String::new();
    let mut thought = false;
    while let Some(event) = stream.try_next().await.map_err(|err| midway(&err))? {
        if let Some(more) = thoughts(&event, thought) {
            thought = true;
            hear(Heard::Thought(more.to_owned()));
            continue;
        }
        let more = match &event {
            BetaMessageStreamEvent::ContentBlockStart(start)
                if !content.is_empty()
                    && matches!(
                        start.content_block,
                        BetaContentBlockStartEventContentBlock::Text(_)
                    ) =>
            {
                "\n\n"
            }
            event => event.text_delta().unwrap_or_default(),
        };
        if !more.is_empty() {
            content += more;
            hear(Heard::Text(more.to_owned()));
        }
    }
    let message = stream.final_message().await.map_err(|err| midway(&err))?;
    let cut_short = match &message.stop_reason {
        Some(BetaStopReason::Refusal) => return Err(Failure::Declined),
        Some(BetaStopReason::ModelContextWindowExceeded) => {
            return Err(Failure::TooLarge { most: None });
        }
        Some(BetaStopReason::SchemaEnforcementFailed) => return Err(Failure::BadCall),
        Some(BetaStopReason::MaxTokens) => true,
        _ => false,
    };
    let usage = Some(usage(&message));
    if cut_short {
        return Ok(Answer {
            content,
            usage,
            cut_short,
            ..Answer::default()
        });
    }
    let calls = message.tool_uses().map(|call| Call {
        id: call.id.clone(),
        name: call.name.clone(),
        arguments: call.input.to_string(),
    });
    Ok(Answer {
        calls: calls.collect(),
        content,
        usage,
        cut_short,
        original: talk.original(question.model, message),
        ..Answer::default()
    })
}

fn thoughts(event: &BetaMessageStreamEvent, thought: bool) -> Option<&str> {
    match event {
        BetaMessageStreamEvent::ContentBlockStart(start) => {
            let again = matches!(
                start.content_block,
                BetaContentBlockStartEventContentBlock::Thinking(_)
            );
            (again && thought).then_some("\n\n")
        }
        BetaMessageStreamEvent::ContentBlockDelta(event) => match &event.delta {
            BetaContentBlockDelta::Thinking(delta) => {
                Some(delta.thinking.as_str()).filter(|more| !more.is_empty())
            }
            _ => None,
        },
        _ => None,
    }
}

fn usage(message: &BetaMessage) -> Usage {
    let usage = &message.usage;
    let sent = usage.input_tokens
        + usage.cache_creation_input_tokens.unwrap_or_default()
        + usage.cache_read_input_tokens.unwrap_or_default();
    let count = |tokens: i64| u32::try_from(tokens.max(0)).unwrap_or(u32::MAX);
    Usage {
        sent: count(sent),
        reused: count(usage.cache_read_input_tokens.unwrap_or_default()),
        answered: count(usage.output_tokens),
    }
}

fn explain(err: &CallError) -> Failure {
    match err {
        CallError::Api(err) => {
            let code = err.error_code().map(ToString::to_string);
            let message = err.message().unwrap_or_default();
            let wait = err.retry_after();
            of(err.kind(), code.as_deref(), message, wait).unwrap_or_else(|| {
                Failure::of(
                    err.status().as_u16(),
                    wait,
                    message,
                    code.as_deref().unwrap_or_default(),
                )
            })
        }
        CallError::Timeout(_) | CallError::Connection(_) => Failure::Unreachable,
        CallError::Request(_) => {
            Failure::Refused("The key or the address has characters that can't be sent.".into())
        }
        CallError::Decode(_) => Failure::not_a_provider(),
        _ => Failure::Cut,
    }
}

fn midway(err: &StreamError) -> Failure {
    match err {
        StreamError::Event(err) => {
            let code = err.error_code().map(ToString::to_string);
            let message = err.message().unwrap_or_default();
            let known = of(err.kind(), code.as_deref(), message, err.retry_after());
            known.unwrap_or_else(|| Failure::midway(message, ""))
        }
        _ => Failure::Cut,
    }
}

fn of(
    kind: ApiErrorKind,
    code: Option<&str>,
    message: &str,
    wait: Option<std::time::Duration>,
) -> Option<Failure> {
    Some(match kind {
        ApiErrorKind::Authentication | ApiErrorKind::PermissionDenied => Failure::KeyRejected,
        ApiErrorKind::ContentTooLarge => Failure::TooLarge { most: None },
        ApiErrorKind::BadRequest if message.contains("prompt is too long") => {
            Failure::TooLarge { most: None }
        }
        ApiErrorKind::RateLimit if code == Some("enforced_spend_limit_reached") => {
            Failure::refused(429, message)
        }
        ApiErrorKind::RateLimit => Failure::LimitReached { wait },
        ApiErrorKind::Overloaded
        | ApiErrorKind::ServiceUnavailable
        | ApiErrorKind::GatewayTimeout
        | ApiErrorKind::InternalServerError => Failure::Busy,
        _ => return None,
    })
}
