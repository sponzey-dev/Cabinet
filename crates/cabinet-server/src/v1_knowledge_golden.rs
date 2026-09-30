use crate::v1_current_knowledge::V1CurrentKnowledgeResponse;
use crate::v1_knowledge_search::{V1KnowledgeSearchResponse, V1KnowledgeSearchSource};
use crate::v1_related_knowledge::V1RelatedKnowledgeResponse;

/// Deterministic adapter-local representation used to freeze immutable v1 public fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct V1KnowledgeGoldenRenderer;

impl V1KnowledgeGoldenRenderer {
    pub const fn new() -> Self {
        Self
    }

    pub fn search(&self, response: &V1KnowledgeSearchResponse) -> String {
        let mut lines = vec!["v1.search".to_string()];
        for (index, item) in response.items().iter().enumerate() {
            lines.extend([
                format!("items[{index}].resource={:?}", item.resource()),
                format!("items[{index}].title={:?}", item.title()),
                format!("items[{index}].snippet={:?}", item.snippet()),
                format!("items[{index}].citation={:?}", item.citation()),
                format!(
                    "items[{index}].source={}",
                    match item.source() {
                        V1KnowledgeSearchSource::Document => "document",
                        V1KnowledgeSearchSource::AssetMetadata => "asset_metadata",
                    }
                ),
            ]);
        }
        lines.push(format!("source_revision={:?}", response.source_revision()));
        lines.push(match response.next_cursor() {
            Some(cursor) => format!("next_cursor={cursor:?}"),
            None => "next_cursor=null".to_string(),
        });
        lines.join("\n")
    }

    pub fn current(&self, response: &V1CurrentKnowledgeResponse) -> String {
        [
            "v1.current".to_string(),
            format!("resource={:?}", response.resource()),
            format!("title={:?}", response.title()),
            format!("markdown={:?}", response.markdown()),
            format!("source_revision={:?}", response.source_revision()),
        ]
        .join("\n")
    }

    pub fn related(&self, response: &V1RelatedKnowledgeResponse) -> String {
        let mut lines = vec!["v1.related".to_string()];
        for (index, item) in response.items().iter().enumerate() {
            lines.extend([
                format!("items[{index}].resource={:?}", item.resource()),
                format!("items[{index}].title={:?}", item.title()),
                format!("items[{index}].relation_kind={}", item.relation_kind()),
            ]);
        }
        lines.push(format!("source_revision={:?}", response.source_revision()));
        lines.join("\n")
    }
}
