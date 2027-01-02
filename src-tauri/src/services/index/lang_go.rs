use tree_sitter::{Node, Parser};

use crate::error::AppError;
use crate::services::index::parser::{
    end_line, hash_slice, node_text, signature_before_body, single_line_label, start_line,
    unquote_string,
};
use crate::services::index::types::{
    ParsedFile, ParsedImport, ParsedPiece, ParsedSymbol, PieceKind, SymbolKind,
};

pub fn parse(source: &str) -> Result<ParsedFile, AppError> {
    let mut parser = Parser::new();
    let lang = tree_sitter_go::LANGUAGE.into();
    parser
        .set_language(&lang)
        .map_err(|error| AppError::Index(format!("failed to load Go parser: {error}")))?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| AppError::Index("tree-sitter failed to parse Go source".into()))?;
    let mut state = GoExtractor {
        source,
        file: ParsedFile {
            symbols: Vec::new(),
            pieces: Vec::new(),
            imports: Vec::new(),
            implements: Vec::new(),
        },
    };
    state.walk_top(tree.root_node());
    Ok(state.file)
}

struct GoExtractor<'a> {
    source: &'a str,
    file: ParsedFile,
}

impl<'a> GoExtractor<'a> {
    fn next_id(&self) -> usize {
        self.file.symbols.len()
    }

    fn walk_top(&mut self, root: Node<'_>) {
        let mut cursor = root.walk();
        for node in root.named_children(&mut cursor) {
            match node.kind() {
                "function_declaration" => self.visit_function(node, None),
                "method_declaration" => {
                    let receiver = node
                        .child_by_field_name("receiver")
                        .and_then(|r| extract_receiver_type(r, self.source));
                    self.visit_function(node, receiver.as_deref());
                }
                "type_declaration" => self.visit_type_decl(node),
                "import_declaration" => self.extract_imports(node),
                _ => {}
            }
        }
    }

    fn visit_function(&mut self, node: Node<'_>, receiver: Option<&str>) {
        let Some(name_node) = node.child_by_field_name("name") else {
            return;
        };
        let name = node_text(name_node, self.source).to_owned();
        let body = node.child_by_field_name("body");
        let is_exported = name.chars().next().is_some_and(char::is_uppercase);
        let kind = if receiver.is_some() {
            SymbolKind::Method
        } else if name == "main" || is_http_handler(node, self.source) {
            SymbolKind::Command
        } else {
            SymbolKind::Function
        };
        let id = self.push_symbol(node, body, receiver, kind, name, is_exported);
        if let Some(body) = body {
            self.extract_body(body, id);
        }
    }

    fn visit_type_decl(&mut self, decl: Node<'_>) {
        let mut cursor = decl.walk();
        for child in decl.named_children(&mut cursor) {
            if child.kind() != "type_spec" {
                continue;
            }
            let Some(name_node) = child.child_by_field_name("name") else {
                continue;
            };
            let name = node_text(name_node, self.source).to_owned();
            let is_exported = name.chars().next().is_some_and(char::is_uppercase);
            let type_node = child.child_by_field_name("type");
            let kind = match type_node.map(|t| t.kind()) {
                Some("struct_type") => SymbolKind::Struct,
                Some("interface_type") => SymbolKind::Interface,
                _ => SymbolKind::Type,
            };
            self.push_symbol(child, type_node, None, kind, name, is_exported);
        }
    }

    fn extract_imports(&mut self, decl: Node<'_>) {
        let mut cursor = decl.walk();
        for child in decl.named_children(&mut cursor) {
            if child.kind() == "import_spec" {
                self.push_import_spec(child);
            } else if child.kind() == "import_spec_list" {
                let mut inner = child.walk();
                for spec in child.named_children(&mut inner) {
                    if spec.kind() == "import_spec" {
                        self.push_import_spec(spec);
                    }
                }
            }
        }
    }

    fn push_import_spec(&mut self, spec: Node<'_>) {
        let Some(path_node) = spec.child_by_field_name("path") else {
            return;
        };
        let raw = unquote_string(node_text(path_node, self.source));
        if raw.is_empty() {
            return;
        }
        let local = spec
            .child_by_field_name("name")
            .map(|n| node_text(n, self.source).to_owned())
            .unwrap_or_else(|| raw.rsplit('/').next().unwrap_or(&raw).to_owned());
        self.file.imports.push(ParsedImport {
            raw_source: raw.clone(),
            local_name: local,
            imported_name: raw,
            start_byte: spec.start_byte(),
            start_line: start_line(spec),
        });
    }

    fn push_symbol(
        &mut self,
        node: Node<'_>,
        body: Option<Node<'_>>,
        scope_prefix: Option<&str>,
        kind: SymbolKind,
        name: String,
        is_exported: bool,
    ) -> usize {
        let temp_id = self.next_id();
        let qualified_name = match scope_prefix {
            Some(p) if !p.is_empty() => format!("{p}.{name}"),
            _ => name.clone(),
        };
        let signature = signature_before_body(node, body, self.source);
        let body_hash = hash_slice(node_text(node, self.source));
        self.file.symbols.push(ParsedSymbol {
            temp_id,
            parent_temp_id: None,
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
                "expression_switch_statement" | "type_switch_statement" | "select_statement" => {
                    self.push_piece(owner, PieceKind::Branch, child, None);
                    self.extract_body(child, owner);
                }
                "return_statement" => {
                    self.push_piece(owner, PieceKind::Return, child, None);
                    self.extract_body(child, owner);
                }
                "defer_statement" => {
                    self.push_piece(owner, PieceKind::ErrorHandle, child, None);
                    self.extract_body(child, owner);
                }
                "call_expression" => {
                    if let Some(func) = child.child_by_field_name("function") {
                        let target = go_callee_leaf(node_text(func, self.source));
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

fn extract_receiver_type(receiver: Node<'_>, source: &str) -> Option<String> {
    let text = node_text(receiver, source);
    let cleaned = text.trim_matches(|c| c == '(' || c == ')').trim();
    let type_part = cleaned.split_whitespace().last()?;
    Some(
        type_part
            .trim_start_matches('*')
            .split('[')
            .next()
            .unwrap_or(type_part)
            .to_owned(),
    )
}

fn is_http_handler(func: Node<'_>, source: &str) -> bool {
    let sig = node_text(func, source).lines().next().unwrap_or("");
    sig.contains("http.ResponseWriter")
        || sig.contains("*gin.Context")
        || sig.contains("echo.Context")
}

fn go_callee_leaf(raw: &str) -> String {
    let no_generics = raw.trim().split('[').next().unwrap_or(raw);
    no_generics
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
            "return_statement" | "continue_statement" | "break_statement"
        )
}
