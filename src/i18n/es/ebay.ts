import type { Messages } from "..";
import type en from "../en/ebay";

const messages: Messages<typeof en> = {
  status: {
    draft: "Borrador",
    listed: "Publicado",
    sold: "Vendido",
    ended: "Finalizado",
  },
  badge: {
    draft: "eBay: borrador",
    listed: "eBay: publicado",
    sold: "eBay: vendido",
    ended: "eBay: finalizado",
  },
  section: {
    notOnEbay: "No está en eBay",
    listing: "Anuncio {id}",
    draftNote: "Un anuncio sin publicar. No aparece entre tus borradores en eBay: eBay lo muestra cuando se publica.",
    publish: "Publicar",
    endListing: "Finalizar anuncio",
    remove: "Quitar de eBay",
  },
  list: {
    title: "Anunciar en eBay",
    connectFirst: "Primero conecta tu cuenta de eBay.",
    policiesFirst: "Primero elige tus políticas de envío, pago y devolución, y desde dónde se envían las cartas.",
    total: "{cards} · {total}",
    withoutPrice: { one: "{count} sin precio", other: "{count} sin precio" },
    starting: "Iniciando…",
    createDrafts: { one: "Crear {count} borrador", other: "Crear {count} borradores" },
    intro:
      "Cada carta se convierte en un anuncio sin publicar (un borrador) en {site}, con sus fotos y a precio fijo en {currency}. Revisa los borradores aquí y luego publícalos desde la sesión. No aparecen entre tus borradores en eBay: eBay muestra un anuncio cuando se publica. Se usa el precio de la carta cuando está en {currency}.",
    introSandbox:
      "Cada carta se convierte en un anuncio sin publicar (un borrador) en el sandbox de eBay ({site}), con sus fotos y a precio fijo en {currency}. Revisa los borradores aquí y luego publícalos desde la sesión. No aparecen entre tus borradores en eBay: eBay muestra un anuncio cuando se publica. Se usa el precio de la carta cuando está en {currency}.",
    condition: "Estado de las cartas sin gradar",
    gradedNote: "Las cartas en un slab gradado se anuncian con su empresa de gradación y su nota.",
    loadingCards: "Cargando cartas…",
    noCards: "Aún no hay cartas identificadas en esta sesión.",
  },
  note: {
    sold: "Vendida en eBay",
    live: "Publicada en eBay: un precio nuevo se aplica al anuncio · {note}",
    draft: "Ya es un borrador en eBay: anunciarla de nuevo lo actualiza · {note}",
    elsewhere: "En {site}: quítala de allí para anunciarla aquí",
  },
};
export default messages;
