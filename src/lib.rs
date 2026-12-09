// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! a2x-compatible asciidoc toolchain driver model.
//!
//! asciidoc's `a2x` converts `.adoc` files to various backends
//! (docbook45/5, xhtml11, htmlhelp, manpage, text, pdf) by resolving a
//! backend name, merging attributes from config files and `-a`/`-D`
//! options, and building the underlying `asciidoc`/`xmlto`/`dblatex`
//! command line. This module models backends, attribute merging, and
//! argv construction — the offline-decidable parts.

use std::collections::BTreeMap;

/// Errors raised by a2x option/backend handling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum A2xError {
    /// Unknown backend name.
    UnknownBackend(String),
    /// Backend doesn't support the requested doctype.
    BadDoctype { backend: String, doctype: String },
    /// Malformed `-a`/`-D` attribute argument.
    BadAttribute(String),
}

impl std::fmt::Display for A2xError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownBackend(b) => write!(f, "unknown backend {b:?}"),
            Self::BadDoctype { backend, doctype } => {
                write!(
                    f,
                    "backend {backend:?} does not support doctype {doctype:?}"
                )
            }
            Self::BadAttribute(a) => write!(f, "malformed attribute {a:?} (want name=value)"),
        }
    }
}

impl std::error::Error for A2xError {}

/// A conversion backend a2x knows about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backend {
    /// Canonical name (`-b` argument / file extension).
    pub name: &'static str,
    /// Output file extension produced.
    pub extension: &'static str,
    /// Toolchain used: `asciidoc` directly, `xmlto`, or `dblatex`.
    pub tool: Tool,
    /// Whether the backend is a "document" backend that accepts
    /// `--doctype` article/book.
    pub doctype_aware: bool,
}

/// The underlying tool a backend delegates to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// `asciidoc` itself.
    Asciidoc,
    /// `xmlto` (docbook → htmlhelp/xhtml/man).
    Xmlto,
    /// `dblatex`/`fop`/`prince` PDF pipeline.
    Pdf,
}

/// The built-in backend table (a2x --help list, minus pdf variants).
pub fn backends() -> &'static [Backend] {
    &[
        Backend {
            name: "docbook45",
            extension: "docbook",
            tool: Tool::Asciidoc,
            doctype_aware: true,
        },
        Backend {
            name: "docbook5",
            extension: "xml",
            tool: Tool::Asciidoc,
            doctype_aware: true,
        },
        Backend {
            name: "xhtml11",
            extension: "html",
            tool: Tool::Asciidoc,
            doctype_aware: false,
        },
        Backend {
            name: "htmlhelp",
            extension: "html",
            tool: Tool::Xmlto,
            doctype_aware: false,
        },
        Backend {
            name: "manpage",
            extension: "1",
            tool: Tool::Xmlto,
            doctype_aware: false,
        },
        Backend {
            name: "text",
            extension: "txt",
            tool: Tool::Asciidoc,
            doctype_aware: false,
        },
        Backend {
            name: "pdf",
            extension: "pdf",
            tool: Tool::Pdf,
            doctype_aware: false,
        },
    ]
}

/// Look up a backend by name or common alias.
pub fn find_backend(name: &str) -> Option<&'static Backend> {
    let n = name.to_lowercase();
    backends().iter().find(|b| {
        b.name == n
            || (n == "db" && b.name == "docbook45")
            || (n == "xhtml" && b.name == "xhtml11")
            || (n == "html" && b.name == "xhtml11")
            || (n == "man" && b.name == "manpage")
            || (n == "txt" && b.name == "text")
    })
}

/// Merged attribute set: name → value. `-a` sets document attributes,
/// `-D` sets backend-specific attributes (a2x distinguishes them but both
/// land as asciidoc attributes).
#[derive(Debug, Clone, Default)]
pub struct Attributes {
    /// `-a name=value` document attributes (`None` = `name!` unset).
    pub doc: BTreeMap<String, Option<String>>,
    /// `-D name=value` attributes (a2x passes these after -a).
    pub backend: BTreeMap<String, Option<String>>,
}

impl Attributes {
    /// Parse a `-a`/`-D` argument string `name=value` or `name!value`
    /// (unset). Returns `Err` when there's no `=`/`!`.
    pub fn parse_arg(arg: &str) -> Result<(String, Option<String>), A2xError> {
        if let Some((k, v)) = arg.split_once('=') {
            Ok((k.to_string(), Some(v.to_string())))
        } else if let Some(k) = arg.strip_suffix('!') {
            Ok((k.to_string(), None))
        } else {
            Err(A2xError::BadAttribute(arg.to_string()))
        }
    }

    /// All attributes in application order: doc then backend (backend
    /// wins on conflict, matching a2x's -D after -a).
    pub fn merged(&self) -> BTreeMap<String, Option<String>> {
        let mut m = self.doc.clone();
        for (k, v) in &self.backend {
            m.insert(k.clone(), v.clone());
        }
        m
    }
}

/// a2x invocation model.
#[derive(Debug, Clone)]
pub struct A2x {
    /// Input `.adoc` files.
    pub inputs: Vec<String>,
    /// Backend (`-b`, or inferred from `--format`/first input? default docbook45).
    pub backend: Option<String>,
    /// Doctype (`-d article|book`).
    pub doctype: Option<String>,
    /// Attributes.
    pub attrs: Attributes,
    /// `--format` alternative to `-b`.
    pub format: Option<String>,
    /// `--conf-file` attribute files (applied before -a/-D).
    pub conf_files: Vec<String>,
    /// `-D`/`--destination-dir` output dir.
    pub destination_dir: Option<String>,
}

impl A2x {
    /// The effective backend name: `-b` > `--format` > "docbook45".
    pub fn backend_name(&self) -> &str {
        self.backend
            .as_deref()
            .or(self.format.as_deref())
            .unwrap_or("docbook45")
    }

    /// Resolve the backend, validating doctype support.
    pub fn resolve(&self) -> Result<&'static Backend, A2xError> {
        let name = self.backend_name();
        let b = find_backend(name).ok_or_else(|| A2xError::UnknownBackend(name.to_string()))?;
        if let Some(dt) = &self.doctype {
            if b.doctype_aware && dt != "article" && dt != "book" {
                return Err(A2xError::BadDoctype {
                    backend: b.name.to_string(),
                    doctype: dt.clone(),
                });
            }
        }
        Ok(b)
    }

    /// Build the asciidoc argv for one input file.
    pub fn asciidoc_argv(&self, input: &str) -> Result<Vec<String>, A2xError> {
        let b = self.resolve()?;
        let mut argv = vec!["asciidoc".to_string()];
        // Backend attribute.
        argv.push("-b".to_string());
        argv.push(b.name.to_string());
        if let Some(dt) = &self.doctype {
            argv.push("-d".to_string());
            argv.push(dt.clone());
        }
        // Attributes: -a doc attrs then -D backend attrs.
        for (k, v) in &self.attrs.doc {
            argv.push("-a".to_string());
            argv.push(match v {
                Some(val) => format!("{k}={val}"),
                None => format!("{k}!"),
            });
        }
        for (k, v) in &self.attrs.backend {
            argv.push("-D".to_string());
            argv.push(match v {
                Some(val) => format!("{k}={val}"),
                None => format!("{k}!"),
            });
        }
        if let Some(dir) = &self.destination_dir {
            argv.push("-D".to_string());
            argv.push(format!("basebackend={}", dir));
        }
        argv.push(input.to_string());
        Ok(argv)
    }

    /// Output filename for an input under this backend.
    pub fn output_name(&self, input: &str) -> Result<String, A2xError> {
        let b = self.resolve()?;
        let stem = input
            .rsplit('/')
            .next()
            .unwrap_or(input)
            .trim_end_matches(".adoc")
            .trim_end_matches(".txt")
            .trim_end_matches(".asciidoc");
        Ok(format!("{stem}.{}", b.extension))
    }

    /// The second-stage tool command for non-asciidoc backends.
    /// Returns `None` when the backend is handled entirely by asciidoc.
    pub fn postprocess_argv(&self) -> Option<Vec<String>> {
        let b = self.resolve().ok()?;
        match b.tool {
            Tool::Asciidoc => None,
            Tool::Xmlto => {
                let mut argv = vec!["xmlto".to_string()];
                argv.push(match b.name {
                    "htmlhelp" => "htmlhelp".to_string(),
                    "manpage" => "man".to_string(),
                    _ => b.name.to_string(),
                });
                argv.push("OUTPUT".to_string());
                argv.push("INPUT.docbook".to_string());
                Some(argv)
            }
            Tool::Pdf => {
                // a2x pdf pipeline: asciidoc → docbook → dblatex (or the
                // configured pdf backend).
                let mut argv = vec!["dblatex".to_string(), "-P".to_string(), "latex".to_string()];
                argv.push("INPUT.xml".to_string());
                Some(argv)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_table_and_aliases() {
        assert_eq!(find_backend("docbook45").unwrap().extension, "docbook");
        assert_eq!(find_backend("db").unwrap().name, "docbook45");
        assert_eq!(find_backend("man").unwrap().name, "manpage");
        assert_eq!(find_backend("pdf").unwrap().tool, Tool::Pdf);
        assert!(find_backend("bogus").is_none());
    }

    #[test]
    fn attribute_arg_parsing() {
        assert_eq!(
            Attributes::parse_arg("toc=").unwrap(),
            ("toc".to_string(), Some("".to_string()))
        );
        assert_eq!(
            Attributes::parse_arg("toc!").unwrap(),
            ("toc".to_string(), None)
        );
        assert_eq!(
            Attributes::parse_arg("sectnums=1").unwrap(),
            ("sectnums".to_string(), Some("1".to_string()))
        );
        assert!(Attributes::parse_arg("bare").is_err());
    }

    #[test]
    fn merged_backend_attrs_win() {
        let mut a = Attributes::default();
        a.doc.insert("backend".into(), Some("docbook45".into()));
        a.backend.insert("backend".into(), Some("xhtml11".into()));
        a.backend.insert("toc".into(), Some("".into()));
        let m = a.merged();
        assert_eq!(m["backend"].as_deref(), Some("xhtml11"));
        assert_eq!(m["toc"].as_deref(), Some(""));
    }

    #[test]
    fn resolve_backend_and_doctype() {
        let a = A2x {
            inputs: vec!["x.adoc".into()],
            backend: Some("db".into()),
            doctype: Some("book".into()),
            attrs: Attributes::default(),
            format: None,
            conf_files: vec![],
            destination_dir: None,
        };
        let b = a.resolve().unwrap();
        assert_eq!(b.name, "docbook45");
        // htmlhelp isn't doctype-aware but also doesn't reject
        let a2 = A2x {
            backend: Some("htmlhelp".into()),
            doctype: Some("book".into()),
            ..a.clone()
        };
        assert!(a2.resolve().is_ok());
        let a3 = A2x {
            backend: Some("bogus".into()),
            ..a
        };
        assert_eq!(
            a3.resolve().unwrap_err(),
            A2xError::UnknownBackend("bogus".into())
        );
    }

    #[test]
    fn argv_construction() {
        let mut a = A2x {
            inputs: vec!["guide.adoc".into()],
            backend: Some("manpage".into()),
            doctype: None,
            attrs: Attributes::default(),
            format: None,
            conf_files: vec![],
            destination_dir: Some("out".into()),
        };
        a.attrs.doc.insert("doctype".into(), Some("book".into()));
        a.attrs
            .backend
            .insert("basebackend".into(), Some("manpage".into()));
        let argv = a.asciidoc_argv("guide.adoc").unwrap();
        assert_eq!(argv[0], "asciidoc");
        assert!(argv.windows(2).any(|w| w == ["-b", "manpage"]));
        assert!(argv.iter().any(|x| x == "-D"));
        assert_eq!(a.output_name("dir/guide.adoc").unwrap(), "guide.1");
        // manpage goes through xmlto
        let post = a.postprocess_argv().unwrap();
        assert_eq!(post[0], "xmlto");
        assert!(post.iter().any(|x| x == "man"));
    }

    #[test]
    fn output_names() {
        let a = A2x {
            inputs: vec![],
            backend: None,
            doctype: None,
            attrs: Attributes::default(),
            format: None,
            conf_files: vec![],
            destination_dir: None,
        };
        // default backend docbook45
        assert_eq!(a.output_name("a/b.adoc").unwrap(), "b.docbook");
        assert_eq!(a.backend_name(), "docbook45");
    }
}
