import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { getStartupState, setStartupEnabled } from "@/lib/api/startupApi";
import type { StartupState } from "@/lib/api/startupApi";

type StartupError = "loadFailed" | "saveFailed";

export default function StartupPreference() {
  const { t } = useTranslation();
  const [state, setState] = useState<StartupState | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<StartupError | null>(null);
  const revision = useRef(0);
  const inFlight = useRef(false);

  const refresh = useCallback(async (clearError = true) => {
    const requestRevision = ++revision.current;
    setLoading(true);
    if (clearError) setError(null);
    try {
      const next = await getStartupState();
      if (requestRevision === revision.current) setState(next);
    } catch {
      if (requestRevision === revision.current && clearError) setError("loadFailed");
    } finally {
      if (requestRevision === revision.current) setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
    const handleFocus = () => {
      if (!inFlight.current) void refresh();
    };
    window.addEventListener("focus", handleFocus);
    return () => {
      revision.current += 1;
      window.removeEventListener("focus", handleFocus);
    };
  }, [refresh]);

  const handleChange = async (enabled: boolean) => {
    if (inFlight.current || loading || state === "unsupported") return;
    inFlight.current = true;
    revision.current += 1; // Invalidate any older in-flight status read.
    setLoading(false);
    setSaving(true);
    setError(null);
    try {
      setState(await setStartupEnabled(enabled));
    } catch {
      setError("saveFailed");
      // The mutation may have succeeded before its response was lost. Refresh
      // the actual registration while retaining the localized save failure.
      await refresh(false);
    } finally {
      inFlight.current = false;
      setSaving(false);
    }
  };

  const busy = loading || saving;
  const unsupported = state === "unsupported";
  const helpId = "startup-preference-help";
  const errorId = "startup-preference-error";

  return (
    <section className="joi-field" aria-labelledby="startup-preference-label">
      <label
        id="startup-preference-label"
        htmlFor="startup-preference"
        className="joi-field__label block"
      >
        {t("settings.startup.label")}
      </label>
      <p id={helpId} className="joi-text--muted mt-1 text-sm">
        {t("settings.startup.help")}
      </p>
      {loading ? (
        <p role="status" className="joi-text--muted mt-2 text-sm">
          {t("settings.startup.loading")}
        </p>
      ) : null}
      {saving ? (
        <p role="status" className="joi-text--muted mt-2 text-sm">
          {t("settings.startup.saving")}
        </p>
      ) : null}
      {unsupported ? (
        <p role="status" className="joi-text--muted mt-2 text-sm">
          {t("settings.startup.unsupported")}
        </p>
      ) : null}
      {error ? (
        <div id={errorId} className="mt-2">
          <p role="alert" className="joi-text--danger text-sm">
            {t(`settings.startup.${error}`)}
          </p>
          <button
            type="button"
            className="joi-btn joi-btn--secondary mt-2"
            onClick={() => void refresh()}
          >
            {t("common.actions.retry")}
          </button>
        </div>
      ) : null}
      <div className="mt-2 flex items-center gap-2">
        <input
          id="startup-preference"
          type="checkbox"
          checked={state === "enabled"}
          disabled={busy || unsupported || state === null || error === "loadFailed"}
          aria-describedby={[helpId, error ? errorId : null].filter(Boolean).join(" ")}
          onChange={(event) => void handleChange(event.currentTarget.checked)}
          className="joi-checkbox h-4 w-4"
        />
      </div>
    </section>
  );
}
