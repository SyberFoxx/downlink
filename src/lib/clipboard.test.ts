import { describe, expect, it } from "vitest";
import { clipboardUrl, shouldSuggest } from "./clipboard";

describe("clipboardUrl", () => {
  it("saca el primer enlace del texto", () => {
    expect(clipboardUrl("mirá esto https://vimeo.com/1 y esto")).toBe(
      "https://vimeo.com/1",
    );
    expect(clipboardUrl("http://example.com/x")).toBe("http://example.com/x");
  });

  it("no inventa enlaces", () => {
    expect(clipboardUrl(null)).toBeNull();
    expect(clipboardUrl("")).toBeNull();
    expect(clipboardUrl("solo texto sin enlace")).toBeNull();
  });
});

describe("shouldSuggest", () => {
  it("propone un enlace nuevo", () => {
    expect(shouldSuggest("https://a/1", null, "")).toBe(true);
  });

  it("no repite el último propuesto ni lo que ya está escrito", () => {
    expect(shouldSuggest("https://a/1", "https://a/1", "")).toBe(false);
    expect(shouldSuggest("https://a/1", null, "https://a/1")).toBe(false);
  });

  it("sin enlace no hay burbuja", () => {
    expect(shouldSuggest(null, null, "")).toBe(false);
  });
});
