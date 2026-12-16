import { z } from "zod";
import { invoke } from "@/lib/tauri";

const languageListSchema = z.array(z.string().min(1).max(35));
const spellingRangesSchema = z.array(
  z
    .object({ start: z.number().int().nonnegative(), end: z.number().int().positive() })
    .refine(({ start, end }) => end > start),
);
const spellingSuggestionsSchema = z.array(z.string()).max(8);

export async function listSpellingLanguages(): Promise<string[]> {
  return languageListSchema.parse(await invoke<unknown>("list_spelling_languages"));
}

export function addWordToNativeDictionary(word: string, language: string): Promise<void> {
  return invoke<void>("add_word_to_native_dictionary", { word, language });
}

export async function checkMarkdownSpelling(
  text: string,
  languages: string[],
): Promise<Array<{ start: number; end: number }>> {
  const ranges = spellingRangesSchema.parse(
    await invoke<unknown>("check_markdown_spelling", { text, languages }),
  );
  if (ranges.some(({ end }) => end > text.length)) {
    throw new Error("Invalid spelling range response.");
  }
  return ranges;
}

export async function suggestSpellings(word: string, language: string): Promise<string[]> {
  return spellingSuggestionsSchema.parse(
    await invoke<unknown>("suggest_spellings", { word, language }),
  );
}
