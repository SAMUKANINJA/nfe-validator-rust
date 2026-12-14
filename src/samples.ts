// Fictitious invoices bundled into the app (see samples/ and scripts/make_samples.py).
import valid from "../samples/01-nfe-valid.xml?raw";
import nfce from "../samples/02-nfce-valid.xml?raw";
import totals from "../samples/03-nfe-wrong-totals.xml?raw";
import key from "../samples/04-nfe-bad-access-key.xml?raw";
import cnpj from "../samples/05-nfe-invalid-cnpj.xml?raw";

export const SAMPLES = [
  { id: "valid", file: "01-nfe-valid.xml", xml: valid },
  { id: "nfce", file: "02-nfce-valid.xml", xml: nfce },
  { id: "totals", file: "03-nfe-wrong-totals.xml", xml: totals },
  { id: "key", file: "04-nfe-bad-access-key.xml", xml: key },
  { id: "cnpj", file: "05-nfe-invalid-cnpj.xml", xml: cnpj },
] as const;

export type SampleId = (typeof SAMPLES)[number]["id"];
