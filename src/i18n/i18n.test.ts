import { describe, expect, it } from "vitest";
import { en } from "./en";
import { es } from "./es";

type Tree = { [key: string]: string | Tree };

function leaves(tree: Tree, prefix = ""): Record<string, string> {
  return Object.entries(tree).reduce<Record<string, string>>((acc, [key, value]) => {
    const path = prefix ? `${prefix}.${key}` : key;
    return typeof value === "string" ? { ...acc, [path]: value } : { ...acc, ...leaves(value, path) };
  }, {});
}

describe("i18n", () => {
  it("en y es tienen las mismas claves", () => {
    expect(Object.keys(leaves(en)).sort()).toEqual(Object.keys(leaves(es)).sort());
  });

  it("ningún texto está vacío", () => {
    for (const [key, value] of Object.entries({ ...leaves(es), ...leaves(en) })) {
      expect(value.trim(), key).not.toBe("");
    }
  });
});
