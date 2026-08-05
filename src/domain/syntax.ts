export interface SyntaxToken {
  content: string;
  color?: string;
  fontStyle?: number;
}

export type SyntaxLines = SyntaxToken[][];

export interface HighlightRequest {
  id: number;
  language: string;
  oldContent: string;
  newContent: string;
}

export interface HighlightResponse {
  id: number;
  oldLines: SyntaxLines;
  newLines: SyntaxLines;
  error?: string;
}

