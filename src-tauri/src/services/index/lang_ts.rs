use tree_sitter::{Node, Parser};

use crate::error::AppError;
use crate::services::index::parser::{
    end_line, hash_slice, node_text, signature_before_body, single_line_label, start_line,
    unquote_string,
};
use crate::services::index::types::{
    Language, ParsedFile, ParsedImport, ParsedPiece, ParsedSymbol, PieceKind, SymbolKind,
};

pub fn parse(language: Language, source: &str) -> Result<ParsedFile, AppError> {
    let mut parser = Parser::new();
    let ts_lang = match language {
        Language::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
        Language::TypeScript | Language::JavaScript => {
            tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
        }
        Language::Rust | Language::Python | Language::Go => {
            return Err(AppError::Index(
                "non-JS/TS source routed to typescript parser".into(),
            ));
        }
    };
    parser
        .set_language(&ts_lang)
        .map_err(|error| AppError::Index(format!("failed to load TS parser: {error}")))?;
    let tree = parser
        .parse(source, None)
        .ok_or_else(|| AppError::Index("tree-sitter failed to parse TS source".into()))?;
    let mut state = TsExtractor {
        source,
        is_tsx: language == Language::Tsx,
        file: ParsedFile {
            symbols: Vec::new(),
            pieces: Vec::new(),
            imports: Vec::new(),
            implements: Vec::new(),
        },
    };
    state.walk_top(tree.root_node(), false, None, None);
    Ok(state.file)
}

struct TsExtractor<'a> {
    source: &'a str,
    is_tsx: bool,
    file: ParsedFile,
}

impl<'a> TsExtractor<'a> {
    fn next_id(&self) -> usize {
        self.file.symbols.len()
    }

    fn walk_top(
        &mut self,
        container: Node<'_>,
        exported: bool,
        parent: Option<usize>,
        scope_prefix: Option<&str>,
    ) {
        let mut cursor = container.walk();
        for node in container.named_children(&mut cursor) {
            match node.kind() {
                "export_statement" => {
                    if let Some(source_node) = node.child_by_field_name("source") {
                        self.extract_reexport(node, source_node);
                    } else if let Some(decl) = node.child_by_field_name("declaration") {
                        self.visit_decl(decl, true, parent, scope_prefix);
                    } else {
                        self.walk_top(node, true, parent, scope_prefix);
                    }
                }
                "import_statement" => self.extract_import(node),
                _ => self.visit_decl(node, exported, parent, scope_prefix),
            }
        }
    }

    fn visit_decl(
        &mut self,
        node: Node<'_>,
        exported: bool,
        parent: Option<usize>,
        scope_prefix: Option<&str>,
    ) {
        match node.kind() {
            "function_declaration" | "generator_function_declaration" => {
                let Some(name_node) = node.child_by_field_name("name") else {
                    return;
                };
                let name = node_text(name_node, self.source).to_owned();
                let body = node.child_by_field_name("body");
                let kind = if self.is_tsx && is_component_name(&name) {
                    SymbolKind::Component
                } else {
                    SymbolKind::Function
                };
                let id = self.push_symbol(node, body, parent, scope_prefix, kind, name, exported);
                if let Some(body) = body {
                    self.extract_body(body, id);
                }
            }
            "class_declaration" => {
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
                    SymbolKind::Class,
                    name,
                    exported,
                );
                if let Some(body) = body {
                    self.walk_top(body, false, Some(id), Some(&qualified));
                }
            }
            "method_definition" => {
                let Some(name_node) = node.child_by_field_name("name") else {
                    return;
                };
                let name = node_text(name_node, self.source).to_owned();
                let body = node.child_by_field_name("body");
                let id = self.push_symbol(
                    node,
                    body,
                    parent,
                    scope_prefix,
                    SymbolKind::Method,
                    name,
                    false,
                );
                if let Some(body) = body {
                    self.extract_body(body, id);
                }
            }
            "interface_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let body = node.child_by_field_name("body");
                    self.push_symbol(
                        node,
                        body,
                        parent,
                        scope_prefix,
                        SymbolKind::Interface,
                        node_text(name_node, self.source).to_owned(),
                        exported,
                    );
                }
            }
            "type_alias_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    self.push_symbol(
                        node,
                        None,
                        parent,
                        scope_prefix,
                        SymbolKind::Type,
                        node_text(name_node, self.source).to_owned(),
                        exported,
                    );
                }
            }
            "enum_declaration" => {
                if let Some(name_node) = node.child_by_field_name("name") {
                    let body = node.child_by_field_name("body");
                    self.push_symbol(
                        node,
                        body,
                        parent,
                        scope_prefix,
                        SymbolKind::Enum,
                        node_text(name_node, self.source).to_owned(),
                        exported,
                    );
                }
            }
            "lexical_declaration" | "variable_declaration" => {
                let mut cursor = node.walk();
                for child in node.named_children(&mut cursor) {
                    if child.kind() != "variable_declarator" {
                        continue;
                    }
                    let Some(name_node) = child.child_by_field_name("name") else {
                        continue;
                    };
                    if name_node.kind() != "identifier" {
                        continue;
                    }
                    let name = node_text(name_node, self.source).to_owned();
                    let value = child.child_by_field_name("value");
                    let fn_node = value
                        .filter(|v| matches!(v.kind(), "arrow_function" | "function_expression"));
                    if let Some(fn_expr) = fn_node {
                        let body = fn_expr.child_by_field_name("body");
                        let kind = if self.is_tsx && is_component_name(&name) {
                            SymbolKind::Component
                        } else {
                            SymbolKind::Function
                        };
                        let id = self.push_symbol(
                            child,
                            body,
                            parent,
                            scope_prefix,
                            kind,
                            name,
                            exported,
                        );
                        if let Some(body) = body {
                            self.extract_body(body, id);
                        }
                    } else if exported {
                        self.push_symbol(
                            child,
                            None,
                            parent,
                            scope_prefix,
                            SymbolKind::Const,
                            name,
                            true,
                        );
                    }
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

    fn extract_import(&mut self, node: Node<'_>) {
        let Some(source_node) = node.child_by_field_name("source") else {
            return;
        };
        let raw_source = unquote_string(node_text(source_node, self.source));
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            if child.kind() != "import_clause" {
                continue;
            }
            let mut inner = child.walk();
            for clause in child.named_children(&mut inner) {
                match clause.kind() {
                    "identifier" => {
                        let name = node_text(clause, self.source).to_owned();
                        self.push_import(&raw_source, name, "default".into(), node);
                    }
                    "namespace_import" => {
                        if let Some(ident) = last_identifier(clause) {
                            let name = node_text(ident, self.source).to_owned();
                            self.push_import(&raw_source, name, "*".into(), node);
                        }
                    }
                    "named_imports" => self.extract_specifiers(clause, &raw_source, node),
                    _ => {}
                }
            }
        }
    }

    fn extract_reexport(&mut self, node: Node<'_>, source_node: Node<'_>) {
        let raw_source = unquote_string(node_text(source_node, self.source));
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            if child.kind() == "export_clause" {
                self.extract_specifiers(child, &raw_source, node);
            }
        }
    }

    fn extract_specifiers(&mut self, clause: Node<'_>, raw_source: &str, import_node: Node<'_>) {
        let mut cursor = clause.walk();
        for spec in clause.named_children(&mut cursor) {
            if matches!(spec.kind(), "import_specifier" | "export_specifier") {
                let imported = spec
                    .child_by_field_name("name")
                    .map(|n| node_text(n, self.source).to_owned())
                    .unwrap_or_default();
                let local = spec
                    .child_by_field_name("alias")
                    .map(|n| node_text(n, self.source).to_owned())
                    .unwrap_or_else(|| imported.clone());
                if !local.is_empty() {
                    self.push_import(raw_source, local, imported, import_node);
                }
            }
        }
    }

    fn push_import(&mut self, raw: &str, local: String, imported: String, node: Node<'_>) {
        self.file.imports.push(ParsedImport {
            raw_source: raw.to_owned(),
            local_name: local,
            imported_name: imported,
            start_byte: node.start_byte(),
            start_line: start_line(node),
        });
    }

    fn extract_body(&mut self, node: Node<'_>, owner: usize) {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            match child.kind() {
                "function_declaration" | "class_declaration" => continue,
                "await_expression" => {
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
                "switch_statement" | "ternary_expression" => {
                    self.push_piece(owner, PieceKind::Branch, child, None);
                    self.extract_body(child, owner);
                }
                "return_statement" => {
                    self.push_piece(owner, PieceKind::Return, child, None);
                    self.extract_body(child, owner);
                }
                "try_statement" | "catch_clause" => {
                    self.push_piece(owner, PieceKind::ErrorHandle, child, None);
                    self.extract_body(child, owner);
                }
                "call_expression" => {
                    self.extract_call(owner, child);
                    self.extract_body(child, owner);
                }
                _ => self.extract_body(child, owner),
            }
        }
    }

    fn extract_call(&mut self, owner: usize, node: Node<'_>) {
        let Some(func) = node.child_by_field_name("function") else {
            return;
        };
        let raw_callee = node_text(func, self.source);
        let target = callee_leaf(raw_callee);
        if target.is_empty() {
            return;
        }
        if target == "invoke" {
            if let Some(cmd) = first_string_arg(node, self.source) {
                self.push_piece(owner, PieceKind::IpcInvoke, node, Some(cmd));
                return;
            }
        }
        let kind = if is_state_setter(&target) {
            PieceKind::StateWrite
        } else {
            PieceKind::Call
        };
        self.push_piece(owner, kind, node, Some(target));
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

fn is_component_name(name: &str) -> bool {
    name.chars().next().is_some_and(char::is_uppercase)
}

fn is_state_setter(name: &str) -> bool {
    let mut chars = name.strip_prefix("set").unwrap_or("").chars();
    chars.next().is_some_and(char::is_uppercase)
}

fn callee_leaf(raw: &str) -> String {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix("await ")
        .map(str::trim)
        .unwrap_or(trimmed);
    let without_generics = stripped.split('<').next().unwrap_or(stripped);
    without_generics
        .rsplit('.')
        .next()
        .unwrap_or(without_generics)
        .trim_end_matches('?')
        .to_owned()
}

fn first_string_arg(call: Node<'_>, source: &str) -> Option<String> {
    let args = call.child_by_field_name("arguments")?;
    let mut cursor = args.walk();
    let first = args.named_children(&mut cursor).next()?;
    if matches!(first.kind(), "string" | "template_string") {
        let value = unquote_string(node_text(first, source));
        if !value.is_empty() && !value.contains("${") {
            return Some(value);
        }
    }
    None
}

fn is_early_exit(consequence: Node<'_>) -> bool {
    let kind = consequence.kind();
    if matches!(
        kind,
        "return_statement" | "throw_statement" | "continue_statement" | "break_statement"
    ) {
        return true;
    }
    if kind == "statement_block" {
        let mut cursor = consequence.walk();
        let stmts: Vec<_> = consequence.named_children(&mut cursor).collect();
        return stmts.len() == 1 && is_early_exit(stmts[0]);
    }
    false
}

fn last_identifier(node: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|child| child.kind() == "identifier")
        .last()
}
