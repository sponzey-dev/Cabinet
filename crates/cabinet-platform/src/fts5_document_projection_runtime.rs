use cabinet_ports::{
    current_document_version::CurrentDocumentVersionPointerPort,
    document_repository::DocumentRepository, markdown_parser::MarkdownParser,
    projection_work::ProjectionWorkRepository, version_store::VersionStore,
};
use cabinet_usecases::{
    projection_worker::{
        ProjectionWorkerError, ProjectionWorkerOutput, ProjectionWorkerPolicy,
        RunProjectionWorkerUsecase,
    },
    search_projection_writer::SearchProjectionWriter,
    versioned_projection_processor::VersionedMarkdownProjectionProcessor,
};

use crate::fts5_search_index::Fts5SearchIndex;

/// Composes durable document projection work with the selected local FTS5 adapter.
pub fn run_fts5_document_projection_worker<R, P, D, V, M>(
    policy: ProjectionWorkerPolicy,
    repository: &mut R,
    pointer: &P,
    documents: &D,
    versions: &V,
    parser: &M,
    index: &mut Fts5SearchIndex,
) -> Result<ProjectionWorkerOutput, ProjectionWorkerError>
where
    R: ProjectionWorkRepository,
    P: CurrentDocumentVersionPointerPort,
    D: DocumentRepository,
    V: VersionStore,
    M: MarkdownParser,
{
    let mut writer = SearchProjectionWriter::new(pointer, documents, index);
    let mut processor = VersionedMarkdownProjectionProcessor::new(versions, parser, &mut writer);
    RunProjectionWorkerUsecase::new(policy).execute(repository, &mut processor)
}
