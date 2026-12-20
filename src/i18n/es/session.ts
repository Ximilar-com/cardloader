import type { Messages } from "..";
import type en from "../en/session";

const messages: Messages<typeof en> = {
  backToSessions: "Volver a las sesiones",
  grading: "Gradación: {mode}",
  created: "Creada {date}",
  pause: "Pausar",
  resume: "Reanudar",
  stop: "Detener",
  run: "Ejecutar",
  scanMore: "Escanear más",
  runAgain: "Ejecutar de nuevo",
  retryFailed: "Reintentar {count} fallidas",
  upload: "Subir",
  uploadTitle: "Subir esta sesión a Ximilar Cards Cloud",
  publishOnEbay: "Publicar en eBay",
  publishOnEbayTitle: "Publicar los anuncios preparados: pasan a estar activos en eBay, ahora o cuando elijas",
  sellMenu: "Anunciar o exportar las cartas",
  sellExport: "Vender / Exportar",
  sessionActions: "Acciones de la sesión",
  progress: {
    analysed: "<b>{done}</b> / {total} analizadas",
    inProgress: "{count} en curso",
    grading: "{count} en gradación",
    failed: "{count} fallidas",
    queued: "{count} en cola",
    left: "Quedan ~{time}",
    totalValue: "Valor total {price}",
    apiCalls: { one: "{count} llamada a la API", other: "{count} llamadas a la API" },
    apiCallsTitle: "Llamadas de pago a la API de Ximilar que usaron estas cartas",
    cropping: "{count} recortando",
    pricing: "{count} tasando",
    waitingForAgent: "{count} esperando al agente de IA",
    tokens: { one: "{count} token", other: "{count} tokens" },
    tokensTitle:
      "Tokens que el servicio LLM procesó para estas cartas: {input} leídos (preguntas e imágenes), {output} escritos",
  },
  cloud: {
    notSynced: "Cards Cloud: sin sincronizar",
    synced: "Cards Cloud: {count} sincronizadas",
    waiting: "Cards Cloud: en espera",
    open: "abrir",
  },
  follow: "Seguir",
  followTitle: "Mantener visible la carta más reciente",
  tryAgain: "Reintentar",
  checkAgain: "Comprobar de nuevo",
  bulk: {
    selected: "{count} seleccionadas",
    accept: "Aceptar",
    acceptTitle: "Aceptar las coincidencias",
    unaccept: "Desaceptar",
    unacceptTitle: "Deshacer las aceptaciones",
    setLocation: "Asignar ubicación…",
    turnUpright: "Enderezar",
    turnUprightTitle: "Endereza las cartas que Ximilar encontró boca abajo, anverso y reverso",
    analyseAgain: "Analizar de nuevo",
    analyseAgainTitle: "Analizar estas cartas de nuevo (usa llamadas a la API)",
    waitUntilFinished: "Espera a que termine la sesión",
    delete: "Eliminar…",
    stopToDelete: "Detén la sesión para eliminar cartas",
    clear: "Borrar la selección",
  },
  toast: {
    accepted: { one: "{count} coincidencia aceptada", other: "{count} coincidencias aceptadas" },
    unaccepted: { one: "{count} coincidencia desaceptada", other: "{count} coincidencias desaceptadas" },
    turned: "Enderezada",
    located: { one: "{count} carta ahora en {location}", other: "{count} cartas ahora en {location}" },
  },
  filter: {
    all: "Todas {count}",
    review: "Por revisar {count}",
    failed: "Fallidas {count}",
    corrected: "Corregidas {count}",
    agent: "Por IA {count}",
    acceptAll: "Aceptar las {count}",
    acceptAllTitle: "Aceptar todas las coincidencias de esta lista",
    confirmAll: "Confirmar las {count}",
    confirmAllTitle: "Has comprobado lo que hizo el agente: las revisiones pasan a ser tuyas",
    find: "Buscar una carta…",
    findLabel: "Buscar una carta",
  },
  empty: {
    nothingToReview: "No queda nada por revisar.",
    noMatch: "Ninguna carta coincide.",
    showAll: "Mostrar todas las cartas",
    waiting: "Esperando la primera carta…",
    noCards: "Aún no hay cartas: pulsa Ejecutar.",
  },
  position: "Carta {n} de {total}",
  publish: {
    title: "¿Publicar en eBay?",
    confirm: { one: "Publicar {count} anuncio", other: "Publicar {count} anuncios" },
    text: {
      one: "El anuncio pasa a estar activo en eBay al precio con el que se preparó. Las comisiones de eBay se aplican al publicarlo o venderlo.",
      other:
        "{count} anuncios pasan a estar activos en eBay a los precios con los que se prepararon. Las comisiones de eBay se aplican al publicarlos o venderlos.",
    },
    later: "Activar más tarde",
    date: "Fecha",
    time: "Hora",
    laterHint:
      "eBay no muestra el anuncio a los compradores hasta entonces y lo inicia por sí solo. El inicio puede ser dentro de 3 semanas como máximo. Para cambiar el anuncio antes, prepáralo de nuevo aquí: eBay no deja editar en su sitio un anuncio creado desde una aplicación.",
    schedule: { one: "Programar {count} anuncio", other: "Programar {count} anuncios" },
    tooSoon: "Elige una hora al menos 5 minutos posterior a la actual.",
    tooLate: "eBay programa un anuncio con 3 semanas de antelación como máximo.",
    move: {
      title: {
        one: "Cambiar cuándo se activa",
        other: "Cambiar cuándo se activan",
      },
      text: {
        one: "El anuncio pasa a estar activo en eBay a la nueva hora. Hasta entonces los compradores no lo ven.",
        other:
          "{count} anuncios pasan a estar activos en eBay a la nueva hora. Hasta entonces los compradores no los ven.",
      },
      confirm: "Cambiar inicio",
    },
  },
  deleteCards: {
    title: { one: "¿Eliminar esta carta?", other: "¿Eliminar {count} cartas?" },
    text: {
      one: "La carta se quita de esta sesión junto con sus miniaturas; tus imágenes se quedan donde están, y ejecutar la sesión de nuevo no la recupera.",
      other:
        "Las cartas se quitan de esta sesión junto con sus miniaturas; tus imágenes se quedan donde están, y ejecutar la sesión de nuevo no las recupera.",
    },
    remote: "La copia de Cards Cloud las conserva.",
  },
  location: {
    title: { one: "Ubicación de {count} carta", other: "Ubicación de {count} cartas" },
    hint: "Dónde se guardan, p. ej. «Caja 4» o «Carpeta 2, página 7». Se puede buscar y se incluye en la exportación CSV.",
    confirm: "Guardar ubicación",
  },
  keys: {
    title: "Atajos de teclado",
    next: "Carta siguiente",
    previous: "Carta anterior",
    accept: "Aceptar la coincidencia (otra vez: desaceptar)",
    select: "Elegir ese candidato",
    edit: "Editar la carta",
    delete: "Eliminar la carta",
    close: "Cerrar la carta",
    shiftClick: "Mayús + clic",
    range: "Seleccionar un rango de cartas",
    tip: "Consejo: el filtro «Por revisar» muestra las cartas que aún no has aceptado. Pulsa A para aceptar una y pasar a la siguiente; ordena por Coincidencia para ver primero las dudosas.",
  },
  ebay: {
    job: {
      drafts: "preparando anuncios",
      publish: "publicando",
      refresh: "comprobando anuncios",
      remove: "quitando",
      working: "trabajando",
      update: "actualizando anuncios",
    },
    running: "eBay: {job}…",
    runningProgress: "eBay: {job} {done}/{total}…",
    status: "eBay: {status}",
    drafts: { one: "{count} sin publicar", other: "{count} sin publicar" },
    scheduled: { one: "{count} programada", other: "{count} programadas" },
    listed: "{count} publicadas",
    sold: "{count} vendidas",
    nothingListed: "nada publicado",
    stop: "Detener",
    stopLabel: "Detener la tarea de eBay",
    check: "Comprobar ahora los anuncios en eBay",
    checkLabel: "Comprobar los anuncios en eBay",
  },
  title: {
    rename: "Haz clic para cambiar el nombre",
    name: "Nombre de la sesión",
  },
  csvExport: {
    title: "Exportar CSV",
    saveTo: "Guardar en",
    pathPlaceholder: "Elige dónde va el archivo…",
    columns: "Columnas, en orden ({count})",
    columnsHint:
      "Mueve una columna con las flechas, quítala con × y haz clic en su nombre para darle otro encabezado en el archivo. La elección se guarda para la próxima exportación.",
    rename: "Cambiar el nombre de {column} en el archivo",
    renameOk: "Aceptar",
    repeated: "Dos columnas tienen el mismo encabezado: {headers}.",
    reset: "Todas, como siempre",
    none: "Ninguna",
    noColumns: "Añade al menos una columna.",
    leaveOut: "Quitar {column}",
    leftOut: "Fuera: haz clic en una para añadirla al final",
    add: "Añadir {column}",
    header: "El encabezado del archivo",
    export: { one: "Exportar {count} carta", other: "Exportar {count} cartas" },
  },
  actions: {
    exported: {
      one: "{count} carta exportada a {path}",
      other: "{count} cartas exportadas a {path}",
    },
    listOnEbay: "Anunciar en eBay…",
    listOnEbayTitle: "Crear anuncios de eBay para las cartas identificadas",
    waitUntilFinished: "Espera a que termine la sesión",
    exportFor: "Exportar para {market}…",
    exportCsv: "Exportar CSV…",
    rename: "Cambiar nombre…",
    settings: "Ajustes…",
    stopToChangeSettings: "Detén la sesión para cambiar sus ajustes",
    duplicate: "Duplicar…",
    showScans: "Mostrar escaneos",
    showFolder: "Mostrar carpeta",
    compare: "Comparar con modelo local…",
    compareTitle: "Con qué frecuencia el modelo del dispositivo lee la misma carta que Ximilar",
    delete: "Eliminar…",
    renameTitle: "Cambiar nombre de la sesión",
    renameHint: "También se cambia el nombre de la copia de Cards Cloud.",
    renameConfirm: "Cambiar nombre",
    showCrops: "Mostrar las cartas recortadas",
  },
  deleteSessions: {
    titleOne: "¿Eliminar la sesión?",
    titleMany: "¿Eliminar {count} sesiones?",
    deleting: "Eliminando…",
    textOne: {
      one: "«{name}» y su {count} carta analizada se quitarán de este ordenador.",
      other: "«{name}» y sus {count} cartas analizadas se quitarán de este ordenador.",
    },
    textMany: {
      one: "Estas sesiones y su {count} carta analizada se quitarán de este ordenador:",
      other: "Estas sesiones y sus {count} cartas analizadas se quitarán de este ordenador:",
    },
    thumbnails: "Las miniaturas y las imágenes de gradación también se eliminan.",
    scanned:
      "Las imágenes escaneadas por cardloader también se eliminan; las carpetas de imágenes que elegiste nunca se tocan.",
    originals: "Tus imágenes originales nunca se tocan.",
    runningStopped: "Las sesiones en curso se detienen primero.",
    alsoRemoteOne: "Eliminar también la copia de Cards Cloud",
    alsoRemoteMany: "Eliminar también las copias de Cards Cloud ({count})",
    remoteDeleted: "La sesión remota, sus cartas e imágenes se eliminan para todos en el espacio de trabajo.",
    remoteKept: "Si no, la copia se queda en Cards Cloud y se puede seguir consultando allí.",
  },
  remote: {
    renameTitle: "Cambiar nombre de la sesión en Cards Cloud",
    deleteTitle: "¿Eliminar la sesión de Cards Cloud?",
    untitled: "Sin título",
    deleteText: {
      one: "«{name}» y su {count} carta, con sus imágenes, se eliminan de Cards Cloud para todos en el espacio de trabajo. Una sesión local desde la que se subió conserva sus cartas; subirla de nuevo crea allí una sesión nueva.",
      other:
        "«{name}» y sus {count} cartas, con sus imágenes, se eliminan de Cards Cloud para todos en el espacio de trabajo. Una sesión local desde la que se subió conserva sus cartas; subirla de nuevo crea allí una sesión nueva.",
    },
  },
  addTo: {
    menu: "Añadir precios, gradación o recortes…",
    menuTitle:
      "Precios de eBay o de tu agente de IA, una nota o el estado, o imágenes recortadas, para cartas ya identificadas, sin volver a identificarlas",
    bulk: "Añadir precios, gradación o recortes…",
    title: "Añadir precios, gradación o recortes",
    introAll:
      "Cada carta identificada de esta sesión recibe lo que elijas. Las cartas conservan su identificación y tu revisión, y solo se ejecuta lo que añades. La sesión lo mantiene para las cartas que reciba después.",
    intro: {
      one: "La carta seleccionada recibe lo que elijas. Conserva su identificación y tu revisión, y solo se ejecuta lo que añades. La sesión lo mantiene para las cartas que reciba después.",
      other:
        "Las {count} cartas seleccionadas reciben lo que elijas. Conservan su identificación y tu revisión, y solo se ejecuta lo que añades. La sesión lo mantiene para las cartas que reciba después.",
    },
    ximilarNewOnly: "Solo sesiones nuevas: los precios de Ximilar llegan con su identificación",
    run: "Añadir y ejecutar",
    started: { one: "Añadiendo a {count} carta…", other: "Añadiendo a {count} cartas…" },
    none: "No hay cartas identificadas a las que añadir: se omiten las que esperan, se están procesando o no están identificadas.",
  },
  agentPrompt: {
    identify:
      "Identifica las cartas de la sesión {name} (id {id}) de Cardloader vía MCP, y sigue hasta que ninguna carta te espere.",
    price:
      "Pon precio a las cartas de la sesión {name} (id {id}) de Cardloader vía MCP, y sigue hasta que ninguna carta te espere.",
    grade:
      "Grada las cartas de la sesión {name} (id {id}) de Cardloader vía MCP, y sigue hasta que ninguna carta te espere.",
    crop: "Recorta las cartas de la sesión {name} (id {id}) de Cardloader vía MCP, y sigue hasta que ninguna carta te espere.",
    identifyPrice:
      "Identifica las cartas de la sesión {name} (id {id}) de Cardloader y ponles precio vía MCP, y sigue hasta que ninguna carta te espere.",
    identifyGrade:
      "Identifica y grada las cartas de la sesión {name} (id {id}) de Cardloader vía MCP, y sigue hasta que ninguna carta te espere.",
    identifyCrop:
      "Identifica y recorta las cartas de la sesión {name} (id {id}) de Cardloader vía MCP, y sigue hasta que ninguna carta te espere.",
    priceGrade:
      "Pon precio a las cartas de la sesión {name} (id {id}) de Cardloader y grádalas vía MCP, y sigue hasta que ninguna carta te espere.",
    priceCrop:
      "Pon precio a las cartas de la sesión {name} (id {id}) de Cardloader y recórtalas vía MCP, y sigue hasta que ninguna carta te espere.",
    gradeCrop:
      "Grada y recorta las cartas de la sesión {name} (id {id}) de Cardloader vía MCP, y sigue hasta que ninguna carta te espere.",
    identifyPriceGrade:
      "Identifica las cartas de la sesión {name} (id {id}) de Cardloader, ponles precio y grádalas vía MCP, y sigue hasta que ninguna carta te espere.",
    identifyPriceCrop:
      "Identifica las cartas de la sesión {name} (id {id}) de Cardloader, ponles precio y recórtalas vía MCP, y sigue hasta que ninguna carta te espere.",
    identifyGradeCrop:
      "Identifica, grada y recorta las cartas de la sesión {name} (id {id}) de Cardloader vía MCP, y sigue hasta que ninguna carta te espere.",
    priceGradeCrop:
      "Pon precio a las cartas de la sesión {name} (id {id}) de Cardloader, grádalas y recórtalas vía MCP, y sigue hasta que ninguna carta te espere.",
    identifyPriceGradeCrop:
      "Identifica las cartas de la sesión {name} (id {id}) de Cardloader, ponles precio, grádalas y recórtalas vía MCP, y sigue hasta que ninguna carta te espere.",
    withTitles: "{prompt} Escribe también el título del anuncio de cada carta.",
    copy: "Copiar el prompt",
  },
  agentGrading: {
    one: "<b>{count} carta</b> espera a que tu agente de IA la grade. Pídele, p. ej. en Claude: «{prompt}»",
    other: "<b>{count} cartas</b> esperan a que tu agente de IA las grade. Pídele, p. ej. en Claude: «{prompt}»",
  },
  agentCropping: {
    one: "<b>{count} carta</b> espera a que tu agente de IA encuentre sus esquinas. Pídele, p. ej. en Claude: «{prompt}»",
    other:
      "<b>{count} cartas</b> esperan a que tu agente de IA encuentre sus esquinas. Pídele, p. ej. en Claude: «{prompt}»",
  },
  agentPricing: {
    one: "<b>{count} carta</b> espera el precio de tu agente de IA. Pídele, p. ej. en Claude: «{prompt}»",
    other: "<b>{count} cartas</b> esperan los precios de tu agente de IA. Pídele, p. ej. en Claude: «{prompt}»",
  },
  agentWaiting: {
    one: "<b>{count} carta</b> espera a tu agente de IA. Pídele, p. ej. en Claude: «{prompt}»",
    other: "<b>{count} cartas</b> esperan a tu agente de IA. Pídele, p. ej. en Claude: «{prompt}»",
  },
};
export default messages;
