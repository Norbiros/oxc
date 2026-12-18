//! Whole-file view for JS plugins linting partially loaded files (Vue, Astro, Svelte).
//!
//! JS plugins see one `<script>` section at a time. This module gives them the text of the whole file
//! (`sourceCode.actualText`) and lets them report ranges anywhere in it (`context.report({ actualRange })`).

use std::ptr;

use oxc_ast_visit::utf8_to_utf16::Utf8ToUtf16;
use oxc_span::Span;

use crate::{context::ContextHost, external_linter::DiagnosticRangeKind, fixer::Message};

const BOM: &str = "\u{feff}";

pub struct ActualSource<'a> {
    /// Text of the whole file, including a BOM if it has one.
    original_source_text: &'a str,
    has_bom: bool,
    span_converter: Utf8ToUtf16,
    utf16_len: u32,
    /// Text without BOM and UTF-16 offset of the linted section in it, passed to JS.
    /// `None` if the section is the whole file.
    for_js: Option<(&'a str, u32)>,
}

impl<'a> ActualSource<'a> {
    /// `section_text` is the section's text after the linter trimmed its BOM or leading newline,
    /// `original_section_text` before.
    pub fn new(
        ctx_host: &ContextHost<'a>,
        original_section_text: &str,
        section_text: &str,
    ) -> Self {
        let original_source_text = ctx_host.actual_source_text();
        let has_bom = original_source_text.starts_with(BOM);
        let (source_text, span_converter) = if has_bom {
            let source_text = &original_source_text[BOM.len()..];
            #[expect(clippy::cast_possible_truncation)]
            let converter = Utf8ToUtf16::new_with_offset(source_text, BOM.len() as u32);
            (source_text, converter)
        } else {
            (original_source_text, Utf8ToUtf16::new(original_source_text))
        };

        #[expect(clippy::cast_possible_truncation)]
        let mut utf16_len = original_source_text.len() as u32;
        if let Some(mut converter) = span_converter.converter() {
            converter.convert_offset(&mut utf16_len);
        }

        let sub_host = ctx_host.current_sub_host();
        let for_js = if ptr::eq(original_source_text, sub_host.source_text()) {
            None
        } else {
            #[expect(clippy::cast_possible_truncation)]
            let mut section_offset = sub_host.source_text_offset()
                + (original_section_text.len() - section_text.len()) as u32;
            if let Some(mut converter) = span_converter.converter() {
                converter.convert_offset(&mut section_offset);
            }
            Some((source_text, section_offset))
        };

        Self { original_source_text, has_bom, span_converter, utf16_len, for_js }
    }

    pub fn for_js(&self) -> Option<(String, u32)> {
        self.for_js.map(|(text, offset)| (text.to_string(), offset))
    }

    /// Source text, BOM flag, span converter and UTF-16 length to convert a diagnostic reported with
    /// `actualRange` back to UTF-8. `None` for diagnostics in section coordinates.
    pub fn for_diagnostic(
        &self,
        range_kind: DiagnosticRangeKind,
    ) -> Option<(&'a str, bool, &Utf8ToUtf16, u32)> {
        match range_kind {
            DiagnosticRangeKind::Section => None,
            DiagnosticRangeKind::Actual => Some((
                self.original_source_text,
                self.has_bom,
                &self.span_converter,
                self.utf16_len,
            )),
        }
    }
}

pub fn is_disabled(ctx_host: &ContextHost, rule: &str, span: Span, in_actual_range: bool) -> bool {
    if in_actual_range {
        ctx_host.is_disabled_in_actual_coordinates(rule, span)
    } else {
        ctx_host.disable_directives().contains(rule, span)
    }
}

pub fn push_diagnostic(ctx_host: &ContextHost, message: Message, in_actual_range: bool) {
    if in_actual_range {
        ctx_host.push_diagnostic_in_actual_coordinates(message);
    } else {
        ctx_host.push_diagnostic(message);
    }
}
