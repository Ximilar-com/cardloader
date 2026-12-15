import type { Messages } from "..";
import type en from "../en/ebay";

const messages: Messages<typeof en> = {
  status: {
    draft: "Sin publicar",
    scheduled: "Programado",
    listed: "Publicado",
    sold: "Vendido",
    ended: "Finalizado",
  },
  badge: {
    draft: "eBay: sin publicar",
    scheduled: "eBay: programado para {when}",
    listed: "eBay: publicado",
    sold: "eBay: vendido",
    ended: "eBay: finalizado",
  },
  section: {
    notOnEbay: "No está en eBay",
    listing: "Anuncio {id}",
    draftNote: "Aún no está en el sitio de eBay: eBay muestra un anuncio cuando se publica.",
    scheduledNote: "Pasa a estar activo el {when}. Hasta entonces los compradores no lo ven.",
    publish: "Publicar",
    reschedule: "Cambiar inicio",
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
    createDrafts: { one: "Preparar {count} anuncio", other: "Preparar {count} anuncios" },
    intro:
      "Cada carta se guarda en {site} como un anuncio sin publicar, con sus fotos y a precio fijo en {currency}. eBay no lo muestra en ningún sitio hasta que se publica, tampoco entre tus borradores: revisa los anuncios aquí y luego publícalos desde la sesión. Se usa el precio de la carta cuando está en {currency}.",
    introSandbox:
      "Cada carta se guarda en el sandbox de eBay ({site}) como un anuncio sin publicar, con sus fotos y a precio fijo en {currency}. eBay no lo muestra en ningún sitio hasta que se publica, tampoco entre tus borradores: revisa los anuncios aquí y luego publícalos desde la sesión. Se usa el precio de la carta cuando está en {currency}.",
    condition: "Estado de las cartas sin gradar",
    gradedNote: "Las cartas en un slab gradado se anuncian con su empresa de gradación y su nota.",
    loadingCards: "Cargando cartas…",
    noCards: "Aún no hay cartas identificadas en esta sesión.",
  },
  note: {
    sold: "Vendida en eBay",
    live: "Publicada en eBay: un precio nuevo se aplica al anuncio · {note}",
    draft: "Ya está en eBay sin publicar: anunciarla de nuevo actualiza el anuncio · {note}",
    scheduled: "Ya está programada en eBay: anunciarla de nuevo actualiza el anuncio · {note}",
    elsewhere: "En {site}: quítala de allí para anunciarla aquí",
  },
};
export default messages;
