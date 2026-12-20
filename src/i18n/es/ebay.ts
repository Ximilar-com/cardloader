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
      "Cada carta se guarda en {site} como un anuncio sin publicar, con sus fotos y a precio fijo en {currency}. eBay no lo muestra en ningún sitio hasta que se publica, tampoco entre tus borradores: revisa los anuncios aquí y luego publícalos desde la sesión o desde la página Mercados. Se usa el precio de la carta cuando está en {currency}.",
    introSandbox:
      "Cada carta se guarda en el sandbox de eBay ({site}) como un anuncio sin publicar, con sus fotos y a precio fijo en {currency}. eBay no lo muestra en ningún sitio hasta que se publica, tampoco entre tus borradores: revisa los anuncios aquí y luego publícalos desde la sesión o desde la página Mercados. Se usa el precio de la carta cuando está en {currency}.",
    condition: "Estado de las cartas sin gradar",
    gradedNote: "Las cartas en un slab gradado se anuncian con su empresa de gradación y su nota.",
    loadingCards: "Cargando cartas…",
    noCards: "Aún no hay cartas identificadas en esta sesión.",
    conditionOwn: "El de cada carta",
    conditionOwnHint: "el elegido en las opciones de su anuncio; si no, Near Mint or better",
  },
  note: {
    sold: "Vendida en eBay",
    live: "Publicada en eBay: un precio nuevo se aplica al anuncio · {note}",
    draft: "Ya está en eBay sin publicar: anunciarla de nuevo actualiza el anuncio · {note}",
    scheduled: "Ya está programada en eBay: anunciarla de nuevo actualiza el anuncio · {note}",
    elsewhere: "En {site}: quítala de allí para anunciarla aquí",
  },
  state: {
    error: "Error",
    changed: "Cambiado",
    changedHint:
      "Ha cambiado aquí desde que eBay recibió este anuncio. «Actualizar en eBay» envía los cambios; al publicar un anuncio sin publicar se envían primero.",
  },
  options: {
    open: "Opciones del anuncio",
    title: {
      one: "Opciones de {count} anuncio",
      other: "Opciones de {count} anuncios",
    },
    titleOne: "Opciones del anuncio de #{seq}",
    hint: "Se guarda en Cardloader. Un anuncio que ya está en eBay queda marcado como «cambiado» hasta que lo actualices allí; uno sin publicar se actualiza primero al publicarlo.",
    keep: "Dejar como está",
    done: {
      one: "{count} anuncio cambiado",
      other: "{count} anuncios cambiados",
    },
    none: "No ha cambiado nada",
    price: {
      label: "Precio ({currency})",
      set: "Un precio",
      percent: "A partir del precio de la carta",
      percentOf: "<field></field> % del precio de la carta",
      change: "Subir o bajar",
      changeBy: "en un <field></field> % (−10 lo baja)",
      skipped: {
        one: "{count} carta no tiene precio en {currency} del que partir y se deja como está",
        other: "{count} cartas no tienen precio en {currency} del que partir y se dejan como están",
      },
    },
    condition: {
      label: "Estado (sin gradear)",
      note: "Descripción",
      notePlaceholder: "Unas palabras sobre el estado, p. ej. ligero blanqueo en el reverso",
    },
    offers: {
      label: "Mejor oferta",
      off: "No",
      on: "Sí",
      none: "Sin ofertas",
      allowed: "Los compradores pueden hacer ofertas",
      accept: "Aceptar al instante desde el <field></field> % del precio",
      acceptLabel: "Porcentaje del precio que se acepta al instante",
      decline: "Rechazar al instante por debajo del <field></field> % del precio",
      declineLabel: "Porcentaje del precio por debajo del cual se rechaza",
      hint: "De 1 a 99, el segundo menor que el primero. Un campo vacío te deja responder a esas ofertas.",
      accepts: "Las ofertas de {amount} ({percent} %) o más se aceptan al instante.",
      declines: "Las ofertas por debajo de {amount} ({percent} %) se rechazan al instante.",
      asks: "Al resto de ofertas respondes tú.",
    },
    shipping: {
      label: "Política de envío",
      usual: "Como en Ajustes",
      failed: "No se pudieron leer tus políticas de envío de eBay: {error}",
    },
    specifics: {
      label: "Características del artículo",
      language: "Idioma",
      country: "País de origen",
      autographed: "Firmada",
      vintage: "Vintage",
      notSaid: "Sin indicar",
      byFeatures: "Según las características de la carta",
      hint: "Para cartas coleccionables y cartas deportivas; eBay las recibe en el idioma de su sitio. El fabricante es la Marca de la carta, y una carta cuyas Características dicen «Auto» se anuncia como firmada: Editar… cambia ambas.",
    },
    description: {
      label: "Descripción del anuncio",
      own: "Dar a estos anuncios una descripción propia",
      kept: "Cada anuncio conserva su descripción.",
      placeholder: "Déjalo vacío para la descripción que recibe cada anuncio (Ajustes › Ventas)",
    },
    sku: {
      label: "Etiqueta personalizada (SKU)",
      automatic: "Automática",
      hint: "eBay guarda esta etiqueta con el anuncio y solo te la muestra a ti. Un anuncio necesita una, así que Cardloader la forma con la sesión y la carta cuando esto está vacío. Hasta 50 letras, dígitos, - _ y . (sin empezar por cl-), y sin que dos cartas tengan la misma.",
      locked: "Un anuncio conserva su etiqueta mientras está en eBay. Quita el anuncio de eBay para darle otra.",
      last: "Preparado por última vez como {sku}",
    },
  },
  description: {
    insert: "Insertar:",
    details:
      "La descripción de Cardloader: el título, lo que se sabe de la carta y que las fotos muestran la carta que se vende",
    hint: "Texto sin formato; una línea vacía empieza un párrafo nuevo. Una parte entre llaves se rellena con cada carta, y una línea cuyas partes la carta no tiene se omite. {details} representa la descripción de Cardloader.",
    preview: "Vista previa",
    noPreview: "Sin vista previa: {error}",
    tooLong:
      "eBay admite {limit} caracteres, y esta descripción tiene {length} con su formato. Acórtala o el anuncio será rechazado.",
  },
};
export default messages;
