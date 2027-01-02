use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use rusqlite::{Connection, params};

use crate::error::AppError;
use crate::services::index::types_view::{
    MethodDetails, MethodStep, ModuleKeySymbol, ParamDetail, SkeletonStep,
};

pub struct SymbolSourceContext {
    pub doc_comment: Option<String>,
    pub body_excerpt: String,
}

pub fn load_source_context(
    connection: &Connection,
    project_id: i64,
    rel_path: &str,
    language: &str,
    start_line: u32,
    end_line: u32,
) -> SymbolSourceContext {
    let root_path: Result<String, _> = connection.query_row(
        "SELECT root_path FROM projects WHERE id = ?1",
        [project_id],
        |row| row.get(0),
    );
    let Ok(root_str) = root_path else {
        return SymbolSourceContext {
            doc_comment: None,
            body_excerpt: String::new(),
        };
    };
    let full = Path::new(&root_str).join(rel_path);
    let Ok(content) = fs::read_to_string(full) else {
        return SymbolSourceContext {
            doc_comment: None,
            body_excerpt: String::new(),
        };
    };
    let lines: Vec<&str> = content.lines().collect();
    let doc_comment = extract_doc_comment(&lines, start_line, end_line, language);
    let from = (start_line as usize).saturating_sub(1).min(lines.len());
    let to = (end_line as usize).min(lines.len()).min(from + 120);
    let body_excerpt = lines[from..to].join("\n");
    SymbolSourceContext {
        doc_comment,
        body_excerpt,
    }
}

pub fn extract_doc_comment(
    lines: &[&str],
    start_line: u32,
    end_line: u32,
    language: &str,
) -> Option<String> {
    if lines.is_empty() || start_line == 0 {
        return None;
    }
    // Python docstrings live right inside the function/class body.
    if language == "python" {
        if let Some(py_doc) = extract_python_docstring(lines, start_line, end_line) {
            return Some(py_doc);
        }
    }

    let mut idx = (start_line as usize).saturating_sub(1);
    // Walk up past attributes/decorators (e.g., #[tauri::command], @router.get)
    while idx > 0 {
        let prev = lines[idx - 1].trim();
        if prev.starts_with("#[") || prev.starts_with('@') {
            idx -= 1;
        } else {
            break;
        }
    }

    let mut collected: Vec<String> = Vec::new();
    let mut in_block = false;
    while idx > 0 && collected.len() < 8 {
        let raw = lines[idx - 1].trim();
        if raw.is_empty() {
            break;
        }
        if raw.ends_with("*/") {
            in_block = true;
            let cleaned = raw
                .trim_end_matches("*/")
                .trim_start_matches("/**")
                .trim_start_matches("/*")
                .trim_start_matches('*')
                .trim();
            if !cleaned.is_empty() {
                collected.push(cleaned.to_owned());
            }
            if raw.starts_with("/*") {
                break;
            }
            idx -= 1;
            continue;
        }
        if in_block {
            let cleaned = raw
                .trim_start_matches("/**")
                .trim_start_matches("/*")
                .trim_start_matches('*')
                .trim();
            if !cleaned.is_empty() {
                collected.push(cleaned.to_owned());
            }
            if raw.starts_with("/*") {
                break;
            }
            idx -= 1;
            continue;
        }
        if let Some(rest) = raw
            .strip_prefix("///")
            .or_else(|| raw.strip_prefix("//"))
            .or_else(|| raw.strip_prefix('#'))
        {
            let cleaned = rest.trim();
            if !cleaned.is_empty() {
                collected.push(cleaned.to_owned());
            }
            idx -= 1;
            continue;
        }
        break;
    }

    if collected.is_empty() {
        return None;
    }
    collected.reverse();
    let joined = collected.join(" ");
    Some(truncate_clean(&joined, 220))
}

fn extract_python_docstring(lines: &[&str], start_line: u32, end_line: u32) -> Option<String> {
    let from = (start_line as usize).min(lines.len());
    let limit = (end_line as usize).min(lines.len()).min(from + 6);
    for i in from..limit {
        let trimmed = lines[i].trim();
        if trimmed.is_empty() {
            continue;
        }
        for delim in ["\"\"\"", "'''"] {
            if let Some(rest) = trimmed.strip_prefix(delim) {
                if let Some(single) = rest.strip_suffix(delim) {
                    let clean = single.trim();
                    return (!clean.is_empty()).then(|| truncate_clean(clean, 220));
                }
                let mut parts = Vec::new();
                if !rest.trim().is_empty() {
                    parts.push(rest.trim().to_owned());
                }
                for j in (i + 1)..(end_line as usize).min(lines.len()).min(i + 8) {
                    let ln = lines[j].trim();
                    if let Some(before) = ln.strip_suffix(delim) {
                        if !before.trim().is_empty() {
                            parts.push(before.trim().to_owned());
                        }
                        break;
                    }
                    if !ln.is_empty() {
                        parts.push(ln.to_owned());
                    }
                }
                let joined = parts.join(" ");
                return (!joined.is_empty()).then(|| truncate_clean(&joined, 220));
            }
        }
        break;
    }
    None
}

pub fn parse_signature_io(signature: &str, language: &str) -> (Vec<ParamDetail>, Option<String>) {
    let Some(open_idx) = signature.find('(') else {
        return (Vec::new(), None);
    };
    let Some(close_idx) = find_matching_paren(signature, open_idx) else {
        return (Vec::new(), None);
    };

    // Go methods start with receiver `func (r *Repo) Name(params) ret`: advance to second `(`.
    let (param_open, param_close) = if language == "go" {
        let after_first = &signature[close_idx + 1..];
        if let Some(rel_open) = after_first.find('(') {
            let abs_open = close_idx + 1 + rel_open;
            if let Some(abs_close) = find_matching_paren(signature, abs_open) {
                (abs_open, abs_close)
            } else {
                (open_idx, close_idx)
            }
        } else {
            (open_idx, close_idx)
        }
    } else {
        (open_idx, close_idx)
    };

    let raw_params = signature[param_open + 1..param_close].trim();
    let mut params = Vec::new();
    if !raw_params.is_empty() {
        for part in split_top_level_commas(raw_params) {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                continue;
            }
            if matches!(trimmed, "self" | "&self" | "&mut self" | "cls") {
                continue;
            }
            let (name, type_text) = split_param(trimmed, language);
            if !name.is_empty() {
                params.push(ParamDetail { name, type_text });
            }
        }
    }

    let trailing = signature[param_close + 1..].trim();
    let return_type = extract_return_type(trailing, language);
    (params, return_type)
}

pub fn format_param_summary(params: &[ParamDetail]) -> String {
    if params.is_empty() {
        return "()".into();
    }
    let names: Vec<&str> = params.iter().take(4).map(|p| p.name.as_str()).collect();
    if params.len() > 4 {
        format!("({}, +{})", names.join(", "), params.len() - 4)
    } else {
        format!("({})", names.join(", "))
    }
}

#[allow(clippy::too_many_arguments)]
pub fn build_method_details(
    connection: &Connection,
    project_id: i64,
    symbol_id: i64,
    symbol_name: &str,
    symbol_kind: &str,
    signature: &str,
    rel_path: &str,
    language: &str,
    start_line: u32,
    end_line: u32,
    is_exported: bool,
    skeleton: &[SkeletonStep],
    sinks: &[String],
    branch_count: usize,
) -> Result<MethodDetails, AppError> {
    let ctx = load_source_context(
        connection, project_id, rel_path, language, start_line, end_line,
    );
    let (params, return_type) = parse_signature_io(signature, language);
    let line_count = end_line.saturating_sub(start_line) + 1;
    let is_async = signature.contains("async ") || ctx.body_excerpt.contains("await ");
    let is_fallible = return_type
        .as_deref()
        .is_some_and(|r| r.contains("Result") || r.contains("Option") || r.contains("error"))
        || skeleton.iter().any(|s| s.kind == "error-handle")
        || ctx.body_excerpt.contains("throw ")
        || ctx.body_excerpt.contains("raise ")
        || (language == "rust" && ctx.body_excerpt.contains("?;"));
    let guard_count = skeleton.iter().filter(|s| s.kind == "guard").count();

    let referenced_types = find_referenced_types(
        connection,
        project_id,
        symbol_id,
        language,
        signature,
        &ctx.body_excerpt,
    )?;
    let steps = build_narrative_steps(skeleton);
    let summary = synthesize_summary(
        symbol_name,
        symbol_kind,
        is_async,
        line_count,
        guard_count,
        &steps,
        sinks,
    );

    Ok(MethodDetails {
        doc_comment: ctx.doc_comment,
        summary,
        is_async,
        is_fallible,
        is_exported,
        line_count,
        guard_count,
        branch_count,
        params,
        return_type,
        referenced_types,
        steps,
    })
}

fn find_referenced_types(
    connection: &Connection,
    project_id: i64,
    self_id: i64,
    language: &str,
    signature: &str,
    body: &str,
) -> Result<Vec<ModuleKeySymbol>, AppError> {
    let mut words: HashSet<String> = HashSet::new();
    for text in [signature, body] {
        for tok in text.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if tok.len() >= 3 && tok.chars().next().is_some_and(char::is_uppercase) {
                words.insert(tok.to_owned());
            }
        }
    }
    if words.is_empty() {
        return Ok(Vec::new());
    }

    let mut stmt = connection.prepare(
        "SELECT s.id, s.file_id, s.name, s.kind, f.rel_path, s.start_line, f.language
         FROM symbols s JOIN files f ON f.id = s.file_id
         WHERE s.project_id = ?1
           AND s.id != ?2
           AND s.kind IN ('struct', 'interface', 'type', 'enum', 'trait', 'class')
         ORDER BY s.is_exported DESC, s.name ASC",
    )?;
    let lang_family = |l: &str| match l {
        "rust" => "rust",
        "python" => "python",
        "go" => "go",
        _ => "script",
    };
    let wanted_family = lang_family(language);
    let mut by_name: HashMap<String, ModuleKeySymbol> = HashMap::new();
    let rows = stmt.query_map(params![project_id, self_id], |row| {
        Ok((
            ModuleKeySymbol {
                symbol_id: row.get(0)?,
                file_id: row.get(1)?,
                name: row.get(2)?,
                kind: row.get(3)?,
                rel_path: row.get(4)?,
                start_line: row.get::<_, i64>(5)? as u32,
            },
            row.get::<_, String>(6)?,
        ))
    })?;
    for row in rows {
        let (item, sym_lang) = row?;
        if lang_family(&sym_lang) != wanted_family {
            continue;
        }
        if words.contains(&item.name) && !by_name.contains_key(&item.name) {
            by_name.insert(item.name.clone(), item);
            if by_name.len() >= 8 {
                break;
            }
        }
    }
    let mut out: Vec<ModuleKeySymbol> = by_name.into_values().collect();
    out.sort_by(|a, b| {
        let a_in_sig = signature.contains(&a.name);
        let b_in_sig = signature.contains(&b.name);
        b_in_sig.cmp(&a_in_sig).then_with(|| a.name.cmp(&b.name))
    });
    Ok(out)
}

fn build_narrative_steps(skeleton: &[SkeletonStep]) -> Vec<MethodStep> {
    let mut steps: Vec<MethodStep> = Vec::new();
    let mut i = 0usize;

    while i < skeleton.len() && steps.len() < 12 {
        let item = &skeleton[i];
        // Merge adjacent state writes into a single crisp step.
        if item.kind == "state-write" {
            let start_line = item.start_line;
            let mut names = vec![clean_state_name(&item.label)];
            let mut j = i + 1;
            while j < skeleton.len()
                && skeleton[j].kind == "state-write"
                && skeleton[j].start_line <= skeleton[j - 1].start_line + 8
            {
                let n = clean_state_name(&skeleton[j].label);
                if !names.contains(&n) {
                    names.push(n);
                }
                j += 1;
            }
            let summary = if names.len() == 1 {
                format!("Updates {}", names[0])
            } else {
                let head: Vec<&str> = names.iter().take(3).map(String::as_str).collect();
                if names.len() > 3 {
                    format!("Updates {} (+{} more)", head.join(", "), names.len() - 3)
                } else {
                    format!("Updates {}", head.join(", "))
                }
            };
            steps.push(MethodStep {
                kind: "state".into(),
                verb: "State".into(),
                summary,
                line: start_line,
                target_symbol_id: item.target_symbol_id,
                target_path: item.target_path.clone(),
                edge_kind: item.edge_kind.clone(),
            });
            i = j;
            continue;
        }

        let (kind, verb, summary) = match item.kind.as_str() {
            "guard" => (
                "guard",
                "Guard",
                format!(
                    "Exits early {}",
                    item.label.trim_start_matches("if ").trim()
                ),
            ),
            "ipc-invoke" => (
                "ipc",
                "IPC",
                format!(
                    "Calls {} across boundary",
                    item.target_name
                        .as_deref()
                        .unwrap_or(item.label.trim_start_matches("IPC → "))
                ),
            ),
            "call" => (
                "call",
                "Calls",
                item.target_name
                    .clone()
                    .unwrap_or_else(|| item.label.clone()),
            ),
            "sink" => ("io", "I/O", item.label.clone()),
            "error-handle" => ("error", "Error", format!("Handles errors ({})", item.label)),
            "return" => (
                "return",
                "Returns",
                item.label.trim_start_matches("return ").to_owned(),
            ),
            _ => ("call", "Step", item.label.clone()),
        };

        steps.push(MethodStep {
            kind: kind.into(),
            verb: verb.into(),
            summary,
            line: item.start_line,
            target_symbol_id: item.target_symbol_id,
            target_path: item.target_path.clone(),
            edge_kind: item.edge_kind.clone(),
        });
        i += 1;
    }

    steps
}

fn synthesize_summary(
    _name: &str,
    kind: &str,
    is_async: bool,
    line_count: u32,
    guard_count: usize,
    steps: &[MethodStep],
    sinks: &[String],
) -> String {
    let mut lead = String::new();
    if is_async {
        lead.push_str("Async ");
    }
    lead.push_str(match kind {
        "command" => "entry command",
        "component" => "UI component",
        "method" => "method",
        "struct" => "data struct",
        "interface" => "interface",
        "class" => "class",
        "enum" => "enum",
        "trait" => "trait",
        _ => "function",
    });
    let mut parts = vec![format!("{lead} ({line_count} lines)")];
    if guard_count > 0 {
        parts.push(format!(
            "{guard_count} {}",
            if guard_count == 1 { "guard" } else { "guards" }
        ));
    }
    let key_calls: Vec<&str> = steps
        .iter()
        .filter(|s| matches!(s.kind.as_str(), "call" | "ipc"))
        .map(|s| s.summary.as_str())
        .take(3)
        .collect();
    if !key_calls.is_empty() {
        parts.push(format!("delegates to {}", key_calls.join(", ")));
    }
    if !sinks.is_empty() {
        parts.push(format!("touches {}", sinks.join(", ")));
    }
    parts.join(" · ")
}

fn clean_state_name(label: &str) -> String {
    label
        .trim_end_matches("(…)")
        .trim_start_matches("set")
        .trim()
        .to_owned()
}

fn find_matching_paren(s: &str, open_idx: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (offset, ch) in s[open_idx..].char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open_idx + offset);
                }
            }
            _ => {}
        }
    }
    None
}

fn split_top_level_commas(raw: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (idx, ch) in raw.char_indices() {
        match ch {
            '(' | '<' | '[' | '{' => depth += 1,
            ')' | '>' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                out.push(&raw[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }
    if start < raw.len() {
        out.push(&raw[start..]);
    }
    out
}

fn split_param(trimmed: &str, language: &str) -> (String, Option<String>) {
    if language == "go" {
        let mut parts = trimmed.split_whitespace();
        let name = parts.next().unwrap_or("").to_owned();
        let rest: Vec<&str> = parts.collect();
        let ty = (!rest.is_empty()).then(|| rest.join(" "));
        return (name, ty);
    }
    if let Some((left, right)) = trimmed.split_once(':') {
        let name = left
            .trim()
            .trim_start_matches("mut ")
            .trim_end_matches('?')
            .to_owned();
        let ty = right.split('=').next().unwrap_or(right).trim();
        return (name, (!ty.is_empty()).then(|| ty.to_owned()));
    }
    let name = trimmed
        .split('=')
        .next()
        .unwrap_or(trimmed)
        .trim()
        .trim_start_matches('*')
        .to_owned();
    (name, None)
}

fn extract_return_type(trailing: &str, language: &str) -> Option<String> {
    if trailing.is_empty() {
        return None;
    }
    let cleaned = trailing
        .trim_end_matches("=>")
        .trim_end_matches('{')
        .trim_end_matches(':')
        .trim();
    if let Some(after) = cleaned.strip_prefix("->") {
        let r = after.split("where").next().unwrap_or(after).trim();
        return (!r.is_empty()).then(|| truncate_clean(r, 80));
    }
    if let Some(after) = cleaned.strip_prefix(':') {
        let r = after.trim_end_matches("=>").trim();
        return (!r.is_empty()).then(|| truncate_clean(r, 80));
    }
    if language == "go" && !cleaned.is_empty() {
        return Some(truncate_clean(cleaned, 80));
    }
    None
}

fn truncate_clean(text: &str, max_chars: usize) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= max_chars {
        collapsed
    } else {
        let mut s: String = collapsed
            .chars()
            .take(max_chars.saturating_sub(1))
            .collect();
        s.push('…');
        s
    }
}
