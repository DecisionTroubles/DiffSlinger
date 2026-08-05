# Coding style

## Module boundaries

- One component, service, or state concern per file.
- Prefer files below 200 lines. Split files before 300 lines unless data is generated.
- Pages compose features; pages do not contain Git, persistence, or parsing logic.
- Shared types live beside their owning feature, not in a global dumping ground.
- Pure transforms belong in `lib` and require unit tests.

## TypeScript and Solid

- Use strict TypeScript. Do not introduce `any`.
- Prefer signals and derived memos over broad mutable stores.
- Pass IDs across components; derive large objects from feature state.
- Effects perform integration only, never basic state derivation.
- Interactive icons require labels and tooltips.
- Keyboard behavior must also have a pointer-accessible path.

## Rust

- Commands validate input then delegate to services.
- Services return typed errors; no `unwrap()` in runtime paths.
- Run Git with argument arrays, never shell-built command strings.
- Keep filesystem/process work outside Tauri setup code.
- Blocking commands run outside the UI thread.

## CSS

- Use tokens from `styles/tokens.css`.
- No shadows, gradients, glass, or decorative motion.
- Prefer layout classes over inline styles.
- Color cannot be the only status signal.

