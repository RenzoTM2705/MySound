// Fuente de verdad de los textos: `en.ts` debe tener exactamente las mismas claves (lo comprueba el tipo y un test).
export const es = {
  island: {
    label: "Isla musical",
    noPlayer: "Sin reproductor",
    openSettings: "Abrir configuración",
  },
  settings: {
    title: "Configuración",
    general: "General",
    language: "Idioma",
    languageSystem: "Idioma del sistema",
    showIsland: "Mostrar la isla",
    showIslandHint: "También puedes mostrarla u ocultarla con un clic en el icono de la bandeja.",
    reset: "Restablecer configuración",
    resetConfirm: "¿Restablecer toda la configuración a sus valores por defecto?",
    readOnly:
      "Esta configuración la creó una versión más reciente de Isla Musical: los cambios valen solo para esta sesión.",
    saveError: "No se pudo guardar la configuración.",
    version: "Versión",
    modePortable: "portable",
    modeInstalled: "instalada",
    loading: "Cargando…",
  },
};

export type Messages = typeof es;
