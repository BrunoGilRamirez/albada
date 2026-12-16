import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { KeyboardEvent } from "react";
import { createPortal } from "react-dom";

export type EditorMenuAction =
  | "cut"
  | "copy"
  | "paste"
  | "selectAll"
  | "bold"
  | "italic"
  | "link"
  | "list"
  | "addWord"
  | { heading: 2 | 3 | 4 | 5 | 6 }
  | { suggestion: string }
  | { primary: string }
  | { additional: string }
  | "disableSpelling";

export interface MarkdownContextMenuLabels {
  aria: string;
  cut: string;
  copy: string;
  paste: string;
  selectAll: string;
  bold: string;
  italic: string;
  link: string;
  list: string;
  heading: string;
  headingLevels: string[];
  boldShortcut: string;
  italicShortcut: string;
  linkShortcut: string;
  clipboardError: string;
  corrections: string;
  addWord: string;
  writingLanguage: string;
  spellingOff: string;
}

interface MarkdownContextMenuProps {
  x: number;
  y: number;
  labels: MarkdownContextMenuLabels;
  hasSelection: boolean;
  spellingWord?: string;
  suggestions?: string[];
  canAddWord: boolean;
  languages: string[];
  primaryLanguage: string;
  additionalLanguages: string[];
  spellingEnabled: boolean;
  onAction: (action: EditorMenuAction) => void;
  onClose: (restoreFocus?: boolean) => void;
}

function MarkdownContextMenu({
  x,
  y,
  labels,
  hasSelection,
  spellingWord,
  suggestions = [],
  canAddWord,
  languages,
  primaryLanguage,
  additionalLanguages,
  spellingEnabled,
  onAction,
  onClose,
}: MarkdownContextMenuProps) {
  const rootRef = useRef<HTMLDivElement | null>(null);
  const headingItemRef = useRef<HTMLButtonElement | null>(null);
  const languageItemRef = useRef<HTMLButtonElement | null>(null);
  const submenuRef = useRef<HTMLDivElement | null>(null);
  const [position, setPosition] = useState({ left: x, top: y });
  const [submenuPosition, setSubmenuPosition] = useState({ left: 8, top: 8 });
  const [submenu, setSubmenu] = useState<"heading" | "language" | null>(null);

  useLayoutEffect(() => {
    const menu = rootRef.current;
    if (!menu) return;

    const reposition = () => {
      const bounds = menu.getBoundingClientRect();
      const left = Math.max(8, Math.min(x, window.innerWidth - bounds.width - 8));
      const top = Math.max(8, Math.min(y, window.innerHeight - bounds.height - 8));
      setPosition((current) =>
        current.left === left && current.top === top ? current : { left, top },
      );
    };

    reposition();
    if (typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(reposition);
    observer.observe(menu);
    return () => observer.disconnect();
  }, [canAddWord, spellingWord, suggestions, x, y]);

  useLayoutEffect(() => {
    rootRef.current?.querySelector<HTMLButtonElement>("[role^='menuitem']:not(:disabled)")?.focus();
  }, [x, y]);

  useLayoutEffect(() => {
    if (!submenu) return;
    const trigger = (submenu === "heading" ? headingItemRef : languageItemRef).current;
    const panel = submenuRef.current;
    if (!trigger || !panel) return;
    const triggerBounds = trigger.getBoundingClientRect();
    const panelBounds = panel.getBoundingClientRect();
    const gap = 4;
    const left =
      triggerBounds.right + panelBounds.width + gap <= window.innerWidth - 8
        ? triggerBounds.right + gap
        : Math.max(8, triggerBounds.left - panelBounds.width - gap);
    setSubmenuPosition({
      left,
      top: Math.max(8, Math.min(triggerBounds.top, window.innerHeight - panelBounds.height - 8)),
    });
  }, [submenu]);

  useEffect(() => {
    const outside = (event: PointerEvent) => {
      if (
        event.target instanceof Node &&
        !rootRef.current?.contains(event.target) &&
        !submenuRef.current?.contains(event.target)
      )
        onClose();
    };
    const close = (event: Event) => {
      if (event.target instanceof Node) {
        if (rootRef.current?.contains(event.target)) {
          setSubmenu(null);
          return;
        }
        if (submenuRef.current?.contains(event.target)) return;
      }
      onClose(false);
    };
    document.addEventListener("pointerdown", outside);
    window.addEventListener("scroll", close, true);
    window.addEventListener("resize", close);
    return () => {
      document.removeEventListener("pointerdown", outside);
      window.removeEventListener("scroll", close, true);
      window.removeEventListener("resize", close);
    };
  }, [onClose]);

  const activeMenu = submenu ? submenuRef.current : rootRef.current;
  const parentItem = submenu === "heading" ? headingItemRef : languageItemRef;
  const moveFocus = (key: string) => {
    if (key === "ArrowLeft" && submenu) {
      setSubmenu(null);
      requestAnimationFrame(() => parentItem.current?.focus());
      return true;
    }
    if (key === "ArrowRight" && !submenu) {
      const target = document.activeElement as HTMLButtonElement | null;
      const nextSubmenu = target?.dataset.submenu;
      if (nextSubmenu !== "heading" && nextSubmenu !== "language") return false;
      setSubmenu(nextSubmenu);
      requestAnimationFrame(() =>
        submenuRef.current
          ?.querySelector<HTMLButtonElement>("[role^='menuitem']:not(:disabled)")
          ?.focus(),
      );
      return true;
    }
    if (!["ArrowDown", "ArrowUp", "Home", "End"].includes(key)) return false;
    const items = Array.from(
      activeMenu?.querySelectorAll<HTMLButtonElement>("[role^='menuitem']:not(:disabled)") ?? [],
    );
    if (!items.length) return true;
    const current = items.indexOf(document.activeElement as HTMLButtonElement);
    const index =
      key === "Home"
        ? 0
        : key === "End"
          ? items.length - 1
          : (current + (key === "ArrowDown" ? 1 : -1) + items.length) % items.length;
    items[index]?.focus();
    return true;
  };

  const handleKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      if (submenu) {
        setSubmenu(null);
        requestAnimationFrame(() => parentItem.current?.focus());
      } else {
        onClose(true);
      }
      return;
    }
    if (event.key === "Tab") {
      onClose(false);
      return;
    }
    if (moveFocus(event.key)) event.preventDefault();
    if (event.key === "Enter" || event.key === " ") {
      const target = event.target as HTMLButtonElement;
      if (target.dataset.submenu === "heading" || target.dataset.submenu === "language") {
        event.preventDefault();
        event.stopPropagation();
        setSubmenu(target.dataset.submenu);
        requestAnimationFrame(() =>
          submenuRef.current
            ?.querySelector<HTMLButtonElement>("[role^='menuitem']:not(:disabled)")
            ?.focus(),
        );
      }
    }
  };

  const run = (action: EditorMenuAction) => {
    onClose(false);
    onAction(action);
  };

  const itemClass =
    "flex w-full items-center justify-between gap-8 rounded px-3 py-1.5 text-left text-sm hover:bg-slate-100 focus:bg-slate-100 focus:outline-none dark:hover:bg-slate-700 dark:focus:bg-slate-700";
  const divider = (
    <div role="separator" className="my-1 border-t border-slate-200 dark:border-slate-700" />
  );

  return createPortal(
    <>
      <div
        ref={rootRef}
        role="menu"
        aria-label={labels.aria}
        onKeyDown={handleKeyDown}
        className="fixed z-[1000] max-h-[calc(100vh-1rem)] max-w-[calc(100vw-1rem)] overflow-y-auto overscroll-contain rounded-md border border-slate-200 bg-white p-1 text-slate-900 shadow-xl dark:border-slate-700 dark:bg-slate-800 dark:text-slate-100"
        style={{
          left: position.left,
          top: position.top,
          minWidth: `${Math.min(224, Math.max(0, window.innerWidth - 16))}px`,
          maxHeight: `${Math.max(0, window.innerHeight - 16)}px`,
          maxWidth: `${Math.max(0, window.innerWidth - 16)}px`,
        }}
      >
        <button
          role="menuitem"
          type="button"
          className={itemClass}
          disabled={!hasSelection}
          onClick={() => run("cut")}
        >
          <span>{labels.cut}</span>
        </button>
        <button
          role="menuitem"
          type="button"
          className={itemClass}
          disabled={!hasSelection}
          onClick={() => run("copy")}
        >
          <span>{labels.copy}</span>
        </button>
        <button role="menuitem" type="button" className={itemClass} onClick={() => run("paste")}>
          <span>{labels.paste}</span>
        </button>
        <button
          role="menuitem"
          type="button"
          className={itemClass}
          onClick={() => run("selectAll")}
        >
          <span>{labels.selectAll}</span>
        </button>
        {divider}
        <button role="menuitem" type="button" className={itemClass} onClick={() => run("bold")}>
          <span>{labels.bold}</span>
          <span className="text-xs text-slate-500">{labels.boldShortcut}</span>
        </button>
        <button role="menuitem" type="button" className={itemClass} onClick={() => run("italic")}>
          <span>{labels.italic}</span>
          <span className="text-xs text-slate-500">{labels.italicShortcut}</span>
        </button>
        <button role="menuitem" type="button" className={itemClass} onClick={() => run("link")}>
          <span>{labels.link}</span>
          <span className="text-xs text-slate-500">{labels.linkShortcut}</span>
        </button>
        <button role="menuitem" type="button" className={itemClass} onClick={() => run("list")}>
          <span>{labels.list}</span>
        </button>
        <button
          ref={headingItemRef}
          role="menuitem"
          type="button"
          className={itemClass}
          aria-haspopup="menu"
          aria-expanded={submenu === "heading"}
          data-submenu="heading"
          onClick={() => {
            setSubmenu((current) => (current === "heading" ? null : "heading"));
            requestAnimationFrame(() =>
              submenuRef.current
                ?.querySelector<HTMLButtonElement>("[role^='menuitem']:not(:disabled)")
                ?.focus(),
            );
          }}
        >
          <span>{labels.heading}</span>
          <span aria-hidden="true">›</span>
        </button>
        {spellingWord ? (
          <>
            {divider}
            <div role="none" className="px-3 py-1 text-xs font-semibold text-slate-500">
              {labels.corrections}
            </div>
            {suggestions.slice(0, 8).map((suggestion) => (
              <button
                key={suggestion}
                role="menuitem"
                type="button"
                className={itemClass}
                onClick={() => run({ suggestion })}
              >
                {suggestion}
              </button>
            ))}
            {canAddWord ? (
              <button
                role="menuitem"
                type="button"
                className={itemClass}
                onClick={() => run("addWord")}
              >
                {labels.addWord}: {spellingWord}
              </button>
            ) : null}
          </>
        ) : null}
        {divider}
        <button
          ref={languageItemRef}
          role="menuitem"
          type="button"
          className={itemClass}
          aria-haspopup="menu"
          aria-expanded={submenu === "language"}
          data-submenu="language"
          onClick={() => {
            setSubmenu((current) => (current === "language" ? null : "language"));
            requestAnimationFrame(() =>
              submenuRef.current
                ?.querySelector<HTMLButtonElement>("[role^='menuitem']:not(:disabled)")
                ?.focus(),
            );
          }}
        >
          <span>{labels.writingLanguage}</span>
          <span aria-hidden="true">›</span>
        </button>
      </div>
      {submenu === "heading" ? (
        <div
          ref={submenuRef}
          role="menu"
          aria-label={labels.heading}
          onKeyDown={handleKeyDown}
          className="fixed z-[1001] max-h-[calc(100vh-1rem)] max-w-[calc(100vw-1rem)] overflow-y-auto rounded-md border border-slate-200 bg-white p-1 shadow-xl dark:border-slate-700 dark:bg-slate-800"
          style={{
            left: submenuPosition.left,
            top: submenuPosition.top,
            minWidth: `${Math.min(192, Math.max(0, window.innerWidth - 16))}px`,
            maxHeight: `${Math.max(0, window.innerHeight - 16)}px`,
            maxWidth: `${Math.max(0, window.innerWidth - 16)}px`,
          }}
        >
          {labels.headingLevels.map((level, index) => (
            <button
              key={level}
              role="menuitem"
              type="button"
              className={itemClass}
              onClick={() => run({ heading: (index + 2) as 2 | 3 | 4 | 5 | 6 })}
            >
              {level}
            </button>
          ))}
        </div>
      ) : null}
      {submenu === "language" ? (
        <div
          ref={submenuRef}
          role="menu"
          aria-label={labels.writingLanguage}
          onKeyDown={handleKeyDown}
          className="fixed z-[1001] max-h-[calc(100vh-1rem)] max-w-[calc(100vw-1rem)] overflow-y-auto overscroll-contain rounded-md border border-slate-200 bg-white p-1 shadow-xl dark:border-slate-700 dark:bg-slate-800"
          style={{
            left: submenuPosition.left,
            top: submenuPosition.top,
            minWidth: `${Math.min(224, Math.max(0, window.innerWidth - 16))}px`,
            maxHeight: `${Math.max(0, window.innerHeight - 16)}px`,
            maxWidth: `${Math.max(0, window.innerWidth - 16)}px`,
          }}
        >
          <button
            role="menuitemradio"
            aria-checked={!spellingEnabled}
            type="button"
            className={itemClass}
            onClick={() => run("disableSpelling")}
          >
            {labels.spellingOff}
          </button>
          {languages.map((language) => (
            <button
              key={language}
              role="menuitemradio"
              aria-checked={spellingEnabled && primaryLanguage === language}
              type="button"
              className={itemClass}
              onClick={() => run({ primary: language })}
            >
              {language}
            </button>
          ))}
          {spellingEnabled
            ? languages
                .filter((language) => language !== primaryLanguage)
                .map((language) => (
                  <button
                    key={`additional:${language}`}
                    role="menuitemcheckbox"
                    aria-checked={additionalLanguages.includes(language)}
                    type="button"
                    className={itemClass}
                    onClick={() => run({ additional: language })}
                  >
                    {language}
                  </button>
                ))
            : null}
        </div>
      ) : null}
    </>,
    document.body,
  );
}

export default MarkdownContextMenu;
