import type React from "react";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { LANGS, checkText, detectLang, t, type Lang, type UiKey } from "./i18n";
import { SAMPLES } from "./samples";
import { formatDate, formatDoc, formatKey, formatMoney } from "./format";
import type { Check, Report } from "./types";

const MAX_BYTES = 5 * 1024 * 1024;
const GROUPS = ["xml", "key", "issuer", "recipient", "items", "totals", "payment"] as const;

type Status =
  | { kind: "idle" }
  | { kind: "busy"; file: string }
  | { kind: "done"; file: string; report: Report }
  | { kind: "error"; file?: string; message: UiKey };

export default function App() {
  const [lang, setLang] = useState<Lang>(detectLang);
  const [status, setStatus] = useState<Status>({ kind: "idle" });
  const [showOk, setShowOk] = useState(false);
  const [dragging, setDragging] = useState(false);
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
    localStorage.setItem("nfe-lens.lang", lang);
  }, [lang]);

  const check = useCallback(async (file: string, xml: string) => {
    if (!isTauri()) {
      setStatus({ kind: "error", file, message: "not_tauri" });
      return;
    }
    setStatus({ kind: "busy", file });
    try {
      const report = await invoke<Report>("validate_xml", { xml });
      setStatus({ kind: "done", file, report });
    } catch {
      setStatus({ kind: "error", file, message: "read_error" });
    }
  }, []);

  const openFile = useCallback(
    async (file: File | undefined) => {
      if (!file) return;
      if (file.size > MAX_BYTES) {
        setStatus({ kind: "error", file: file.name, message: "too_big" });
        return;
      }
      try {
        await check(file.name, await file.text());
      } catch {
        setStatus({ kind: "error", file: file.name, message: "read_error" });
      }
    },
    [check],
  );

  return (
    <div className="app">
      <header className="top">
        <div className="brand">
          <img src="/favicon.svg" alt="" width={36} height={36} />
          <div>
            <h1>NF-e Lens</h1>
            <p>{t(lang, "tagline")}</p>
          </div>
        </div>
        <label className="lang">
          <span>{t(lang, "language")}</span>
          <select value={lang} onChange={(e) => setLang(e.target.value as Lang)}>
            {LANGS.map((l) => (
              <option key={l.id} value={l.id}>
                {l.label}
              </option>
            ))}
          </select>
        </label>
      </header>

      <section
        className={`drop${dragging ? " dragging" : ""}`}
        onDragOver={(e) => {
          e.preventDefault();
          setDragging(true);
        }}
        onDragLeave={() => setDragging(false)}
        onDrop={(e) => {
          e.preventDefault();
          setDragging(false);
          void openFile(e.dataTransfer.files[0]);
        }}
      >
        <button className="primary" onClick={() => input.current?.click()}>
          {t(lang, "open")}
        </button>
        <span className="hint">{t(lang, "drop")}</span>
        <input
          ref={input}
          type="file"
          accept=".xml,application/xml,text/xml"
          hidden
          onChange={(e) => {
            void openFile(e.target.files?.[0]);
            e.target.value = "";
          }}
        />
        <div className="samples">
          <span>{t(lang, "samples")}</span>
          {SAMPLES.map((s) => (
            <button key={s.id} className="chip" onClick={() => void check(s.file, s.xml)}>
              {t(lang, `sample_${s.id}` as UiKey)}
            </button>
          ))}
        </div>
      </section>

      <main aria-live="polite">
        {status.kind === "busy" && <p className="muted">{t(lang, "checking")}</p>}
        {status.kind === "error" && (
          <div className="banner error" role="alert">
            {status.file && <strong>{status.file}: </strong>}
            {t(lang, status.message)}
          </div>
        )}
        {status.kind === "done" && (
          <Result lang={lang} file={status.file} report={status.report} showOk={showOk} setShowOk={setShowOk} />
        )}
      </main>

      <footer className="muted">{t(lang, "privacy")}</footer>
    </div>
  );
}

function Result(props: { lang: Lang; file: string; report: Report; showOk: boolean; setShowOk: (v: boolean) => void }) {
  const { lang, file, report, showOk, setShowOk } = props;
  const s = report.summary;
  const visible = useMemo(
    () => report.checks.filter((c) => showOk || c.severity !== "ok"),
    [report, showOk],
  );

  const party = (name: string | null, doc: string | null) =>
    name ? (
      <>
        {name}
        {doc && <span className="doc mono">{formatDoc(doc)}</span>}
      </>
    ) : null;

  const rows: [UiKey, React.ReactNode][] = [
    ["key", s.accessKey ? formatKey(s.accessKey) : null],
    ["number", s.number ? `${s.number} / ${s.series ?? "-"} · ${s.model === "65" ? "NFC-e" : "NF-e"}` : null],
    ["issued", s.issuedAt ? formatDate(s.issuedAt, lang) : null],
    ["issuer", party(s.issuerName, s.issuerDoc)],
    ["recipient", party(s.recipientName, s.recipientDoc)],
    ["items", String(s.items)],
    ["total", s.total ? formatMoney(s.total, lang) : null],
    ["environment", s.environment === "1" || s.environment === "2" ? t(lang, `env_${s.environment}` as UiKey) : null],
  ];

  return (
    <>
      <div className={`banner ${report.valid ? "ok" : "error"}`}>
        <span className="big">{report.valid ? "✓" : "✕"}</span>
        <div>
          <strong>{report.valid ? t(lang, "valid") : t(lang, "invalid", { n: String(report.errors) })}</strong>
          {report.warnings > 0 && <span> · {t(lang, "warnings", { n: String(report.warnings) })}</span>}
          <div className="muted">
            {t(lang, "file")}: {file}
          </div>
        </div>
      </div>

      <div className="grid">
        <section className="card">
          <h2>{t(lang, "summary")}</h2>
          <dl>
            {rows
              .filter(([, v]) => v)
              .map(([k, v]) => (
                <div key={k} className={k === "key" ? "wide" : undefined}>
                  <dt>{t(lang, k)}</dt>
                  <dd className={k === "key" ? "mono" : undefined}>{v}</dd>
                </div>
              ))}
          </dl>
        </section>

        <section className="card">
          <div className="card-head">
            <h2>{t(lang, "checks")}</h2>
            <label className="toggle">
              <input type="checkbox" checked={showOk} onChange={(e) => setShowOk(e.target.checked)} />
              {t(lang, "show_ok")}
            </label>
          </div>
          {GROUPS.map((g) => {
            const list = visible.filter((c) => c.group === g);
            if (list.length === 0) return null;
            return (
              <div key={g} className="group">
                <h3>{t(lang, `group_${g}` as UiKey)}</h3>
                <ul>
                  {list.map((c, i) => (
                    <CheckRow key={`${c.code}-${i}`} lang={lang} check={c} />
                  ))}
                </ul>
              </div>
            );
          })}
        </section>
      </div>
    </>
  );
}

function CheckRow({ lang, check }: { lang: Lang; check: Check }) {
  const icon = check.severity === "ok" ? "✓" : check.severity === "warning" ? "!" : "✕";
  return (
    <li className={`check ${check.severity}`}>
      <span className="icon" aria-hidden>
        {icon}
      </span>
      <span>{checkText(lang, check.code, check.params)}</span>
      <code>{check.code}</code>
    </li>
  );
}
