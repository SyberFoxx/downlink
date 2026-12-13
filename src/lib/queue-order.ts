/**
 * Orden de la cola: mover un pendiente al principio.
 *
 * La prioridad por fila de la cola es, en el fondo, esto: tomar el orden de los
 * pendientes que ve el usuario y adelantar uno. Se separa para poder probarlo
 * sin montar la lista entera.
 */
export function prioritizeOrder(order: number[], id: number): number[] {
  if (!order.includes(id) || order[0] === id) return order;
  return [id, ...order.filter((other) => other !== id)];
}
