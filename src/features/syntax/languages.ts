const extensions: Record<string, string> = {
  ts: "typescript",
  tsx: "tsx",
  js: "javascript",
  jsx: "jsx",
  rs: "rust",
  toml: "toml",
  json: "json",
  jsonc: "jsonc",
  md: "markdown",
  yaml: "yaml",
  yml: "yaml",
  py: "python",
  go: "go",
  sh: "shellscript",
  bash: "shellscript",
  css: "css",
  html: "html",
  htm: "html",
  sql: "sql",
  c: "c",
  h: "c",
  cc: "cpp",
  cpp: "cpp",
  hpp: "cpp",
  cs: "csharp",
  java: "java",
  kt: "kotlin",
  swift: "swift",
  php: "php",
  rb: "ruby",
  vue: "vue",
  svelte: "svelte",
  lua: "lua",
  xml: "xml",
};

const filenames: Record<string, string> = {
  "cargo.lock": "toml",
  dockerfile: "dockerfile",
  makefile: "makefile",
};

export function languageForPath(path: string): string | null {
  const name = path.replaceAll("\\", "/").split("/").at(-1)?.toLowerCase() ?? "";
  if (filenames[name]) return filenames[name];
  const extension = name.includes(".") ? name.split(".").at(-1) ?? "" : "";
  return extensions[extension] ?? null;
}

