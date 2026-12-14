import type { Lang } from "./i18n";

const LOCALE: Record<Lang, string> = { en: "en-US", pt: "pt-BR", es: "es-ES" };

/** 44-character access key in groups of four, as printed on the DANFE. */
export function formatKey(key: string): string {
  return key.replace(/(.{4})(?=.)/g, "$1 ");
}

/** CNPJ (numeric or alphanumeric) and CPF with their usual punctuation. */
export function formatDoc(doc: string): string {
  if (/^[0-9A-Z]{12}[0-9]{2}$/.test(doc))
    return `${doc.slice(0, 2)}.${doc.slice(2, 5)}.${doc.slice(5, 8)}/${doc.slice(8, 12)}-${doc.slice(12)}`;
  if (/^[0-9]{11}$/.test(doc)) return `${doc.slice(0, 3)}.${doc.slice(3, 6)}.${doc.slice(6, 9)}-${doc.slice(9)}`;
  return doc;
}

export function formatMoney(value: string, lang: Lang): string {
  const n = Number(value);
  if (!Number.isFinite(n)) return value;
  return new Intl.NumberFormat(LOCALE[lang], { style: "currency", currency: "BRL" }).format(n);
}

/** Shows the date and time exactly as the invoice states them, with its UTC offset. */
export function formatDate(value: string, lang: Lang): string {
  const m = /^(\d{4})-(\d{2})-(\d{2})(?:T(\d{2}):(\d{2})(?::\d{2})?([+-]\d{2}:\d{2}|Z)?)?/.exec(value);
  if (!m) return value;
  const [, y, mo, d, h, mi, off] = m;
  const date = new Intl.DateTimeFormat(LOCALE[lang], { dateStyle: "medium", timeZone: "UTC" }).format(
    new Date(Date.UTC(Number(y), Number(mo) - 1, Number(d))),
  );
  if (!h) return date;
  const zone = off === undefined ? "" : off === "Z" ? " UTC" : ` (UTC${off.replace("-", "−")})`;
  return `${date}, ${h}:${mi}${zone}`;
}
