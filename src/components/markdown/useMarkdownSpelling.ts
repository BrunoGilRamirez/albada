import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { isTauri } from "@tauri-apps/api/core";
import {
  addWordToNativeDictionary,
  checkMarkdownSpelling,
  listSpellingLanguages,
  suggestSpellings,
} from "@/lib/api/markdownApi";
import { dedupeInFlight } from "@/lib/tauri";
import { ensureDefaultWorkspace, getWritingSpellingPreference } from "@/lib/api/workspaceApi";

export interface DraftSpellingPreference {
  enabled: boolean;
  primary: string;
  additional: string[];
}

export interface SpellingFinding {
  start: number;
  end: number;
  word: string;
}

type SpellingState = "loading" | "ready" | "unavailable" | "error";

function preferredLanguage(languages: string[], uiLanguage: string): string {
  return (
    languages.find((language) => language.toLowerCase() === uiLanguage.toLowerCase()) ??
    languages.find(
      (language) =>
        language.split("-")[0]?.toLowerCase() === uiLanguage.split("-")[0]?.toLowerCase(),
    ) ??
    languages[0] ??
    ""
  );
}

export function useMarkdownSpelling(value: string) {
  const { i18n } = useTranslation();
  const [languages, setLanguages] = useState<string[]>([]);
  const [preference, setPreference] = useState<DraftSpellingPreference>({
    enabled: true,
    primary: "",
    additional: [],
  });
  const [state, setState] = useState<SpellingState>("loading");
  const [findings, setFindings] = useState<SpellingFinding[]>([]);
  const [isComposing, setIsComposing] = useState(false);
  const [checkNonce, setCheckNonce] = useState(0);
  const revision = useRef(0);
  const signature = useRef("");
  const pending = useRef(false);
  const queued = useRef<{ value: string; languages: string[]; revision: number } | null>(null);
  const mounted = useRef(true);

  useEffect(() => {
    mounted.current = true;
    void (async () => {
      try {
        if (!isTauri()) {
          setState("unavailable");
          return;
        }
        const available = await dedupeInFlight(
          "markdown-spelling-languages",
          listSpellingLanguages,
        );
        const workspace = await ensureDefaultWorkspace();
        const saved = await dedupeInFlight(`writing-spelling-preference:${workspace.id}`, () =>
          getWritingSpellingPreference(workspace.id),
        );
        if (!mounted.current) return;
        setLanguages(available);
        setPreference({
          enabled: saved?.enabled ?? true,
          primary:
            saved?.primary ?? preferredLanguage(available, i18n.resolvedLanguage ?? i18n.language),
          additional: saved?.additional ?? [],
        });
        setState(available.length ? "ready" : "unavailable");
      } catch {
        if (mounted.current) setState("error");
      }
    })();
    return () => {
      mounted.current = false;
      revision.current += 1;
    };
  }, [i18n.language, i18n.resolvedLanguage]);

  const setDraftPreference = useCallback((next: DraftSpellingPreference) => {
    setPreference({
      enabled: next.enabled,
      primary: next.primary,
      additional: next.additional.slice(0, 3).filter((tag) => tag !== next.primary),
    });
  }, []);

  const getSuggestions = useCallback(
    (word: string) => {
      if (!preference.primary) return Promise.resolve([] as string[]);
      return suggestSpellings(word, preference.primary);
    },
    [preference.primary],
  );

  const addWord = useCallback(
    (word: string) => {
      if (!preference.primary)
        return Promise.reject(new Error("No primary dictionary is selected."));
      return addWordToNativeDictionary(word, preference.primary);
    },
    [preference.primary],
  );

  const startComposition = useCallback(() => setIsComposing(true), []);
  const endComposition = useCallback(() => setIsComposing(false), []);
  const recheck = useCallback(() => setCheckNonce((nonce) => nonce + 1), []);

  const activeLanguages = preference.enabled
    ? [preference.primary, ...preference.additional].filter((tag) => languages.includes(tag))
    : [];
  const currentSignature = `${value}\u0000${preference.enabled}\u0000${activeLanguages.join("\u0001")}`;
  if (signature.current !== currentSignature) {
    signature.current = currentSignature;
    revision.current += 1;
  }

  useEffect(() => {
    const currentRevision = revision.current;
    setFindings([]);
    if (
      !preference.enabled ||
      isComposing ||
      !preference.primary ||
      !activeLanguages.length ||
      value.length > 262_144
    ) {
      queued.current = null;
      return;
    }

    const request = async (input: { value: string; languages: string[]; revision: number }) => {
      if (pending.current) {
        queued.current = input;
        return;
      }
      pending.current = true;
      try {
        const ranges = await checkMarkdownSpelling(input.value, input.languages);
        if (mounted.current && input.revision === revision.current) {
          setFindings(
            ranges.map(({ start, end }) => ({
              start,
              end,
              word: input.value.slice(start, end),
            })),
          );
        }
      } catch {
        if (mounted.current && input.revision === revision.current) setState("unavailable");
      } finally {
        pending.current = false;
        const next = queued.current;
        queued.current = null;
        if (next && next.revision === revision.current && mounted.current) void request(next);
      }
    };

    const timer = window.setTimeout(() => {
      void request({ value, languages: activeLanguages, revision: currentRevision });
    }, 300);
    return () => window.clearTimeout(timer);
  }, [
    activeLanguages.join("\u0001"),
    checkNonce,
    isComposing,
    preference.enabled,
    preference.primary,
    value,
  ]);

  return {
    languages,
    uiLanguage: i18n.resolvedLanguage ?? i18n.language,
    preference,
    setDraftPreference,
    findings,
    state,
    getSuggestions,
    addWord,
    startComposition,
    endComposition,
    recheck,
  };
}
