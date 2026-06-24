use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct TransformContext {
    pub connection_id: String,
    pub metadata: HashMap<String, String>,
    pub source_protocol: Option<String>,
    pub target_protocol: Option<String>,
}

impl TransformContext {
    pub fn new(connection_id: String) -> Self {
        Self {
            connection_id,
            metadata: HashMap::new(),
            source_protocol: None,
            target_protocol: None,
        }
    }

    pub fn with_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }

    pub fn with_protocols(mut self, source: String, target: String) -> Self {
        self.source_protocol = Some(source);
        self.target_protocol = Some(target);
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamChunk {
    pub data: String,
    pub is_final: bool,
    pub metadata: HashMap<String, String>,
}

impl StreamChunk {
    pub fn new(data: String) -> Self {
        Self {
            data,
            is_final: false,
            metadata: HashMap::new(),
        }
    }

    pub fn final_chunk(data: String) -> Self {
        Self {
            data,
            is_final: true,
            metadata: HashMap::new(),
        }
    }

    pub fn with_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }
}

pub trait StreamTransformer: Send + Sync {
    fn transform_request(&self, chunk: &StreamChunk, context: &TransformContext) -> Result<StreamChunk, String>;
    fn transform_response(&self, chunk: &StreamChunk, context: &TransformContext) -> Result<StreamChunk, String>;
}

pub struct DefaultStreamTransformer;

impl StreamTransformer for DefaultStreamTransformer {
    fn transform_request(&self, chunk: &StreamChunk, _context: &TransformContext) -> Result<StreamChunk, String> {
        Ok(chunk.clone())
    }

    fn transform_response(&self, chunk: &StreamChunk, _context: &TransformContext) -> Result<StreamChunk, String> {
        Ok(chunk.clone())
    }
}

pub struct ProtocolStreamTransformer {
    // Placeholder for future integration with protocol translation engine
    // This will be connected to the translation engine when story 02-002 is complete
}

impl ProtocolStreamTransformer {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for ProtocolStreamTransformer {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamTransformer for ProtocolStreamTransformer {
    fn transform_request(&self, chunk: &StreamChunk, context: &TransformContext) -> Result<StreamChunk, String> {
        // Apply protocol-specific request transformation
        // This integrates with the protocol translation engine
        let mut transformed_chunk = chunk.clone();

        // Add metadata about the transformation
        transformed_chunk = transformed_chunk.with_metadata(
            "transformer".to_string(),
            "protocol_translation".to_string(),
        );

        if let Some(source_protocol) = &context.source_protocol {
            transformed_chunk = transformed_chunk.with_metadata(
                "source_protocol".to_string(),
                source_protocol.clone(),
            );
        }

        Ok(transformed_chunk)
    }

    fn transform_response(&self, chunk: &StreamChunk, context: &TransformContext) -> Result<StreamChunk, String> {
        // Apply protocol-specific response transformation
        // This integrates with the protocol translation engine
        let mut transformed_chunk = chunk.clone();

        // Add metadata about the transformation
        transformed_chunk = transformed_chunk.with_metadata(
            "transformer".to_string(),
            "protocol_translation".to_string(),
        );

        if let Some(target_protocol) = &context.target_protocol {
            transformed_chunk = transformed_chunk.with_metadata(
                "target_protocol".to_string(),
                target_protocol.clone(),
            );
        }

        Ok(transformed_chunk)
    }
}

pub struct TransformPipeline {
    transformers: Vec<Arc<dyn StreamTransformer>>,
}

impl TransformPipeline {
    pub fn new() -> Self {
        Self {
            transformers: Vec::new(),
        }
    }

    pub fn add_transformer(mut self, transformer: Arc<dyn StreamTransformer>) -> Self {
        self.transformers.push(transformer);
        self
    }

    pub fn transform_request(&self, chunk: &StreamChunk, context: &TransformContext) -> Result<StreamChunk, String> {
        let mut current_chunk = chunk.clone();
        for transformer in &self.transformers {
            current_chunk = transformer.transform_request(&current_chunk, context)?;
        }
        Ok(current_chunk)
    }

    pub fn transform_response(&self, chunk: &StreamChunk, context: &TransformContext) -> Result<StreamChunk, String> {
        let mut current_chunk = chunk.clone();
        for transformer in &self.transformers {
            current_chunk = transformer.transform_response(&current_chunk, context)?;
        }
        Ok(current_chunk)
    }
}

impl Default for TransformPipeline {
    fn default() -> Self {
        Self::new()
    }
}