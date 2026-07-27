#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalGraphCatalog {
    Documents,
    Relations,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalGraphSession {
    source_revision: String,
    document_cursor: Option<String>,
    relation_cursor: Option<String>,
    documents_exhausted: bool,
    relations_exhausted: bool,
}

impl GlobalGraphSession {
    pub fn start(source_revision: &str) -> Result<Self, GlobalGraphSessionError> {
        validate_opaque_value(source_revision)?;
        Ok(Self {
            source_revision: source_revision.to_string(),
            document_cursor: None,
            relation_cursor: None,
            documents_exhausted: false,
            relations_exhausted: false,
        })
    }

    pub fn apply_page(
        mut self,
        catalog: GlobalGraphCatalog,
        observed_revision: &str,
        next_cursor: Option<&str>,
    ) -> Result<Self, GlobalGraphSessionError> {
        validate_opaque_value(observed_revision)?;
        if observed_revision != self.source_revision {
            return Err(GlobalGraphSessionError::RevisionChanged);
        }
        if let Some(cursor) = next_cursor {
            validate_opaque_value(cursor)?;
        }
        match catalog {
            GlobalGraphCatalog::Documents if self.documents_exhausted => {
                return Err(GlobalGraphSessionError::CatalogAlreadyExhausted);
            }
            GlobalGraphCatalog::Relations if self.relations_exhausted => {
                return Err(GlobalGraphSessionError::CatalogAlreadyExhausted);
            }
            GlobalGraphCatalog::Documents => {
                self.document_cursor = next_cursor.map(str::to_string);
                self.documents_exhausted = next_cursor.is_none();
            }
            GlobalGraphCatalog::Relations => {
                self.relation_cursor = next_cursor.map(str::to_string);
                self.relations_exhausted = next_cursor.is_none();
            }
        }
        Ok(self)
    }

    pub fn resume(
        source_revision: &str,
        document_cursor: Option<&str>,
        relation_cursor: Option<&str>,
        documents_exhausted: bool,
        relations_exhausted: bool,
    ) -> Result<Self, GlobalGraphSessionError> {
        validate_opaque_value(source_revision)?;
        if let Some(cursor) = document_cursor {
            validate_opaque_value(cursor)?;
        }
        if let Some(cursor) = relation_cursor {
            validate_opaque_value(cursor)?;
        }
        if documents_exhausted && document_cursor.is_some()
            || relations_exhausted && relation_cursor.is_some()
        {
            return Err(GlobalGraphSessionError::InvalidInput);
        }
        Ok(Self {
            source_revision: source_revision.to_string(),
            document_cursor: document_cursor.map(str::to_string),
            relation_cursor: relation_cursor.map(str::to_string),
            documents_exhausted,
            relations_exhausted,
        })
    }

    pub fn complete(
        &self,
        observed_revision: &str,
    ) -> Result<CompletedGlobalGraphSession, GlobalGraphSessionError> {
        validate_opaque_value(observed_revision)?;
        if observed_revision != self.source_revision {
            return Err(GlobalGraphSessionError::RevisionChanged);
        }
        if !self.documents_exhausted || !self.relations_exhausted {
            return Err(GlobalGraphSessionError::CatalogIncomplete);
        }
        Ok(CompletedGlobalGraphSession {
            source_revision: self.source_revision.clone(),
        })
    }

    pub fn document_cursor(&self) -> Option<&str> {
        self.document_cursor.as_deref()
    }

    pub fn relation_cursor(&self) -> Option<&str> {
        self.relation_cursor.as_deref()
    }

    pub const fn documents_exhausted(&self) -> bool {
        self.documents_exhausted
    }

    pub const fn relations_exhausted(&self) -> bool {
        self.relations_exhausted
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletedGlobalGraphSession {
    source_revision: String,
}

impl CompletedGlobalGraphSession {
    pub fn source_revision(&self) -> &str {
        &self.source_revision
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalGraphSessionError {
    InvalidInput,
    RevisionChanged,
    CatalogIncomplete,
    CatalogAlreadyExhausted,
}

fn validate_opaque_value(value: &str) -> Result<(), GlobalGraphSessionError> {
    if value.trim().is_empty() || value.chars().any(char::is_control) {
        return Err(GlobalGraphSessionError::InvalidInput);
    }
    Ok(())
}
