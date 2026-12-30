use tree_sitter::{Node, Parser};

use crate::error::AppError;
use crate::services::index::parser::{
    end_line, hash_slice, node_text, signature_before_body, single_line_label, start_line,
};
use crate::services::index::types::{
    ParsedFile, ParsedImplements, ParsedImport, ParsedPiece, ParsedSymbol, PieceKind, SymbolKind,
};

pub fn parse(source: &str) -> Result<ParsedFile, AppError> {
    let mut parser = Parser::new();
    let lang = tree_sitter_rust::LANGUAGE.into();
    parser
        .set_language(&lang)
        .map_err(|error| AppError::Index(format!("failed to load Rust parser: {error}")))?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| AppError::Index("tree-sitter failed to parse Rust source".into()))?;
    let mut state = RustExtractor {
        source,
        file: ParsedFile {
            symbols: Vec::new(),
            pieces: Vec::new(),
            imports: Vec::new(),
            implements: Vec::new(),
        },
    };
    state.walk_items(tree.root_node(), None, None);
    Ok(state.file)
}

struct RustExtractor<'a> {
    source: &'a str,
    file: ParsedFile,
}

impl<'a> RustExtractor<'a> {
    fn next_id(&self) -> usize {
        self.file.symbols.len()
    }

    fn walk_items(
        &mut self,
        container: Node<'_>,
        parent: Option<usize>,
        scope_prefix: Option<&str>,
    ) {
        let mut cursor = container.walk();
        let children: Vec<_> = container.named_children(&mut cursor).collect();
        let mut pending_tauri_command = false;

        for node in children {
            if node.kind() == "attribute_item" {
                let text = node_text(node, self.source);
                if text.contains("tauri::command") {
                    pending_tauri_command = true;
                }
                continue;
            }
            if node.kind() == "line_comment" || node.kind() == "block_comment" {
                continue;
            }
            let is_command = pending_tauri_command && node.kind() == "function_item";
            pending_tauri_command = false;
            self.visit_item(node, parent, scope_prefix, is_command);
        }
    }

    fn visit_item(
        &mut self,
        node: Node<'_>,
        parent: Option<usize>,
        scope_prefix: Option<&str>,
        is_tauri_command: bool,
    ) {
        let is_pub = has_visibility(node);
        match node.kind() {
            "function_item" => {
                let Some(name_node) = node.child_by_field_name("name") else {
                    return;
                };
                let name = node_text(name_node, self.source).to_owned();
                let body = node.child_by_field_name("body");
                let kind = if is_tauri_command {
                    SymbolKind::Command
                } else if scope_prefix.is_some() {
                    SymbolKind::Method
                } else {
                    SymbolKind::Function
                };
                let id = self.push_symbol(node, body, parent, scope_prefix, kind, name, is_pub);
                if let Some(body) = body {
                    self.extract_body(body, id);
                }
            }
            "struct_item" | "enum_item" | "trait_item" | "type_item" | "const_item"
            | "static_item" => {
                let Some(name_node) = node.child_by_field_name("name") else {
                    return;
                };
                let kind = match node.kind() {
                    "struct_item" => SymbolKind::Struct,
                    "enum_item" => SymbolKind::Enum,
                    "trait_item" => SymbolKind::Trait,
                    "type_item" => SymbolKind::Type,
                    _ => SymbolKind::Const,
                };
                let body = node.child_by_field_name("body");
                self.push_symbol(
                    node,
                    body,
                    parent,
                    scope_prefix,
                    kind,
                    node_text(name_node, self.source).to_owned(),
                    is_pub,
                );
            }
            "mod_item" => {
                let Some(name_node) = node.child_by_field_name("name") else {
                    return;
                };
                let name = node_text(name_node, self.source).to_owned();
                let body = node.child_by_field_name("body");
                let qualified = qualify(scope_prefix, &name);
                let id = self.push_symbol(
                    node,
                    body,
                    parent,
                    scope_prefix,
                    SymbolKind::Module,
                    name,
                    is_pub,
                );
                if let Some(body) = body {
                    self.walk_items(body, Some(id), Some(&qualified));
                }
            }
            "impl_item" => {
                let Some(type_node) = node.child_by_field_name("type") else {
                    return;
                };
                let type_name = simple_type_name(node_text(type_node, self.source));
                let qualified = qualify(scope_prefix, &type_name);
                if let Some(trait_node) = node.child_by_field_name("trait") {
                    self.file.implements.push(ParsedImplements {
                        type_temp_id: self
                            .file
                            .symbols
                            .iter()
                            .find(|sym| sym.name == type_name)
                            .map(|sym| sym.temp_id),
                        trait_name: simple_type_name(node_text(trait_node, self.source)),
                        start_byte: node.start_byte(),
                        start_line: start_line(node),
                    });
                }
                if let Some(body) = node.child_by_field_name("body") {
                    self.walk_items(body, parent, Some(&qualified));
                }
            }
            "use_declaration" => {
                if let Some(arg) = node.child_by_field_name("argument") {
                    self.extract_use(arg, "", node);
                }
            }
            _ => {}
        }
    }

    fn extract_use(&mut self, node: Node<'_>, prefix: &str, root_node: Node<'_>) {
        match node.kind() {
            "identifier" => {
                let name = node_text(node, self.source).to_owned();
                let source = if prefix.is_empty() {
                    name.clone()
                } else {
                    prefix.to_owned()
                };
                self.file.imports.push(ParsedImport {
                    raw_source: source,
                    local_name: name.clone(),
                    imported_name: name,
                    start_byte: root_node.start_byte(),
                    start_line: start_line(root_node),
                });
            }
            "scoped_identifier" => {
                let full = node_text(node, self.source);
                let (mod_path, leaf) = split_rust_path(full);
                let combined = if prefix.is_empty() {
                    mod_path.to_owned()
                } else {
                    format!("{prefix}::{mod_path}")
                };
                self.file.imports.push(ParsedImport {
                    raw_source: combined,
                    local_name: leaf.to_owned(),
                    imported_name: leaf.to_owned(),
                    start_byte: root_node.start_byte(),
                    start_line: start_line(root_node),
                });
            }
            "use_as_clause" => {
                let path = node.child_by_field_name("path");
                let alias = node.child_by_field_name("alias");
                if let (Some(path), Some(alias)) = (path, alias) {
                    let (mod_path, leaf) = split_rust_path(node_text(path, self.source));
                    let combined = if prefix.is_empty() {
                        mod_path.to_owned()
                    } else {
                        format!("{prefix}::{mod_path}")
                    };
                    self.file.imports.push(ParsedImport {
                        raw_source: combined,
                        local_name: node_text(alias, self.source).to_owned(),
                        imported_name: leaf.to_owned(),
                        start_byte: root_node.start_byte(),
                        start_line: start_line(root_node),
                    });
                }
            }
            "scoped_use_list" => {
                let path = node
                    .child_by_field_name("path")
                    .map(|p| node_text(p, self.source))
                    .unwrap_or("");
                let combined = if prefix.is_empty() {
                    path.to_owned()
                } else {
                    format!("{prefix}::{path}")
                };
                if let Some(list) = node.child_by_field_name("list") {
                    self.extract_use(list, &combined, root_node);
                }
            }
            "use_list" => {
                let mut cursor = node.walk();
                for child in node.named_children(&mut cursor) {
                    self.extract_use(child, prefix, root_node);
                }
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push_symbol(
        &mut self,
        node: Node<'_>,
        body: Option<Node<'_>>,
        parent: Option<usize>,
        scope_prefix: Option<&str>,
        kind: SymbolKind,
        name: String,
        is_exported: bool,
    ) -> usize {
        let temp_id = self.next_id();
        let qualified_name = qualify(scope_prefix, &name);
        let signature = signature_before_body(node, body, self.source);
        let body_hash = hash_slice(node_text(node, self.source));
        self.file.symbols.push(ParsedSymbol {
            temp_id,
            parent_temp_id: parent,
            kind,
            name,
            qualified_name,
            signature,
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
            start_line: start_line(node),
            end_line: end_line(node),
            is_exported,
            body_hash,
        });
        temp_id
    }

    fn extract_body(&mut self, node: Node<'_>, owner: usize) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            match child.kind() {
                "function_item" | "impl_item" => continue,
                "await_expression" => {
                    self.push_piece(owner, PieceKind::Await, child, None);
                    self.extract_body(child, owner);
                }
                "if_expression" => {
                    let is_guard = child
                        .child_by_field_name("consequence")
                        .is_some_and(is_early_exit);
                    let kind = if is_guard {
                        PieceKind::Guard
                    } else {
                        PieceKind::Branch
                    };
                    self.push_piece(owner, kind, child, None);
                    self.extract_body(child, owner);
                }
                "match_expression" => {
                    self.push_piece(owner, PieceKind::Branch, child, None);
                    self.extract_body(child, owner);
                }
                "return_expression" => {
                    self.push_piece(owner, PieceKind::Return, child, None);
                    self.extract_body(child, owner);
                }
                "try_expression" => {
                    self.push_piece(owner, PieceKind::ErrorHandle, child, None);
                    self.extract_body(child, owner);
                }
                "call_expression" => {
                    if let Some(func) = child.child_by_field_name("function") {
                        let raw = node_text(func, self.source);
                        let target = rust_callee_leaf(raw);
                        if !target.is_empty() {
                            self.push_piece(owner, PieceKind::Call, child, Some(target));
                        }
                    }
                    self.extract_body(child, owner);
                }
                _ => self.extract_body(child, owner),
            }
        }
    }

    fn push_piece(
        &mut self,
        symbol_temp_id: usize,
        kind: PieceKind,
        node: Node<'_>,
        target_label: Option<String>,
    ) {
        let label = single_line_label(node_text(node, self.source), 96);
        self.file.pieces.push(ParsedPiece {
            symbol_temp_id,
            kind,
            label,
            target_label,
            start_byte: node.start_byte(),
            end_byte: node.end_byte(),
            start_line: start_line(node),
            end_line: end_line(node),
        });
    }
}

fn qualify(prefix: Option<&str>, name: &str) -> String {
    match prefix {
        Some(p) if !p.is_empty() => format!("{p}::{name}"),
        _ => name.to_owned(),
    }
}

fn has_visibility(node: Node<'_>) -> bool {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .any(|child| child.kind() == "visibility_modifier")
}

fn simple_type_name(raw: &str) -> String {
    let no_generics = raw.split('<').next().unwrap_or(raw).trim();
    no_generics
        .rsplit("::")
        .next()
        .unwrap_or(no_generics)
        .trim()
        .to_owned()
}

fn split_rust_path(raw: &str) -> (&str, &str) {
    match raw.rsplit_once("::") {
        Some((left, right)) => (left, right),
        None => ("", raw),
    }
}

fn rust_callee_leaf(raw: &str) -> String {
    let cleaned = raw.trim().split('<').next().unwrap_or(raw);
    cleaned
        .rsplit(['.', ':'])
        .find(|part| !part.is_empty())
        .unwrap_or("")
        .to_owned()
}

fn is_early_exit(block: Node<'_>) -> bool {
    let mut cursor = block.walk();
    let stmts: Vec<_> = block.named_children(&mut cursor).collect();
    stmts.len() == 1
        && matches!(
            stmts[0].kind(),
            "return_expression" | "break_expression" | "continue_expression"
        )
}
