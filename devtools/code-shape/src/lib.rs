//! What the quality check (docs/QUALITY.md) needs to know about a Rust file:
//! its lines without tests, its functions, its structs and its impl blocks.
#![forbid(unsafe_code)]

use proc_macro2::Span;
use serde::Serialize;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

#[derive(Debug, Default, Serialize)]
pub struct FileShape {
    pub file: String,
    /// Lines outside `#[cfg(test)]` items.
    pub lines: usize,
    pub fns: Vec<FnShape>,
    pub structs: Vec<StructShape>,
    pub impls: Vec<ImplShape>,
    pub sync_commands: Vec<SyncCommand>,
}

#[derive(Debug, Serialize)]
pub struct FnShape {
    /// With its type or module: `Collector::flush`, `tests::merges`.
    pub name: String,
    pub start: usize,
    pub end: usize,
    pub test: bool,
}

#[derive(Debug, Serialize)]
pub struct StructShape {
    pub name: String,
    pub line: usize,
    pub fields: usize,
    pub test: bool,
}

/// An inherent impl block. Trait impls are left out: the trait sets their size.
#[derive(Debug, Serialize)]
pub struct ImplShape {
    pub name: String,
    pub line: usize,
    pub methods: usize,
    pub test: bool,
}

/// A Tauri command that isn't async: it runs on the main thread (AUDIT P2).
#[derive(Debug, Serialize)]
pub struct SyncCommand {
    pub name: String,
    pub line: usize,
}

/// Reads one file. `all_test` marks a file that holds only tests.
pub fn shape(file: &str, source: &str, all_test: bool) -> syn::Result<FileShape> {
    let tree = syn::parse_file(source)?;
    let mut walker = Walker {
        out: FileShape {
            file: file.to_owned(),
            ..FileShape::default()
        },
        path: Vec::new(),
        test: all_test,
        test_lines: 0,
    };
    walker.visit_file(&tree);
    let total = if all_test { 0 } else { source.lines().count() };
    walker.out.lines = total.saturating_sub(walker.test_lines);
    Ok(walker.out)
}

struct Walker {
    out: FileShape,
    path: Vec<String>,
    test: bool,
    test_lines: usize,
}

impl Walker {
    /// Visits an item with its name on the path, as test code if it is marked so.
    fn inside(
        &mut self,
        name: String,
        attrs: &[syn::Attribute],
        span: Span,
        f: impl FnOnce(&mut Self),
    ) {
        let outer = self.test;
        if !outer && attrs.iter().any(is_test) {
            self.test = true;
            self.test_lines += span.end().line + 1 - span.start().line;
        }
        self.path.push(name);
        f(self);
        self.path.pop();
        self.test = outer;
    }

    fn function(&mut self, span: Span) {
        self.out.fns.push(FnShape {
            name: self.path.join("::"),
            start: span.start().line,
            end: span.end().line,
            test: self.test,
        });
    }
}

impl<'ast> Visit<'ast> for Walker {
    fn visit_item_mod(&mut self, i: &'ast syn::ItemMod) {
        self.inside(i.ident.to_string(), &i.attrs, i.span(), |w| {
            visit::visit_item_mod(w, i);
        });
    }

    fn visit_item_fn(&mut self, i: &'ast syn::ItemFn) {
        self.inside(i.sig.ident.to_string(), &i.attrs, i.span(), |w| {
            w.function(i.span());
            if i.sig.asyncness.is_none() && i.attrs.iter().any(is_sync_command) {
                w.out.sync_commands.push(SyncCommand {
                    name: w.path.join("::"),
                    line: i.sig.ident.span().start().line,
                });
            }
            visit::visit_item_fn(w, i);
        });
    }

    fn visit_impl_item_fn(&mut self, i: &'ast syn::ImplItemFn) {
        self.inside(i.sig.ident.to_string(), &i.attrs, i.span(), |w| {
            w.function(i.span());
            visit::visit_impl_item_fn(w, i);
        });
    }

    fn visit_trait_item_fn(&mut self, i: &'ast syn::TraitItemFn) {
        self.inside(i.sig.ident.to_string(), &i.attrs, i.span(), |w| {
            w.function(i.span());
            visit::visit_trait_item_fn(w, i);
        });
    }

    fn visit_item_trait(&mut self, i: &'ast syn::ItemTrait) {
        self.inside(i.ident.to_string(), &i.attrs, i.span(), |w| {
            visit::visit_item_trait(w, i);
        });
    }

    fn visit_item_struct(&mut self, i: &'ast syn::ItemStruct) {
        self.inside(i.ident.to_string(), &i.attrs, i.span(), |w| {
            w.out.structs.push(StructShape {
                name: i.ident.to_string(),
                line: i.ident.span().start().line,
                fields: i.fields.len(),
                test: w.test,
            });
        });
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        let name = type_name(&i.self_ty);
        self.inside(name.clone(), &i.attrs, i.span(), |w| {
            let is_fn = |item: &&syn::ImplItem| matches!(item, syn::ImplItem::Fn(_));
            if i.trait_.is_none() {
                w.out.impls.push(ImplShape {
                    name,
                    line: i.impl_token.span.start().line,
                    methods: i.items.iter().filter(is_fn).count(),
                    test: w.test,
                });
            }
            visit::visit_item_impl(w, i);
        });
    }
}

/// `#[test]` or `#[cfg(test)]` (also inside `all(…)`, but not `not(test)`).
fn is_test(attr: &syn::Attribute) -> bool {
    if attr.path().is_ident("test") {
        return true;
    }
    let syn::Meta::List(list) = &attr.meta else {
        return false;
    };
    let condition = list.tokens.to_string();
    attr.path().is_ident("cfg")
        && !condition.contains("not")
        && condition
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word == "test")
}

/// `#[tauri::command]` or `#[command]`, but not `#[tauri::command(async)]`,
/// which runs a plain function on another thread.
fn is_sync_command(attr: &syn::Attribute) -> bool {
    let is_command = attr
        .path()
        .segments
        .last()
        .is_some_and(|s| s.ident == "command");
    let is_async = match &attr.meta {
        syn::Meta::List(list) => list
            .tokens
            .to_string()
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word == "async"),
        _ => false,
    };
    is_command && !is_async
}

fn type_name(ty: &syn::Type) -> String {
    match ty {
        syn::Type::Path(p) => p
            .path
            .segments
            .last()
            .map_or_else(|| "?".to_owned(), |s| s.ident.to_string()),
        syn::Type::Reference(r) => type_name(&r.elem),
        _ => "?".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "\
struct Pair(u8, u8);
pub struct Job<T> {
    a: T,
    b: u8,
    c: u8,
}
impl<T> Job<T> {
    const N: u8 = 1;
    fn one(&self) {}
    fn two(&self) {
        fn inner() {}
    }
}
impl Drop for Pair {
    fn drop(&mut self) {}
}
#[cfg(not(test))]
fn real() {}
#[cfg(test)]
mod tests {
    struct Big { x: u8 }
    #[test]
    fn works() {}
}
";

    #[test]
    fn counts_fields_methods_and_lines_without_tests() {
        let s = shape("a.rs", SOURCE, false).unwrap();
        assert_eq!(s.lines, 18);
        let structs: Vec<_> = s
            .structs
            .iter()
            .map(|s| (&*s.name, s.fields, s.test))
            .collect();
        assert_eq!(
            structs,
            [("Pair", 2, false), ("Job", 3, false), ("Big", 1, true)]
        );
        assert_eq!(s.impls.len(), 1, "a trait impl is not counted");
        assert_eq!((&*s.impls[0].name, s.impls[0].methods), ("Job", 2));
    }

    #[test]
    fn names_functions_by_where_they_are() {
        let s = shape("a.rs", SOURCE, false).unwrap();
        let fns: Vec<_> = s.fns.iter().map(|f| (&*f.name, f.test)).collect();
        assert_eq!(
            fns,
            [
                ("Job::one", false),
                ("Job::two", false),
                ("Job::two::inner", false),
                ("Pair::drop", false),
                ("real", false),
                ("tests::works", true),
            ]
        );
        assert_eq!((s.fns[1].start, s.fns[1].end), (10, 12));
    }

    #[test]
    fn a_test_file_has_no_lines_of_code() {
        let s = shape("tests/a.rs", "fn helper() {}\n", true).unwrap();
        assert_eq!(s.lines, 0);
        assert!(s.fns[0].test);
    }

    #[test]
    fn finds_commands_that_block_the_main_thread() {
        let source = "\
#[tauri::command]
fn slow(a: u8) {}
#[command(rename_all = \"snake_case\")]
fn slow_too() {}
#[tauri::command]
async fn fine() {}
#[tauri::command(async, rename_all = \"snake_case\")]
fn fine_too() {}
fn no_command() {}
";
        let shape = shape("a.rs", source, false).expect("parse");
        let names: Vec<_> = shape
            .sync_commands
            .iter()
            .map(|c| c.name.as_str())
            .collect();
        assert_eq!(names, ["slow", "slow_too"]);
        assert_eq!(shape.sync_commands[0].line, 2);
    }
}
