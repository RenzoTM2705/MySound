import type { Locale } from "../ipc/bindings/Locale";
import { en } from "./en";
import { es, type Messages } from "./es";

const dictionaries: Record<Locale, Messages> = { es, en };

export function messages(locale: Locale): Messages {
  return dictionaries[locale];
}

export type { Messages };
