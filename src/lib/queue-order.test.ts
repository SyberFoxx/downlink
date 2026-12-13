import { describe, expect, it } from "vitest";
import { prioritizeOrder } from "./queue-order";

describe("prioritizeOrder", () => {
  it("manda el elegido al principio y conserva el resto", () => {
    expect(prioritizeOrder([1, 2, 3], 3)).toEqual([3, 1, 2]);
    expect(prioritizeOrder([1, 2, 3], 2)).toEqual([2, 1, 3]);
  });

  it("no cambia nada si ya es el primero", () => {
    const orden = [1, 2, 3];
    expect(prioritizeOrder(orden, 1)).toBe(orden);
  });

  it("no cambia nada si el id no está en la cola", () => {
    const orden = [1, 2];
    expect(prioritizeOrder(orden, 99)).toBe(orden);
  });
});
