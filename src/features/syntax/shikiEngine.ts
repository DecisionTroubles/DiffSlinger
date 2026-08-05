import { createHighlighterCore } from "shiki/core";
import { createJavaScriptRegexEngine } from "shiki/engine/javascript";
import type { SyntaxLines } from "../../domain/syntax";

const highlighterPromise = createHighlighterCore({
  themes: [import("@shikijs/themes/github-dark-default")],
  langs: [],
  engine: createJavaScriptRegexEngine(),
});

const loadedLanguages = new Set<string>();

export async function highlightPair(language: string, oldContent: string, newContent: string) {
  const highlighter = await highlighterPromise;
  if (!loadedLanguages.has(language)) {
    await highlighter.loadLanguage(await loadLanguage(language));
    loadedLanguages.add(language);
  }
  return {
    oldLines: tokenize(highlighter.codeToTokens(oldContent, { lang: language, theme: "github-dark-default" }).tokens),
    newLines: tokenize(highlighter.codeToTokens(newContent, { lang: language, theme: "github-dark-default" }).tokens),
  };
}

function tokenize(lines: Array<Array<{ content: string; color?: string; fontStyle?: number }>>): SyntaxLines {
  return lines.map((line) => line.map(({ content, color, fontStyle }) => ({ content, color, fontStyle })));
}

async function loadLanguage(language: string) {
  switch (language) {
    case "typescript": return (await import("@shikijs/langs/typescript")).default;
    case "tsx": return (await import("@shikijs/langs/tsx")).default;
    case "javascript": return (await import("@shikijs/langs/javascript")).default;
    case "jsx": return (await import("@shikijs/langs/jsx")).default;
    case "rust": return (await import("@shikijs/langs/rust")).default;
    case "toml": return (await import("@shikijs/langs/toml")).default;
    case "json": return (await import("@shikijs/langs/json")).default;
    case "jsonc": return (await import("@shikijs/langs/jsonc")).default;
    case "markdown": return (await import("@shikijs/langs/markdown")).default;
    case "yaml": return (await import("@shikijs/langs/yaml")).default;
    case "python": return (await import("@shikijs/langs/python")).default;
    case "go": return (await import("@shikijs/langs/go")).default;
    case "shellscript": return (await import("@shikijs/langs/shellscript")).default;
    case "css": return (await import("@shikijs/langs/css")).default;
    case "html": return (await import("@shikijs/langs/html")).default;
    case "sql": return (await import("@shikijs/langs/sql")).default;
    case "c": return (await import("@shikijs/langs/c")).default;
    case "cpp": return (await import("@shikijs/langs/cpp")).default;
    case "csharp": return (await import("@shikijs/langs/csharp")).default;
    case "java": return (await import("@shikijs/langs/java")).default;
    case "kotlin": return (await import("@shikijs/langs/kotlin")).default;
    case "swift": return (await import("@shikijs/langs/swift")).default;
    case "php": return (await import("@shikijs/langs/php")).default;
    case "ruby": return (await import("@shikijs/langs/ruby")).default;
    case "vue": return (await import("@shikijs/langs/vue")).default;
    case "svelte": return (await import("@shikijs/langs/svelte")).default;
    case "lua": return (await import("@shikijs/langs/lua")).default;
    case "xml": return (await import("@shikijs/langs/xml")).default;
    case "dockerfile": return (await import("@shikijs/langs/dockerfile")).default;
    case "makefile": return (await import("@shikijs/langs/makefile")).default;
    default: throw new Error(`Unsupported syntax language: ${language}`);
  }
}
