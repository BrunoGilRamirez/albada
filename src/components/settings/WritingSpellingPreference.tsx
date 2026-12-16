import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { getWritingSpellingPreference, setWritingSpellingPreference } from "@/lib/api/workspaceApi";
import { listSpellingLanguages } from "@/lib/api/markdownApi";
import type { WritingSpellingPreference as Preference } from "@/lib/types";

function displayLanguage(tag: string, locale: string): string {
  try {
    const displayNames = new Intl.DisplayNames([locale], { type: "language" });
    return `${displayNames.of(tag) ?? tag} (${tag})`;
  } catch {
    return tag;
  }
}

function defaultLanguage(languages: string[], uiLanguage: string): string {
  const exact = languages.find((language) => language.toLowerCase() === uiLanguage.toLowerCase());
  if (exact) return exact;
  const base = uiLanguage.split("-")[0]?.toLowerCase();
  return (
    languages.find((language) => language.split("-")[0]?.toLowerCase() === base) ??
    languages[0] ??
    ""
  );
}

interface WritingSpellingPreferenceProps {
  workspaceId: string | null;
}

export default function WritingSpellingPreference({ workspaceId }: WritingSpellingPreferenceProps) {
  const { t, i18n } = useTranslation();
  const [languages, setLanguages] = useState<string[]>([]);
  const [preference, setPreference] = useState<Preference | null>(null);
  const [enabled, setEnabled] = useState(true);
  const [primary, setPrimary] = useState("");
  const [additional, setAdditional] = useState<string[]>([]);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const load = useCallback(async () => {
    if (!workspaceId) return;
    setLoading(true);
    setError(null);
    try {
      const [available, saved] = await Promise.all([
        listSpellingLanguages(),
        getWritingSpellingPreference(workspaceId),
      ]);
      setLanguages(available);
      const selectedPrimary =
        saved?.primary ?? defaultLanguage(available, i18n.resolvedLanguage ?? i18n.language);
      setPreference(saved);
      setEnabled(saved?.enabled ?? true);
      setPrimary(selectedPrimary);
      setAdditional(saved?.additional ?? []);
    } catch {
      setError(t("settings.writingSpelling.loadFailed"));
    } finally {
      setLoading(false);
    }
  }, [i18n.language, i18n.resolvedLanguage, t, workspaceId]);

  useEffect(() => {
    void load();
  }, [load]);

  const options = useMemo(() => {
    const all = [...languages];
    for (const tag of [primary, ...additional]) {
      if (tag && !all.some((candidate) => candidate.toLowerCase() === tag.toLowerCase()))
        all.push(tag);
    }
    return all;
  }, [additional, languages, primary]);

  const unavailable = [primary, ...additional].some(
    (tag) => tag && !languages.some((installed) => installed === tag),
  );

  const save = async (next: Preference) => {
    if (!workspaceId || saving) return;
    setSaving(true);
    setError(null);
    setNotice(null);
    try {
      const saved = await setWritingSpellingPreference(workspaceId, next);
      setPreference(saved);
      setEnabled(saved.enabled);
      setPrimary(saved.primary);
      setAdditional(saved.additional);
      setNotice(t("settings.writingSpelling.saved"));
    } catch {
      setError(t("settings.writingSpelling.saveFailed"));
      if (preference) {
        setEnabled(preference.enabled);
        setPrimary(preference.primary);
        setAdditional(preference.additional);
      }
    } finally {
      setSaving(false);
    }
  };

  const handleEnabled = (nextEnabled: boolean) => {
    setEnabled(nextEnabled);
    void save({ enabled: nextEnabled, primary, additional });
  };

  const handlePrimary = (nextPrimary: string) => {
    setPrimary(nextPrimary);
    const nextAdditional = additional.filter(
      (tag) => tag.toLowerCase() !== nextPrimary.toLowerCase(),
    );
    setAdditional(nextAdditional);
    void save({ enabled, primary: nextPrimary, additional: nextAdditional });
  };

  const handleAddAdditional = (tag: string) => {
    if (
      saving ||
      additional.length >= 3 ||
      tag.toLowerCase() === primary.toLowerCase() ||
      additional.some((selected) => selected.toLowerCase() === tag.toLowerCase())
    )
      return;
    const nextAdditional = [...additional, tag];
    setAdditional(nextAdditional);
    void save({ enabled, primary, additional: nextAdditional });
  };

  const handleRemoveAdditional = (tag: string) => {
    if (saving) return;
    const nextAdditional = additional.filter(
      (selected) => selected.toLowerCase() !== tag.toLowerCase(),
    );
    setAdditional(nextAdditional);
    void save({ enabled, primary, additional: nextAdditional });
  };

  const availableAdditional = options.filter(
    (tag) =>
      tag.toLowerCase() !== primary.toLowerCase() &&
      !additional.some((selected) => selected.toLowerCase() === tag.toLowerCase()),
  );

  return (
    <section className="flex flex-col gap-3" aria-labelledby="writing-spelling-title">
      <div>
        <h2 id="writing-spelling-title" className="joi-field__label block">
          {t("settings.writingSpelling.title")}
        </h2>
        <p className="joi-text--muted mt-1 text-sm">{t("settings.writingSpelling.help")}</p>
      </div>
      {loading ? <p role="status">{t("settings.writingSpelling.loading")}</p> : null}
      {error ? (
        <div role="alert" className="flex items-center gap-2">
          <span>{error}</span>
          <button
            type="button"
            className="joi-btn joi-btn--secondary joi-btn--sm"
            onClick={() => void load()}
          >
            {t("common.actions.retry")}
          </button>
        </div>
      ) : null}
      {!loading && !error ? (
        <>
          <label className="flex items-center gap-2">
            <input
              type="checkbox"
              checked={enabled}
              disabled={saving || !primary}
              onChange={(event) => handleEnabled(event.target.checked)}
            />
            <span>{t("settings.writingSpelling.enabled")}</span>
          </label>
          <div>
            <label htmlFor="writing-spelling-primary" className="joi-field__label block">
              {t("settings.writingSpelling.primary")}
            </label>
            <select
              id="writing-spelling-primary"
              className="joi-field__input mt-1 w-full max-w-md"
              value={primary}
              disabled={saving || languages.length === 0}
              onChange={(event) => handlePrimary(event.target.value)}
            >
              {options.map((tag) => (
                <option key={tag} value={tag}>
                  {displayLanguage(tag, i18n.resolvedLanguage ?? i18n.language)}
                </option>
              ))}
            </select>
          </div>
          <div>
            <span id="writing-spelling-additional-label" className="joi-field__label block">
              {t("settings.writingSpelling.additional")}
            </span>
            <ul
              aria-labelledby="writing-spelling-additional-label"
              className="mt-2 flex flex-wrap gap-2"
            >
              {additional.map((tag) => (
                <li
                  key={tag}
                  className="joi-border--default flex items-center gap-2 rounded-full border px-3 py-1"
                >
                  <span>{displayLanguage(tag, i18n.resolvedLanguage ?? i18n.language)}</span>
                  <button
                    type="button"
                    className="joi-text--muted rounded-full px-1 font-semibold hover:bg-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 dark:hover:bg-slate-700"
                    aria-label={t("settings.writingSpelling.removeAdditional", { language: tag })}
                    disabled={saving}
                    onClick={() => handleRemoveAdditional(tag)}
                  >
                    ×
                  </button>
                </li>
              ))}
            </ul>
            {additional.length >= 3 ? (
              <p role="status" className="joi-text--muted mt-2 text-sm">
                {t("settings.writingSpelling.additionalLimitWarning")}
              </p>
            ) : null}
            <p className="joi-text--muted mt-2 text-sm">
              {t("settings.writingSpelling.available")}
            </p>
            <ul
              aria-label={t("settings.writingSpelling.available")}
              className="joi-border--default mt-1 max-h-48 max-w-md overflow-y-auto rounded-lg border"
            >
              {availableAdditional.map((tag) => (
                <li key={tag}>
                  <button
                    type="button"
                    className="w-full px-3 py-2 text-left text-sm hover:bg-slate-100 focus:bg-slate-100 focus:outline-none disabled:cursor-not-allowed disabled:opacity-50 dark:hover:bg-slate-700 dark:focus:bg-slate-700"
                    disabled={saving}
                    onClick={() => handleAddAdditional(tag)}
                  >
                    {displayLanguage(tag, i18n.resolvedLanguage ?? i18n.language)}
                  </button>
                </li>
              ))}
              {availableAdditional.length === 0 ? (
                <li className="px-3 py-2 text-sm">{t("settings.writingSpelling.noAvailable")}</li>
              ) : null}
            </ul>
          </div>
          {unavailable ? (
            <p className="joi-text--muted" role="status">
              {t("settings.writingSpelling.unavailable")}
            </p>
          ) : null}
          {!enabled ? (
            <p className="joi-text--muted" role="status">
              {t("settings.writingSpelling.off")}
            </p>
          ) : null}
          {notice ? (
            <p className="joi-text--success" role="status">
              {notice}
            </p>
          ) : null}
        </>
      ) : null}
    </section>
  );
}
