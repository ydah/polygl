//! PHP source to Common Core HIR adapter backed by Mago.

mod annotation;
mod class;
mod expression;
mod item;
mod lowerer;
mod statement;

use mago_allocator::LocalArena;
use mago_database::file::FileId;
use mago_span::HasSpan;
use mago_syntax::parser::parse_file_content;
use polygl_adapter_api::{FeatureTag, LanguageAdapter, LowerCtx};
use polygl_hir::Module;
use polygl_span::{Diagnostic, Diagnostics, Severity, SourceFile, Span};

use crate::lowerer::Lowerer;

const CAPABILITIES: &[FeatureTag] = &[
    FeatureTag::Core,
    FeatureTag::Tier1,
    FeatureTag::Tier2,
    FeatureTag::Arrays,
    FeatureTag::Maps,
    FeatureTag::Classes,
    FeatureTag::Meshes,
    FeatureTag::SceneNodes,
    FeatureTag::Cameras,
    FeatureTag::Textures,
    FeatureTag::Shaders,
];

#[derive(Clone, Copy, Debug, Default)]
pub struct PhpAdapter;

impl LanguageAdapter for PhpAdapter {
    fn id(&self) -> &'static str {
        "php"
    }

    fn file_extensions(&self) -> &'static [&'static str] {
        &["php"]
    }

    fn lower(
        &self,
        source: &SourceFile,
        context: &mut LowerCtx<'_>,
    ) -> Result<Module, Diagnostics> {
        let arena = LocalArena::new();
        let program = parse_file_content(&arena, FileId::zero(), source.text().as_bytes());
        let mut diagnostics = Diagnostics::new();
        for error in program.errors {
            let span = parser_diagnostic_span(
                source,
                error.start_offset() as usize,
                error.end_offset() as usize,
            );
            diagnostics.push(Diagnostic::new(
                Severity::Error,
                "E0100",
                error.to_string(),
                span,
            ));
        }
        if diagnostics.has_errors() {
            return Err(diagnostics);
        }
        let annotations = annotation::parse_annotations(source, program, &mut diagnostics);
        Lowerer::new(source, context, annotations, diagnostics).lower_program(program)
    }

    fn capabilities(&self) -> &'static [FeatureTag] {
        CAPABILITIES
    }
}

fn parser_diagnostic_span(source: &SourceFile, start: usize, end: usize) -> Span {
    // Mago's error ranges can extend past EOF or bisect UTF-8 characters.
    let text = source.text();
    let start = text.floor_char_boundary(start);
    let end = text.ceil_char_boundary(end).max(start);
    source
        .span(start, end)
        .expect("normalized diagnostic offsets are valid")
}

#[cfg(test)]
mod tests;
