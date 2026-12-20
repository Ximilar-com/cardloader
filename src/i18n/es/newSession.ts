import type { Messages } from "..";
import type en from "../en/newSession";

const messages: Messages<typeof en> = {
  title: {
    new: "Nueva sesión",
    edit: "Ajustes de la sesión",
    duplicate: "Duplicar sesión",
  },
  copyName: "{name} (copia)",
  importing: "Importando…",
  import: "Importar",
  create: "Crear",
  importAndRun: "Importar y ejecutar",
  importAndRunTitle: "Importar, luego analizar las imágenes y subir según lo indicado abajo",
  createAndRun: "Crear y ejecutar",
  needsToken: "Configura tu token de API de Ximilar en Ajustes antes de ejecutar una sesión.",
  needsModel: "Descarga un modelo local en Ajustes antes de ejecutar esta sesión.",
  needsLlmKey: "Añade tu clave de API de {service} en Ajustes antes de ejecutar esta sesión.",
  editNote:
    "Los cambios se aplican a las cartas que se analicen a partir de ahora. Las cartas ya analizadas conservan sus resultados; usa <b>Duplicar</b> para analizar de nuevo el mismo origen con otros ajustes.",
  name: "Nombre",
  source: "Origen",
  sources: {
    folder: "Analizar las imágenes de una carpeta",
    watch_folder: "Analizar imágenes a medida que otra app las guarda",
    scanner: "Escanear un montón de cartas (p. ej. fi-8170)",
    csv: "Importar cartas o rutas de imágenes desde una hoja de cálculo",
  },
  browse: "Examinar",
  csv: {
    label: "Archivo CSV",
    help: "Una carta por fila. Las filas con nombre de carta (y set, número, precio, nota…) se importan como cartas identificadas; las filas que solo tienen la ruta de una imagen se analizan. Una exportación CSV de cardloader se vuelve a importar tal como era.",
    reanalyze: "Analizar de nuevo las imágenes de las {count} filas identificadas",
    summary: "<b>{rows}</b>: {cards} para importar, {images} para analizar.",
    summarySkipped: "<b>{rows}</b>: {cards} para importar, {images} para analizar, {skipped} vacías omitidas.",
    rows: { one: "{count} fila", other: "{count} filas" },
    identifiedCards: { one: "{count} carta identificada", other: "{count} cartas identificadas" },
    images: { one: "{count} imagen", other: "{count} imágenes" },
    missingImages: {
      one: "{count} fila apunta a imágenes que no existen.",
      other: "{count} filas apuntan a imágenes que no existen.",
    },
    columns: "Columnas: {columns}",
  },
  folder: {
    label: "Carpeta",
    chooseWatch: "Elige la carpeta en la que tu app de escaneo guarda las imágenes.",
    choose: "Elige la carpeta con las imágenes de tus cartas.",
    noImages: "No hay imágenes en esta carpeta (JPEG, PNG, WebP, TIFF o BMP).",
    found: { one: "{count} imagen encontrada", other: "{count} imágenes encontradas" },
    foundWatching: {
      one: "{count} imagen encontrada: las imágenes nuevas se recogerán mientras la sesión esté en curso",
      other: "{count} imágenes encontradas: las imágenes nuevas se recogerán mientras la sesión esté en curso",
    },
  },
  cost: {
    local: "identificadas en este ordenador, sin llamadas a la API",
    calls: { one: "aprox. {count} llamada a la API", other: "aprox. {count} llamadas a la API" },
    callsCloud: {
      one: "aprox. {count} llamada a la API para Cards Cloud",
      other: "aprox. {count} llamadas a la API para Cards Cloud",
    },
    callsMagicAi: {
      one: "aprox. {count} llamada a la API (Magic AI puede añadir más)",
      other: "aprox. {count} llamadas a la API (Magic AI puede añadir más)",
    },
    localGrade: "gradadas en este ordenador, sin llamadas a la API",
    agentGrade: "gradadas por tu agente de IA, sin llamadas a la API",
    none: "sin llamadas a la API",
    agent: "identificadas por tu agente de IA, sin llamadas a la API",
    llm: "sin llamadas a la API de Ximilar; {service} cobra los tokens",
    callsLlm: {
      one: "aprox. {count} llamada a la API de Ximilar, más los tokens de {service}",
      other: "aprox. {count} llamadas a la API de Ximilar, más los tokens de {service}",
    },
  },
  scanner: {
    label: "Escáner",
    searching: "Buscando…",
    noneFound: "No se encontró ningún escáner",
    resolution: "Resolución",
    dpiWhenNotGrading: "300 dpi si no se grada.",
    sides: "Caras",
    duplex: "Anverso + reverso",
    frontOnly: "Solo anverso",
    multifeed: "Detección de alimentación múltiple",
    shared: "Estos son tus ajustes de Escáner: si los cambias aquí, cambian para todas las sesiones de escáner.",
  },
  identifyWith: "Identificar con",
  model: "Modelo",
  noModel: "Ningún modelo descargado",
  notDownloaded: "sin descargar",
  localNote:
    "Funciona en este ordenador: lee el nombre, el número de colección y el año impresos en cada carta, y estima notas y estado. Sin precios ni otros candidatos.",
  localBack: {
    label: "Usar anverso y reverso para identificar",
    hint: "Empareja el anverso y el reverso de cada carta y muestra ambos al modelo: las cartas deportivas llevan el número, el año y la colección en el reverso. Activado por defecto para cartas deportivas. Tarda aproximadamente el doble por carta.",
  },
  writeTitles: {
    label: "Generar títulos de anuncio optimizados (80 caracteres como máximo)",
    agentHint:
      "Tu agente de IA escribe también el título del anuncio de cada carta, con lo que buscan los compradores: la paralela y su color, el autógrafo, el número de serie, RC. Se guarda en la carta, y lo usan eBay, Whatnot, Shopify y la exportación CSV.",
    localHint:
      "El modelo mira cada carta una vez más y escribe el título de su anuncio, con la paralela, el autógrafo, el número de serie o RC si los ve. Se guarda en la carta, y lo usan eBay, Whatnot, Shopify y la exportación CSV. Tarda aproximadamente el doble por carta.",
    needsModel:
      "Los modelos pequeños LFM no pueden: se inventan números de serie y notas. Elige arriba un modelo Qwen3.5 o Gemma 4.",
    templateMakes:
      "La plantilla de título elegida abajo forma los títulos exactamente, con lo que lee tu agente. Elige Predeterminada para que los escriba el agente.",
    llmHint:
      "{service} escribe también el título del anuncio de cada carta, con lo que buscan los compradores: la paralela y su color, el autógrafo, el número de serie, RC. Se guarda en la carta, y lo usan eBay, Whatnot, Shopify y la exportación CSV.",
    llmTemplateMakes:
      "La plantilla de título elegida abajo forma los títulos exactamente, con lo que lee {service}. Elige Predeterminada para que los escriba {service}.",
  },
  titleTemplate: {
    label: "Plantilla de título",
    default: "Predeterminada",
    defaultHint: "la primera que corresponde a cada carta",
    usual: "Título habitual",
    usualHint: "sin plantilla",
    agentNote: "Tu agente conserva este orden y tus propias palabras, y añade lo que falta.",
    localNote: "El modelo escribe los títulos él mismo. La plantilla forma los que no puede escribir.",
    exactNote: "La plantilla se sigue exactamente, con los detalles que el modelo ve en la carta.",
    llmNote: "{service} mantiene este orden y tus propias palabras, y añade lo que falta.",
  },
  identifyAs: "Identificar como",
  grading: "Gradación",
  imagesPerCard: "Imágenes por carta",
  pairingWarning: {
    single: {
      title: "Cada imagen se convierte en una carta.",
      text: "Si las imágenes incluyen también los reversos, cada reverso se analiza como otra carta, con sus propias llamadas a la API y su precio. En ese caso elige «Pares anverso + reverso».",
    },
    frontBack: {
      title: "Cada dos imágenes forman una carta.",
      text: "Anversos y reversos se emparejan por nombre (card_front / card_back, card_F / card_B); si no, de dos en dos por orden: anverso, reverso, anverso, reverso. Si solo hay anversos, una de cada dos cartas se tomaría por el reverso de la anterior y se quedaría fuera.",
    },
    odd: "Esta carpeta tiene un número impar de imágenes ({count}): una carta quedaría sin reverso, o los pares están desplazados. Comprueba que no falte ningún lado.",
  },
  conditionScale: "Escala de estado",
  priceStats: "Estadísticas de precios",
  readSlabs: "Leer etiquetas de slabs gradados",
  syncRemote: "Sincronizar con Ximilar Cards Cloud",
  known: {
    title: "Más rápido y más preciso",
    intro:
      "Dile a Ximilar lo que ya sabes de las cartas para que no tenga que averiguarlo. Marca solo lo que sea cierto en todas las imágenes: un valor incorrecto empeora las coincidencias.",
    skipDetection: "Omitir la detección",
    skipDetectionHint:
      "Para imágenes ya recortadas a la carta: cada imagen se envía como la carta en sí, así Ximilar no la busca dentro de la foto.",
    skipDetectionSlab: "Las etiquetas de los slabs se encuentran mediante la detección, así que puede que no se lean.",
    everyCard: {
      tcg: "Todas son cartas coleccionables",
      sport: "Todas son cartas deportivas",
      comics: "Todos son cómics",
      slab: "Todas son slabs gradados",
    },
    cardType: "Tipo de carta",
    sendsCategory: "Envía la categoría «{category}».",
    chooseTypeFirst: "Primero elige un tipo en «Identificar como»; con Detección automática lo decide Ximilar.",
    frontSide: "Anverso",
    frontSideHint:
      "Las imágenes muestran el anverso (los reversos enviados con «anverso y reverso» se marcan como reverso).",
    upright: "En posición correcta",
    uprightHint: "Ninguna carta está girada ni boca abajo. Si no, Ximilar endereza cada carta antes de identificarla.",
    game: "Juego",
    alphabet: "Alfabeto",
    gameNote:
      "El juego limita la búsqueda a sus cartas; el alfabeto (p. ej. japonés para ediciones japonesas) evita que las cartas coincidan con la versión en otro idioma.",
    gameNoAlphabet:
      "Con un juego elegido, Ximilar ya no lee el alfabeto y asume el latino: elígelo para ediciones en otras escrituras.",
    sport: "Deporte",
    sportNote: "Limita la búsqueda a las cartas de ese deporte.",
  },
  subcategory: {
    anyGame: "Cualquier juego",
    anySport: "Cualquier deporte",
    readFromCard: "Ximilar lo lee de la carta",
  },
  alphabets: {
    detect: "Detectar",
    latin: "Latino",
    latinHint: "Inglés, idiomas europeos",
    japanese: "Japonés",
    chinese: "Chino",
    korean: "Coreano",
    russian: "Ruso",
    thai: "Tailandés",
  },
  more: {
    label: "Más opciones",
    summary: "— lo que sabes de las cartas, anverso y reverso, Magic AI, endpoint personalizado",
  },
  bothSides: {
    label: "Identificar por el anverso y el reverso",
    csv: "Usa la columna de imagen del reverso del CSV.",
    paired:
      "Las imágenes llamadas <code>card_F.jpg</code> y <code>card_B.jpg</code> (o front/back) se emparejan por nombre; si no, por orden consecutivo.",
    why: "El reverso se envía a la identificación junto con su anverso: esto ayuda con las cartas deportivas, cuyo reverso muestra el jugador, el año y el número.",
    frontOnly: "Con «{type}», la identificación lee solo el anverso: todos sus reversos son iguales.",
    magicAi: "Magic AI para cartas deportivas",
    magicAiHint:
      "Cuando una carta deportiva no está en la base de datos de Ximilar, un modelo de IA la identifica a partir de sus imágenes. Solo se gastan créditos de API extra cuando se usa.",
    magicAiSportOnly: "Solo se aplica a cartas deportivas.",
    autoNote:
      "La detección automática identifica una carta en una llamada; para estas opciones, una carta deportiva se envía además a Sports ID (una llamada más).",
    customEndpoint: "Endpoint personalizado (opcional)",
    customEndpointHint:
      "Un endpoint de identificación que Ximilar configuró para ti. Recibe la misma petición que el estándar (anverso y reverso si lo elegiste arriba) y sus respuestas se leen como «{type}».",
    customEndpointHintAuto:
      "Un endpoint de identificación que Ximilar configuró para ti. Recibe la misma petición que el estándar (anverso y reverso si lo elegiste arriba) y sus respuestas se leen como el tipo de carta detectado.",
  },
  options: {
    dpiIdentification: "identificación",
    dpiGrading: "gradación",
    tradingCards: "cartas coleccionables",
    sportsCards: "cartas deportivas",
    apiOnly: "solo API",
    multifeedOffHint: "recomendado para cartas",
    multifeedDefault: "Por defecto del driver",
    single: "Una imagen por carta",
    frontBack: "Pares anverso + reverso",
  },
  openSettings: "Abrir Ajustes",
  remote: {
    label: "Continuar una sesión de Cards Cloud (opcional)",
    placeholder: "ID o enlace de la sesión",
    untitled: "Sin título",
    found: { one: "«{name}» · {count} carta", other: "«{name}» · {count} cartas" },
    paste: "Pega el ID de la sesión o su enlace desde la Ximilar App.",
    added: "{found}. Las cartas nuevas se añaden a ella.",
    addedSkips:
      "{found}. Las cartas nuevas se añaden a ella; las imágenes que ya tiene (según el nombre de archivo) se omiten.",
    lookingUp: "Buscándola…",
    hint: "Añade las cartas a una sesión empezada antes, p. ej. en otro ordenador.",
    hintSkips:
      "Añade las cartas a una sesión empezada antes, p. ej. en otro ordenador; las imágenes que ya tiene (según el nombre de archivo) se omiten.",
  },
  task: "Tarea",
  gradeWith: "Gradar con",
  cropWith: "Recortar con",
  crop: {
    folder: "Guardar los recortes en",
    choose: "Elige la carpeta donde se guardan las cartas recortadas.",
    hint: "Archivos con el nombre de las imágenes de la carta; si el nombre ya existe, se añade _2, _3…",
    level: "Igualar los colores y enfocar",
    levelHint: "Desactivado: la carta tal como se escaneó, solo recortada y enderezada.",
    also: "Guardar también las cartas recortadas",
    alsoHint:
      "Cada carta recortada de su imagen y enderezada, como imágenes en una carpeta. Una llamada a la API más por carta.",
    format: "Tipo de archivo",
    formats: {
      jpg: "Pequeño, se abre en todas partes",
      png: "Sin pérdida, archivos más grandes",
      webp: "Tal como lo envía Ximilar: el más pequeño",
      webpCut: "Sin pérdida: nítido, archivos más grandes",
    },
  },
  needsAgents:
    "Activa los agentes de IA, con «Ejecutar y revisar», en Ajustes para que tu agente pueda identificar las cartas.",
  agentNote:
    "Tu agente de IA lee cada carta en sus imágenes: pídele, p. ej. en Claude, que identifique las cartas de esta sesión en Cardloader.",
  agentInstructions: {
    label: "Instrucciones para el agente de IA",
    hint: "Se dan a tu agente con las cartas de esta sesión, después de las de Ajustes › Agentes de IA.",
    placeholder: "p. ej. 2024 Topps Chrome: distingue los refractores Wave, Lava y Shimmer por su fondo.",
  },
  agentHint: "Claude u otro agente conectado por MCP",
  llm: {
    hint: "OpenAI, Claude u OpenRouter, con tu clave de API",
    service: "Servicio",
    noKey: "sin clave de API",
    fromSettings: "{model} (de Ajustes)",
    showModels: "Mostrar los modelos del servicio",
    note: "{service} recibe las imágenes de cada carta por su API, con tu clave, y lee el nombre, la colección, el número y el año. Te cobra por token. Sin precios ni otros candidatos.",
    backHint:
      "Empareja el anverso y el reverso de cada carta y envía ambos: las cartas deportivas llevan el número, el año y la colección en el reverso. Activado por defecto para cartas deportivas. Más tokens por carta.",
    gradeNote:
      "{service} valora cada cara de la carta y Cardloader calcula su nota. Es una estimación a partir de imágenes, no la nota de una empresa de gradación.",
    shared: "Las tareas LLM de esta sesión comparten el servicio y el modelo.",
  },
  whatToDo: "Qué hacer",
  tasks: { identify: "Identificar", prices: "Precios", grade: "Gradar", crop: "Recortar" },
  taskHints: {
    identify: "Nombre, set y número",
    prices: "Por cuánto se vende cada carta",
    grade: "Una nota o el estado",
    crop: "Recortada y enderezada",
  },
  needsIdentify: "Requiere Identificar",
  keepOne: "Una sesión hace al menos una de estas tareas.",
  identifyLocked: "Esta sesión tiene cartas: sigue identificándolas, o sigue sin hacerlo.",
  priceWith: "Precios con",
  priceEngines: {
    ximilar: "Estadísticas de precios de Ximilar",
    ebay: "Anuncios de eBay",
    agent: "Agente de IA (MCP)",
    ebay_local: "Anuncios de eBay + modelo local",
    ebay_agent: "Anuncios de eBay + agente de IA (MCP)",
  },
  priceHints: {
    ximilar: "Vienen con la identificación de Ximilar",
    ebay: "La mediana de los anuncios activos de la carta",
    agent: "Claude u otro agente conectado por MCP",
    ebay_local: "El modelo local se queda con los anuncios que son la carta",
    ebay_agent: "Tu agente revisa los anuncios y sus fotos",
  },
  priceNotes: {
    ximilar: "Los precios de mercado de Ximilar vienen con cada identificación, sin coste adicional.",
    ebay: "Una vez identificada una carta, Cardloader busca sus anuncios activos de precio fijo en eBay con tu keyset de eBay y toma su mediana como precio. Los anuncios se quedan en la carta.",
    agent:
      "Tu agente de IA pone precio a cada carta una vez identificada: pídele, p. ej. en Claude, que ponga precio a las cartas de esta sesión en Cardloader.",
    ebay_local:
      "Una vez identificada una carta, Cardloader busca sus anuncios activos de precio fijo en eBay con tu keyset de eBay. El modelo local lee los títulos y se queda con los que son esta carta (la misma carta, variante y nota; sin lotes), y su mediana pasa a ser el precio. Los anuncios se quedan en la carta, con los descartados en gris.",
    ebay_agent:
      "Una vez identificada una carta, Cardloader busca sus anuncios activos de precio fijo en eBay con tu keyset de eBay y se los pasa a tu agente de IA, con sus fotos y las de la carta. El agente se queda con los anuncios que son esta carta y su mediana pasa a ser el precio: pídele, p. ej. en Claude, que ponga precio a las cartas de esta sesión en Cardloader.",
  },
  needsEbay: "Añade tu keyset de eBay en Ajustes para que Cardloader pueda buscar precios en los anuncios de eBay.",
  needsAgentsPrices:
    "Activa los agentes de IA, con «Ejecutar y revisar», en Ajustes para que tu agente pueda poner precio a las cartas.",
  needsAgentsGrade:
    "Activa los agentes de IA, con «Ejecutar y revisar», en Ajustes para que tu agente pueda gradar las cartas.",
  needsAgentsCrop:
    "Activa los agentes de IA, con «Ejecutar y revisar», en Ajustes para que tu agente pueda recortar las cartas.",
  agentGradeNote:
    "Tu agente de IA valora cada cara de la carta y Cardloader calcula su nota: pídele, p. ej. en Claude, que grade las cartas de esta sesión en Cardloader. Es una estimación a partir de imágenes, no la nota de una empresa de gradación.",
  gradeWhat: "Qué gradar",
  sameModel: "El mismo modelo identifica las cartas.",
  cropNotes: {
    ximilar: "Ximilar recorta cada carta de su escaneo y la endereza: una llamada más a la API por carta.",
    local:
      "El modelo de este ordenador encuentra las esquinas de cada carta y Cardloader la recorta y la endereza. Sin llamadas a la API; lo bien que encaje el recorte depende del modelo.",
    agent:
      "Tu agente de IA encuentra las esquinas de cada carta y Cardloader la recorta y la endereza: pídele, p. ej. en Claude, que recorte las cartas de esta sesión en Cardloader.",
    llm: "{service} encuentra las esquinas de cada carta y Cardloader la recorta y la endereza. Lo bien que encaje el recorte depende del modelo.",
  },
  missing: {
    csv: "Elige el archivo CSV que quieres importar.",
    csvUnreadable: "No se puede leer el archivo CSV.",
  },
};
export default messages;
