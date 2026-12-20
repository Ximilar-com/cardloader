import type { Messages } from "..";
import type en from "../en/chat";

const messages: Messages<typeof en> = {
  start: {
    heading: "Pregunta por tus cartas o pide que se haga algo",
    text: "El asistente lee tus sesiones, cartas, precios, anuncios y cajas. También puede ejecutar sesiones, revisar cartas y preparar anuncios por ti.",
    examples: {
      analyse: "Analiza la carpeta …",
      valuable: "¿Qué carta de mi última sesión vale más?",
      listings: "¿Cuántos de mis anuncios están activos en eBay?",
      boxes: "¿Cuántas cartas hay en cada caja?",
    },
  },
  input: {
    first: "Pregunta lo que quieras sobre tus cartas…",
    next: "Escribe un mensaje…",
    send: "Enviar",
    stop: "Detener",
    keys: "Intro envía · Mayús + Intro empieza una línea nueva",
  },
  model: {
    service: "Servicio",
    model: "Modelo",
    noKey: "Aún no hay clave de API de {service}. <link>Añádela en Ajustes</link>",
    sends:
      "{service} recibe tus mensajes y lo que el asistente consulta para ellos: nombres de cartas y sesiones, precios, notas, rutas de carpetas, anuncios y, cuando mira una carta, sus imágenes. Se factura por token a tu clave.",
  },
  mode: {
    label: "Cambios",
    ask: "Preguntar antes de cada cambio",
    askHint: "Leer se hace al momento. Lo que cambia algo espera tu sí.",
    run: "Ejecutar y revisar sin preguntar",
    runHint: "Sesiones, revisiones y ediciones se hacen al momento. Mercados, eliminar y ajustes siguen preguntando.",
  },
  list: {
    empty: "Aún no hay conversaciones. Aparecerán aquí.",
    name: "Conversación",
    model: "Modelo",
    messages: "Mensajes",
    tokens: "Tokens",
    updated: "Último mensaje",
    answering: "Respondiendo…",
    asks: "Te espera",
    actions: "Acciones para {name}",
    deleteTitle: "¿Eliminar «{name}»?",
    deleteText: "La conversación se elimina de este ordenador. Lo que el asistente cambió se queda como está.",
    deleted: "Conversación eliminada",
  },
  back: "Todas las conversaciones",
  newChat: "Nuevo chat",
  gone: "Esta conversación ya no existe.",
  thinking: "Pensando…",
  step: {
    running: "En curso…",
    waiting: "A continuación",
    failed: "Falló",
    declined: "Rechazado",
    notRun: "No ejecutado",
    answered: "Respuesta",
    pictures: {
      one: "{count} imagen",
      other: "{count} imágenes",
    },
  },
  ask: {
    title: "El asistente quiere:",
    allow: "Permitir",
    decline: "Rechazar",
    run: "Esto ejecuta o cambia sesiones y cartas.",
    market: "Esto cambia anuncios en eBay o escribe archivos para mercados. Publicar puede costar comisiones.",
    delete: "Esto elimina de Cardloader y no se puede deshacer.",
    settings: "Esto cambia los valores por defecto de las sesiones nuevas.",
  },
  note: {
    stopped: "Detenido.",
    steps: "El asistente se detuvo tras muchos pasos. Escribe «sigue» para que continúe.",
    empty: "El modelo no respondió. Pregunta de nuevo.",
    error: "Sin respuesta: {error}",
  },
};
export default messages;
