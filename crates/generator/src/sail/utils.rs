use logos::Span;

/// An error which refers to the line where `span` starts.
pub fn error_at(input: &str, span: &Span, msg: &str) -> crate::Error {
    let lineno = input[..span.start].matches('\n').count() + 1;

    format!("line {lineno}: {msg}").into()
}
