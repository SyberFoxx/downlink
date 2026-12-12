/**
 * Señales de interfaz que cruzan vistas.
 *
 * Ctrl+F (o «Buscar» desde la bandeja) pide el foco en el buscador del
 * historial. La señal se consume una sola vez: entrar a Historial a mano no
 * roba el foco del buscador.
 */
let search = $state(0);

export const ui = {
  requestSearch() {
    search += 1;
  },
  consumeSearch(): boolean {
    if (search === 0) return false;
    search = 0;
    return true;
  },
};
