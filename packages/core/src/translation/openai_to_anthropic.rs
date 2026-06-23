use crate::translation::anthropic::*;
use crate::translation::openai::*;
use crate::translation::TranslationError;
use anyhow::Result;

pub fn translate_request_openai_to_anthropic(
    openai_req: &OpenAIRequest,
    model_mapping: &str,
) -> Result<AnthropicRequest> {
    let messages = translate_messages_openai_to_anthropic(&openai_req.messages)?;

    let tools = openai_req
        .tools
        .as_ref()
        .map(|tools| translate_tools_openai_to_anthropic(tools))
        .transpose()?;

    let tool_choice = openai_req
        .tool_choice
        .as_ref()
        .map(|choice| translate_tool_choice_openai_to_anthropic(choice))
        .transpose()?;

    Ok(AnthropicRequest {
        model: model_mapping.to_string(),
        messages,
        max_tokens: openai_req.max_tokens.unwrap_or(4096),
        temperature: openai_req.temperature,
        top_p: openai_req.top_p,
        top_k: None,
        stop_sequences: translate_stop_sequence_openai_to_anthropic(&openai_req.stop),
        stream: openai_req.stream,
        tools,
        tool_choice,
    })
}

pub fn translate_response_openai_to_anthropic(
    openai_resp: &OpenAIResponse,
    model_mapping: &str,
) -> Result<AnthropicResponse> {
    let content = openai_resp
        .choices
        .first()
        .map(|choice| translate_message_content_openai_to_anthropic(&choice.message.content))
        .ok_or_else(|| TranslationError::MissingField("choices".to_string()))??;

    let stop_reason = openai_resp
        .choices
        .first()
        .map(|choice| translate_finish_reason_openai_to_anthropic(&choice.finish_reason))
        .unwrap_or_else(|| "end_turn".to_string());

    Ok(AnthropicResponse {
        id: openai_resp.id.clone(),
        response_type: "message".to_string(),
        role: "assistant".to_string(),
        content: vec![content],
        stop_reason,
        model: model_mapping.to_string(),
        usage: AnthropicUsage {
            input_tokens: openai_resp.usage.prompt_tokens,
            output_tokens: openai_resp.usage.completion_tokens,
        },
    })
}

fn translate_message_content_openai_to_anthropic(
    content: &MessageContent,
) -> Result<AnthropicContentBlock> {
    match content {
        MessageContent::Text(text) => Ok(AnthropicContentBlock {
            content_type: "text".to_string(),
            text: text.clone(),
        }),
        MessageContent::Multiple(blocks) => {
            let text = blocks
                .first()
                .map(|block| block.text.clone())
                .unwrap_or_else(|| String::new());
            Ok(AnthropicContentBlock {
                content_type: "text".to_string(),
                text,
            })
        }
    }
}

fn translate_finish_reason_openai_to_anthropic(reason: &str) -> String {
    match reason {
        "stop" => "end_turn".to_string(),
        "length" => "max_tokens".to_string(),
        "content_filter" => "stop_sequence".to_string(),
        _ => "end_turn".to_string(),
    }
}

fn translate_messages_openai_to_anthropic(
    openai_messages: &[OpenAIMessage],
) -> Result<Vec<AnthropicMessage>> {
    openai_messages
        .iter()
        .map(|msg| translate_message_openai_to_anthropic(msg))
        .collect()
}

fn translate_message_openai_to_anthropic(openai_msg: &OpenAIMessage) -> Result<AnthropicMessage> {
    let content = translate_content_openai_to_anthropic(&openai_msg.content)?;

    Ok(AnthropicMessage {
        role: openai_msg.role.clone(),
        content,
    })
}

fn translate_content_openai_to_anthropic(content: &MessageContent) -> Result<AnthropicContent> {
    match content {
        MessageContent::Text(text) => Ok(AnthropicContent::Text(text.clone())),
        MessageContent::Multiple(blocks) => {
            let anthropic_blocks = blocks
                .iter()
                .map(|block| AnthropicContentBlock {
                    content_type: block.content_type.clone(),
                    text: block.text.clone(),
                })
                .collect();
            Ok(AnthropicContent::Multiple(anthropic_blocks))
        }
    }
}

fn translate_tools_openai_to_anthropic(openai_tools: &[OpenAITool]) -> Result<Vec<AnthropicTool>> {
    openai_tools
        .iter()
        .map(|tool| {
            Ok(AnthropicTool {
                tool_type: tool.tool_type.clone(),
                name: tool.function.name.clone(),
                description: tool.function.description.clone(),
                input_schema: tool.function.parameters.clone(),
            })
        })
        .collect()
}

fn translate_tool_choice_openai_to_anthropic(
    choice: &ToolChoice,
) -> Result<AnthropicToolChoice> {
    match choice {
        ToolChoice::Auto(_) => Ok(AnthropicToolChoice::Auto {
            type_: "auto".to_string(),
            auto: true,
        }),
        ToolChoice::None(_) => Ok(AnthropicToolChoice::Any {
            type_: "any".to_string(),
            any: true,
        }),
        ToolChoice::Required(_) => Ok(AnthropicToolChoice::Auto {
            type_: "auto".to_string(),
            auto: true,
        }),
        ToolChoice::Function { name } => Ok(AnthropicToolChoice::Tool {
            type_: "tool".to_string(),
            name: name.clone(),
        }),
    }
}

fn translate_stop_sequence_openai_to_anthropic(
    stop: &Option<StopSequence>,
) -> Option<Vec<String>> {
    match stop {
        None => None,
        Some(StopSequence::Single(s)) => Some(vec![s.clone()]),
        Some(StopSequence::Multiple(vec)) => Some(vec.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translate_simple_request() {
        let openai_req = OpenAIRequest {
            model: "gpt-4".to_string(),
            messages: vec![OpenAIMessage {
                role: "user".to_string(),
                content: MessageContent::Text("Hello".to_string()),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            }],
            temperature: Some(0.7),
            max_tokens: Some(1000),
            top_p: None,
            frequency_penalty: None,
            presence_penalty: None,
            stop: None,
            stream: None,
            tools: None,
            tool_choice: None,
        };

        let result = translate_request_openai_to_anthropic(&openai_req, "claude-3-opus");
        assert!(result.is_ok());
        let anthropic_req = result.unwrap();
        assert_eq!(anthropic_req.model, "claude-3-opus");
        assert_eq!(anthropic_req.messages.len(), 1);
        assert_eq!(anthropic_req.temperature, Some(0.7));
    }
}
