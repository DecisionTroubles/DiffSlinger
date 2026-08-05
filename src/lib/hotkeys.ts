export function eventMatchesHotkey(event: KeyboardEvent, hotkey: string): boolean {
  const parts = hotkey.toLowerCase().split("+");
  const key = parts.at(-1);
  const wantsMod = parts.includes("mod");

  return (
    event.key.toLowerCase() === key &&
    (!wantsMod || event.ctrlKey || event.metaKey) &&
    event.shiftKey === parts.includes("shift") &&
    event.altKey === parts.includes("alt")
  );
}

