// Mirrors nfe_core::Report (serde output).
export type Severity = "ok" | "warning" | "error";

export interface Check {
  group: string;
  code: string;
  severity: Severity;
  params: Record<string, string>;
}

export interface Summary {
  accessKey: string | null;
  model: string | null;
  series: string | null;
  number: string | null;
  issuedAt: string | null;
  environment: string | null;
  issuerName: string | null;
  issuerDoc: string | null;
  recipientName: string | null;
  recipientDoc: string | null;
  items: number;
  total: string | null;
}

export interface Report {
  valid: boolean;
  errors: number;
  warnings: number;
  summary: Summary;
  checks: Check[];
}
