use tree_sitter::{Node, Parser};

use crate::error::AppError;
use crate::services::index::parser::{
    end_line, hash_slice, node_text, signature_before_body, single_line_label, start_line,
};
use crate::services::index::types::{
    ParsedFile, ParsedImport, ParsedPiece, ParsedSymbol, PieceKind, SymbolKind,
};

pub fn parse(source: &str) -> Result<ParsedFile, AppError> {
    let mut parser = Parser::new();
    let lang = tree_sitter_python::LANGUAGE.into();
    parser
        .set_language(&lang)
        .map_err(|error| AppError::Index(format!("failed to load Python parser: {error}")))?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| AppError::Index("tree-sitter failed to parse Python source".into()))?;
    let mut state = PyExtractor {
        source,
        file: ParsedFile {
            symbols: Vec::new(),
            pieces: Vec::new(),
            imports: Vec::new(),
            implements: Vec::new(),
        },
    };
    state.walk_block(tree.root_node(), None, None);
    Ok(state.file)
}

struct PyExtractor<'a> {
    source: &'a str,
    file: ParsedFile,
}

impl<'a> PyExtractor<'a> {
    fn next_id(&self) -> usize {
        self.file.symbols.len()
    }

    fn walk_block(
        &mut self,
        container: Node<'_>,
        parent: Option<usize>,
        scope_prefix: Option<&str>,
    ) {
        let mut cursor = container.walk();
        for node in container.named_children(&mut cursor) {
            match node.kind() {
                "decorated_definition" => {
                    let is_route = has_route_decorator(node, self.source);
                    if let Some(def) = node.child_by_field_name("definition") {
                        self.visit_def(def, node, parent, scope_prefix, is_route);
                    }
                }
                "function_definition" | "class_definition" => {
                    self.visit_def(node, node, parent, scope_prefix, false);
                }
                "import_statement" => self.extract_import(node),
                "import_from_statement" => self.extract_import_from(node),
                _ => {}
            }
        }
    }

    fn visit_def(
        &mut self,
        def: Node<'_>,
        outer: Node<'_>,
        parent: Option<usize>,
        scope_prefix: Option<&str>,
        is_route: bool,
    ) {
        match def.kind() {
            "function_definition" => {
                let Some(name_node) = def.child_by_field_name("name") else {
                    return;
                };
                let name = node_text(name_node, self.source).to_owned();
                let body = def.child_by_field_name("body");
                let kind = if is_route {
                    SymbolKind::Command
                } else if scope_prefix.is_some() {
                    SymbolKind::Method
                } else {
                    SymbolKind::Function
                };
                let is_exported = !name.starts_with('_') || name == "__init__";
                let id = self.push_symbol(
                    outer,
                    def,
                    body,
                    parent,
                    scope_prefix,
                    kind,
                    name,
                    is_exported,
                );
                if let Some(body) = body {
                    self.extract_body(body, id);
                }
            }
            "class_definition" => {
                let Some(name_node) = def.child_by_field_name("name") else {
                    return;
                };
                let name = node_text(name_node, self.source).to_owned();
                let body = def.child_by_field_name("body");
                let qualified = qualify(scope_prefix, &name);
                let is_exported = !name.starts_with('_');
                let id = self.push_symbol(
                    outer,
                    def,
                    body,
                    parent,
                    scope_prefix,
                    SymbolKind::Class,
                    name,
                    is_exported,
                );
                if let Some(body) = body {
                    self.walk_block(body, Some(id), Some(&qualified));
                }
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push_symbol(
        &mut self,
        outer: Node<'_>,
        sig_node: Node<'_>,
        body: Option<Node<'_>>,
        parent: Option<usize>,
        scope_prefix: Option<&str>,
        kind: SymbolKind,
        name: String,
        is_exported: bool,
    ) -> usize {
        let temp_id = self.next_id();
        let qualified_name = qualify(scope_prefix, &name);
        let signature = signature_before_body(sig_node, body, self.source)
            .trim_end_matches(':')
            .trim()
            .to_owned();
        let body_hash = hash_slice(node_text(outer, self.source));
        self.file.symbols.push(ParsedSymbol {
            temp_id,
            parent_temp_id: parent,
            kind,
            name,
            qualified_name,
            signature,
            start_byte: outer.start_byte(),
            end_byte: outer.end_byte(),
            start_line: start_line(outer),
            end_line: end_line(outer),
            is_exported,
            body_hash,
        });
        temp_id
    }

    fn extract_import(&mut self, node: Node<'_>) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            match child.kind() {
                "dotted_name" => {
                    let raw = node_text(child, self.source).to_owned();
                    let local = raw.split('.').next().unwrap_or(&raw).to_owned();
                    self.file.imports.push(ParsedImport {
                        raw_source: raw.clone(),
                        local_name: local,
                        imported_name: raw,
                        start_byte: node.start_byte(),
                        start_line: start_line(node),
                    });
                }
                "aliased_import" => {
                    let raw = child
                        .child_by_field_name("name")
                        .map(|n| node_text(n, self.source).to_owned())
                        .unwrap_or_default();
                    let alias = child
                        .child_by_field_name("alias")
                        .map(|n| node_text(n, self.source).to_owned())
                        .unwrap_or_else(|| raw.clone());
                    if !raw.is_empty() {
                        self.file.imports.push(ParsedImport {
                            raw_source: raw.clone(),
                            local_name: alias,
                            imported_name: raw,
                            start_byte: node.start_byte(),
                            start_line: start_line(node),
                        });
                    }
                }
                _ => {}
            }
        }
    }

    fn extract_import_from(&mut self, node: Node<'_>) {
        let raw_source = node
            .child_by_field_name("module_name")
            .map(|n| node_text(n, self.source).to_owned())
            .unwrap_or_default();
        if raw_source.is_empty() {
            return;
        }
        let mut cursor = node.walk();
        for child in node.children_by_field_name("name", &mut cursor) {
            match child.kind() {
                "dotted_name" | "identifier" => {
                    let name = node_text(child, self.source).to_owned();
                    self.file.imports.push(ParsedImport {
                        raw_source: raw_source.clone(),
                        local_name: name.clone(),
                        imported_name: name,
                        start_byte: node.start_byte(),
                        start_line: start_line(node),
                    });
                }
                "aliased_import" => {
                    let imported = child
                        .child_by_field_name("name")
                        .map(|n| node_text(n, self.source).to_owned())
                        .unwrap_or_default();
                    let alias = child
                        .child_by_field_name("alias")
                        .map(|n| node_text(n, self.source).to_owned())
                        .unwrap_or_else(|| imported.clone());
                    if !imported.is_empty() {
                        self.file.imports.push(ParsedImport {
                            raw_source: raw_source.clone(),
                            local_name: alias,
                            imported_name: imported,
                            start_byte: node.start_byte(),
                            start_line: start_line(node),
                        });
                    }
                }
                _ => {}
            }
        }
    }

    fn extract_body(&mut self, node: Node<'_>, owner: usize) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            match child.kind() {
                "function_definition" | "class_definition" => continue,
                "await" => {
                    self.push_piece(owner, PieceKind::Await, child, None);
                    self.extract_body(child, owner);
                }
                "if_statement" => {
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
                "match_statement" | "conditional_expression" => {
                    self.push_piece(owner, PieceKind::Branch, child, None);
                    self.extract_body(child, owner);
                }
                "return_statement" => {
                    self.push_piece(owner, PieceKind::Return, child, None);
                    self.extract_body(child, owner);
                }
                "try_statement" | "except_clause" => {
                    self.push_piece(owner, PieceKind::ErrorHandle, child, None);
                    self.extract_body(child, owner);
                }
                "call" => {
                    if let Some(func) = child.child_by_field_name("function") {
                        let target = py_callee_leaf(node_text(func, self.source));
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
        Some(p) if !p.is_empty() => format!("{p}.{name}"),
        _ => name.to_owned(),
    }
}

fn has_route_decorator(decorated: Node<'_>, source: &str) -> bool {
    let mut cursor = decorated.walk();
    for child in decorated.named_children(&mut cursor) {
        if child.kind() == "decorator" {
            let lower = node_text(child, source).to_ascii_lowercase();
            if [
                ".get(",
                ".post(",
                ".put(",
                ".delete(",
                ".patch(",
                ".route(",
                ".command(",
                ".task(",
            ]
            .iter()
            .any(|pat| lower.contains(pat))
            {
                return true;
            }
        }
    }
    false
}

fn py_callee_leaf(raw: &str) -> String {
    raw.trim()
        .rsplit('.')
        .next()
        .unwrap_or("")
        .trim()
        .to_owned()
}

fn is_early_exit(block: Node<'_>) -> bool {
    let mut cursor = block.walk();
    let stmts: Vec<_> = block.named_children(&mut cursor).collect();
    stmts.len() == 1
        && matches!(
            stmts[0].kind(),
            "return_statement" | "raise_statement" | "break_statement" | "continue_statement"
        )
}
