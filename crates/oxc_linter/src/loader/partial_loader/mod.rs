use memchr::{memmem::Finder, memmem::FinderRev};
use oxc_span::{SourceType, VALID_EXTENSIONS};

use crate::loader::JavaScriptSource;

mod astro;
mod svelte;
mod vue;
pub use astro::AstroPartialLoader;
pub use svelte::SveltePartialLoader;
pub use vue::VuePartialLoader;

const SCRIPT_START: &str = "<script";
const SCRIPT_END: &str = "</script>";
const COMMENT_START: &str = "<!--";
const COMMENT_END: &str = "-->";

/// File extensions that can contain JS/TS code in certain parts, such as in `<script>` tags, and can
/// be loaded using a [`PartialLoader`].
pub const LINT_PARTIAL_LOADER_EXTENSIONS: &[&str] = &["vue", "astro", "svelte"];

/// All valid JavaScript/TypeScript extensions, plus additional framework files that
/// contain JavaScript/TypeScript code in them (e.g., Vue, Astro, Svelte, etc.).
pub const LINTABLE_EXTENSIONS: &[&str] =
    constcat::concat_slices!([&str]: VALID_EXTENSIONS, LINT_PARTIAL_LOADER_EXTENSIONS);

/// Loader for a type of file which contains JS/TS code in certain parts.
pub enum PartialLoader {
    Vue,
    Astro,
    Svelte,
    /// A file without JS/TS code. See [`data_files`](crate::data_files).
    Data,
}

impl PartialLoader {
    /// Get the [`PartialLoader`] for a file extension.
    /// Returns `None` if the whole file is JS/TS code.
    pub fn from_ext(ext: &str) -> Option<Self> {
        match ext {
            "vue" => Some(Self::Vue),
            "astro" => Some(Self::Astro),
            "svelte" => Some(Self::Svelte),
            _ if VALID_EXTENSIONS.contains(&ext) => None,
            _ => Some(Self::Data),
        }
    }

    /// Find the JS/TS sections of a file whose text is `source_text`.
    ///
    /// The sections are returned in the order they appear in the file, and do not overlap.
    /// The linter parses them in place with `Source::parse_section`, which requires that.
    pub fn parse(self, source_text: &str) -> Vec<JavaScriptSource> {
        let sections = match self {
            Self::Vue => VuePartialLoader::new(source_text).parse(),
            Self::Astro => AstroPartialLoader::new(source_text).parse(),
            Self::Svelte => SveltePartialLoader::new(source_text).parse(),
            Self::Data => vec![],
        };

        debug_assert!(
            sections_are_in_order(&sections, source_text.len()),
            "Sections are out of order, or overlap"
        );

        sections
    }

    /// Find the JS/TS sections of a file for a linter with JS plugins.
    ///
    /// A file without any JS/TS section still gets one empty section, so JS plugins run on it
    /// and can report against the whole file.
    pub fn parse_for_external_linter(self, source_text: &str) -> Vec<JavaScriptSource> {
        let mut sections = self.parse(source_text);
        if sections.is_empty() {
            sections.push(JavaScriptSource::partial(SourceType::mjs(), 0, 0));
        }
        sections
    }
}

/// Check that `sections` are in the order they appear in a file which is `file_len` bytes long,
/// do not overlap, and are within the file.
fn sections_are_in_order(sections: &[JavaScriptSource], file_len: usize) -> bool {
    let mut prev_end = 0;
    sections.iter().all(|section| {
        let is_in_order = section.start >= prev_end
            && section.start <= section.end
            && section.end as usize <= file_len;
        prev_end = section.end;
        is_in_order
    })
}

/// Find closing angle for situations where there is another `>` in between.
/// e.g. `<script generic="T extends Record<string, string>">`
/// or `<script attribute="text with > inside">`
/// or `<script onload={() => {}}>`
fn find_script_closing_angle(source_text: &str, pointer: usize) -> Option<usize> {
    let mut open_angle = 0;
    let mut open_brace = 0;
    let mut in_quote: Option<char> = None;

    for (offset, c) in source_text[pointer..].char_indices() {
        match c {
            '"' | '\'' => {
                if let Some(q) = in_quote {
                    if q == c {
                        in_quote = None;
                    }
                } else if open_brace == 0 {
                    in_quote = Some(c);
                }
            }
            '{' if in_quote.is_none() => {
                open_brace += 1;
            }
            '}' if in_quote.is_none() && open_brace > 0 => {
                open_brace -= 1;
            }
            '<' if in_quote.is_none() && open_brace == 0 => {
                open_angle += 1;
            }
            '>' if in_quote.is_none() && open_brace == 0 => {
                if open_angle == 0 {
                    return Some(offset);
                }
                open_angle -= 1;
            }
            _ => {}
        }
    }

    None
}

fn find_script_start(
    source_text: &str,
    pointer: usize,
    script_start_finder: &Finder<'_>,
    comment_start_finder: &FinderRev<'_>,
    comment_end_finder: &Finder<'_>,
) -> Option<usize> {
    let mut new_pointer = pointer;

    loop {
        new_pointer +=
            script_start_finder.find(&source_text.as_bytes()[new_pointer..])? + SCRIPT_START.len();

        if let Some(offset) = comment_start_finder.rfind(&source_text.as_bytes()[..new_pointer]) {
            if comment_end_finder
                .find(&source_text.as_bytes()[offset + COMMENT_START.len()..new_pointer])
                .is_some()
            {
                break;
            }
        } else {
            break;
        }
    }

    Some(new_pointer - pointer)
}

enum AttributeValue<'a> {
    Empty,
    Value(&'a str),
}

fn find_attribute<'a>(content: &'a str, target: &str) -> Option<AttributeValue<'a>> {
    let mut rest = content.trim();
    if let Some(stripped) = rest.strip_prefix("<script") {
        rest = stripped;
    }

    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
        if rest.is_empty() || rest.starts_with('>') {
            return None;
        }

        let name_end = rest
            .find(|c: char| c.is_whitespace() || matches!(c, '=' | '>' | '/'))
            .unwrap_or(rest.len());
        if name_end == 0 {
            return None;
        }

        let name = &rest[..name_end];
        rest = &rest[name_end..];
        rest = rest.trim_start();

        let value = if let Some(stripped) = rest.strip_prefix('=') {
            rest = stripped.trim_start();

            match rest.chars().next() {
                Some('"' | '\'') => {
                    let quote = rest.chars().next().unwrap();
                    rest = &rest[quote.len_utf8()..];
                    let end = rest.find(quote)?;
                    let value = &rest[..end];
                    rest = &rest[end + quote.len_utf8()..];
                    AttributeValue::Value(value)
                }
                Some(_) => {
                    let end = rest
                        .find(|c: char| c.is_whitespace() || matches!(c, '>' | '/'))
                        .unwrap_or(rest.len());
                    let value = &rest[..end];
                    rest = &rest[end..];
                    AttributeValue::Value(value)
                }
                None => return None,
            }
        } else {
            AttributeValue::Empty
        };

        if name.eq_ignore_ascii_case(target) {
            return Some(value);
        }
    }
}

#[cfg(test)]
mod test_utils {
    use oxc_span::SourceType;

    use crate::loader::JavaScriptSource;

    use super::sections_are_in_order;

    /// A JS/TS section of a file, with its text.
    ///
    /// Tests of the partial loaders use this to check the text of the sections which a loader found.
    #[derive(Clone, Copy)]
    pub struct SourcePart<'a> {
        /// Text of the JS/TS code.
        pub source_text: &'a str,
        pub source_type: SourceType,
        /// Offset of start of the JS/TS code within the file.
        pub start: u32,
    }

    impl<'a> SourcePart<'a> {
        /// Collect a [`SourcePart`] for each of `sources`, into a `Vec`.
        /// `sources` must be the sections of a file whose text is `file_source_text`.
        ///
        /// # Panics
        /// Panics if `sources` are not in the order they appear in the file, or overlap.
        pub fn collect(sources: Vec<JavaScriptSource>, file_source_text: &'a str) -> Vec<Self> {
            assert!(
                sections_are_in_order(&sources, file_source_text.len()),
                "Sections are out of order, or overlap"
            );

            sources
                .into_iter()
                .map(|source| Self {
                    source_text: &file_source_text[source.start as usize..source.end as usize],
                    source_type: source.source_type,
                    start: source.start,
                })
                .collect()
        }
    }
}

#[cfg(test)]
mod test {
    use super::PartialLoader;

    #[test]
    fn test_no_script_for_external_linter() {
        for (loader, source_text) in [
            (PartialLoader::Vue, "<template></template>"),
            (PartialLoader::Svelte, "<div></div>"),
            (PartialLoader::Astro, "<div></div>"),
            (PartialLoader::Data, "<script>key</script>: value"),
        ] {
            let sections = loader.parse_for_external_linter(source_text);
            assert_eq!(sections.len(), 1);
            assert_eq!((sections[0].start, sections[0].end), (0, 0));
        }
    }
}
