use crate::translation::anthropic::*;
use crate::translation::openai::*;
use crate::translation::TranslationError;
use anyhow::Result;

pub fn translate_request_anthropic_to_openai(
    anthropic_req: &AnthropicRequest,
    model_mapping: &str,
) -> Result<OpenAIRequest> {
    let messages = translate_messages_anthropic_to_openai(&anthropic_req.messages)?;

    let tools = anthropic_req
        .tools
        .as_ref()
        .map(|tools| translate_tools_anthropic_to_openai(tools))
        .transpose()?;

    let tool_choice = anthropic_req
        .tool_choice
        .as_ref()
        .map(|choice| translate_tool_choice_anthropic_to_openai(choice))
        .transpose()?;

    Ok(OpenAIRequest {
        model: model_mapping.to_string(),
        messages,
        temperature: anthropic_req.temperature,
        max_tokens: Some(anthropic_req.max_tokens),
        top_p: anthropic_req.top_p,
        frequency_penalty: None,
        presence_penalty: None,
        stop: translate_stop_sequences_anthropic_to_openai(&anthropic_req.stop_sequences),
        stream: anthropic_req.stream,
        tools,
        tool_choice,
    })
}

pub fn translate_response_anthropic_to_openai(
    anthropic_resp: &AnthropicResponse,
    model_mapping: &str,
) -> Result<OpenAIResponse> {
    let message = anthropic_resp
        .content
        .first()
        .ok_or_else(|| TranslationError::MissingField("content".to_string()))?;

    let content = translate_content_block_anthropic_to_openai(message)?;

    let finish_reason = translate_stop_reason_anthropic_to_openai(&anthropic_resp.stop_reason);

    Ok(OpenAIResponse {
        id: anthropic_resp.id.clone(),
        object: "chat.completion".to_string(),
        created: chrono::Utc::now().timestamp() as u64,
        model: model_mapping.to_string(),
        choices: vec![OpenAIChoice {
            index: 0,
            message: OpenAIMessage {
                role: anthropic_resp.role.clone(),
                content,
                name: None,
                tool_calls: None,
                tool_call_id: None,
            },
            finish_reason,
        }],
        usage: OpenAIUsage {
            prompt_tokens: anthropic_resp.usage.input_tokens,
            completion_tokens: anthropic_resp.usage.output_tokens,
            total_tokens: anthropic_resp.usage.input_tokens + anthropic_resp.usage.output_tokens,
        },
    })
}

fn translate_content_block_anthropic_to_openai(
    block: &AnthropicContentBlock,
) -> Result<MessageContent> {
    match block.content_type.as_str() {
        "text" => Ok(MessageContent::Text(block.text.clone())),
        _ => Ok(MessageContent::Text(block.text.clone())),
    }
}

fn translate_stop_reason_anthropic_to_openai(reason: &str) -> String {
    match reason {
        "end_turn" => "stop".to_string(),
        "max_tokens" => "length".to_string(),
        "stop_sequence" => "stop".to_string(),
        _ => "stop".to_string(),
    }
}

fn translate_messages_anthropic_to_openai(
    anthropic_messages: &[AnthropicMessage],
) -> Result<Vec<OpenAIMessage>> {
    anthropic_messages
        .iter()
        .map(|msg| translate_message_anthropic_to_openai(msg))
        .collect()
}

fn translate_message_anthropic_to_openai(
    anthropic_msg: &AnthropicMessage,
) -> Result<OpenAIMessage> {
    let content = translate_content_anthropic_to_openai(&anthropic_msg.content)?;

    Ok(OpenAIMessage {
        role: anthropic_msg.role.clone(),
        content,
        name: None,
        tool_calls: None,
        tool_call_id: None,
    })
}

fn translate_content_anthropic_to_openai(content: &AnthropicContent) -> Result<MessageContent> {
    match content {
        AnthropicContent::Text(text) => Ok(MessageContent::Text(text.clone())),
        AnthropicContent::Multiple(blocks) => {
            let openai_blocks = blocks
                .iter()
                .map(|block| ContentBlock {
                    content_type: block.content_type.clone(),
                    text: block.text.clone(),
                })
                .collect();
            Ok(MessageContent::Multiple(openai_blocks))
        }
    }
}

fn translate_tools_anthropic_to_openai(
    anthropic_tools: &[AnthropicTool],
) -> Result<Vec<OpenAITool>> {
    anthropic_tools
        .iter()
        .map(|tool| {
            Ok(OpenAITool {
                tool_type: tool.tool_type.clone(),
                function: OpenAIFunction {
                    name: tool.name.clone(),
                    description: tool.description.clone(),
                    parameters: tool.input_schema.clone(),
                },
            })
        })
        .collect()
}

fn translate_tool_choice_anthropic_to_openai(
    choice: &AnthropicToolChoice,
) -> Result<ToolChoice> {
    match choice {
        AnthropicToolChoice::Auto { .. } => Ok(ToolChoice::Auto("auto".to_string())),
        AnthropicToolChoice::Any { .. } => Ok(ToolChoice::None("none".to_string())),
        AnthropicToolChoice::Tool { name, .. } => Ok(ToolChoice::Function {
            name: name.clone(),
        }),
    }
}

fn translate_stop_sequences_anthropic_to_openai(
    stop: &Option<Vec<String>>,
) -> Option<StopSequence> {
    match stop {
        None => None,
        Some(vec) => {
            if vec.len() == 1 {
                Some(StopSequence::Single(vec[0].clone()))
            } else {
                Some(StopSequence::Multiple(vec.clone()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translate_simple_request() {
        let anthropic_req = AnthropicRequest {
            model: "claude-3-opus".to_string(),
            messages: vec![AnthropicMessage {
                role: "user".to_string(),
                content: AnthropicContent::Text("Hello".to_string()),
            }],
            max_tokens: 1000,
            temperature: Some(0.7),
            top_p: None,
            top_k: None,
            stop_sequences: None,
            stream: None,
            tools: None,
            tool_choice: None,
        };

        let result = translate_request_anthropic_to_openai(&anthropic_req, "gpt-4");
        assert!(result.is_ok());
        let openai_req = result.unwrap();
        assert_eq!(openai_req.model, "gpt-4");
        assert_eq!(openai_req.messages.len(), 1);
        assert_eq!(openai_req.temperature, Some(0.7));
    }
}
