//! Tailwind CSS's own class-name finder: what reads an app and lists every
//! name in it that could be a class. A copy of part of `tailwindcss-oxide`,
//! which is not published as a crate. See this folder's README.md.

pub mod cursor;
pub mod extractor;
pub mod fast_skip;
