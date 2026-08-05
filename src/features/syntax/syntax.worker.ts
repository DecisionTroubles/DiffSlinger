/// <reference lib="webworker" />

import type { HighlightRequest, HighlightResponse } from "../../domain/syntax";
import { highlightPair } from "./shikiEngine";

self.onmessage = async (event: MessageEvent<HighlightRequest>) => {
  const request = event.data;
  try {
    const highlighted = await highlightPair(request.language, request.oldContent, request.newContent);
    const response: HighlightResponse = {
      id: request.id,
      ...highlighted,
    };
    self.postMessage(response);
  } catch (error) {
    const response: HighlightResponse = {
      id: request.id,
      oldLines: [],
      newLines: [],
      error: error instanceof Error ? error.message : String(error),
    };
    self.postMessage(response);
  }
};
