import type { Messages } from "..";
import type en from "../en/newSession";

const messages: Messages<typeof en> = {
  title: {
    new: "Nouvelle session",
    edit: "Réglages de la session",
    duplicate: "Dupliquer la session",
  },
  copyName: "{name} (copie)",
  importing: "Importation…",
  import: "Importer",
  create: "Créer",
  importAndRun: "Importer et lancer",
  importAndRunTitle: "Importer, puis analyser les images et envoyer selon les réglages ci-dessous",
  createAndRun: "Créer et lancer",
  needsToken: "Définissez votre jeton API Ximilar dans Réglages avant de lancer une session.",
  needsModel: "Téléchargez un modèle local dans Réglages avant de lancer cette session.",
  needsLlmKey: "Ajoutez votre clé API {service} dans Réglages avant de lancer cette session.",
  editNote:
    "Les modifications s’appliquent aux cartes analysées à partir de maintenant. Les cartes déjà analysées gardent leurs résultats ; utilisez <b>Dupliquer</b> pour analyser à nouveau la même source avec d’autres réglages.",
  name: "Nom",
  source: "Source",
  sources: {
    folder: "Analyser les images d’un dossier",
    watch_folder: "Analyser les images à mesure qu’une autre app les enregistre",
    scanner: "Numériser une pile de cartes (p. ex. fi-8170)",
    csv: "Importer des cartes ou des chemins d’images depuis un tableur",
  },
  browse: "Parcourir",
  csv: {
    label: "Fichier CSV",
    help: "Une carte par ligne. Les lignes avec un nom de carte (et set, numéro, prix, note…) sont importées comme cartes identifiées ; les lignes avec seulement un chemin d’image sont analysées. Un export CSV de cardloader se réimporte tel quel.",
    reanalyze: "Analyser à nouveau les images des {count} lignes identifiées",
    summary: "<b>{rows}</b> : {cards} à importer, {images} à analyser.",
    summarySkipped: "<b>{rows}</b> : {cards} à importer, {images} à analyser, {skipped} vides ignorées.",
    rows: { one: "{count} ligne", other: "{count} lignes" },
    identifiedCards: { one: "{count} carte identifiée", other: "{count} cartes identifiées" },
    images: { one: "{count} image", other: "{count} images" },
    missingImages: {
      one: "{count} ligne pointe vers des images manquantes.",
      other: "{count} lignes pointent vers des images manquantes.",
    },
    columns: "Colonnes : {columns}",
  },
  folder: {
    label: "Dossier",
    chooseWatch: "Choisissez le dossier où votre app de numérisation enregistre les images.",
    choose: "Choisissez le dossier contenant les images de vos cartes.",
    noImages: "Aucune image dans ce dossier (JPEG, PNG, WebP, TIFF ou BMP).",
    found: { one: "{count} image trouvée", other: "{count} images trouvées" },
    foundWatching: {
      one: "{count} image trouvée — les nouvelles images seront prises en compte pendant la session",
      other: "{count} images trouvées — les nouvelles images seront prises en compte pendant la session",
    },
  },
  cost: {
    local: "identifiées sur cet ordinateur, sans appel API",
    calls: { one: "environ {count} appel API", other: "environ {count} appels API" },
    callsCloud: {
      one: "environ {count} appel API pour Cards Cloud",
      other: "environ {count} appels API pour Cards Cloud",
    },
    callsMagicAi: {
      one: "environ {count} appel API (Magic AI peut en ajouter)",
      other: "environ {count} appels API (Magic AI peut en ajouter)",
    },
    localGrade: "gradées sur cet ordinateur, sans appel API",
    agentGrade: "gradées par votre agent IA, sans appel API",
    none: "sans appel API",
    agent: "identifiées par votre agent IA, sans appel API",
    llm: "aucun appel API Ximilar ; {service} facture les tokens",
    callsLlm: {
      one: "environ {count} appel API Ximilar, plus les tokens de {service}",
      other: "environ {count} appels API Ximilar, plus les tokens de {service}",
    },
  },
  scanner: {
    label: "Scanner",
    searching: "Recherche…",
    noneFound: "Aucun scanner trouvé",
    resolution: "Résolution",
    dpiWhenNotGrading: "300 dpi sans gradation.",
    sides: "Faces",
    duplex: "Recto + verso",
    frontOnly: "Recto seul",
    multifeed: "Détection de double alimentation",
    shared: "Ce sont vos réglages du scanner : les modifier ici les modifie pour toutes les sessions de numérisation.",
  },
  identifyWith: "Identifier avec",
  model: "Modèle",
  noModel: "Aucun modèle téléchargé",
  notDownloaded: "non téléchargé",
  localNote:
    "Fonctionne sur cet ordinateur : lit le nom, le numéro de collection et l’année imprimés sur chaque carte, et estime les notes et l’état. Pas de prix ni d’autres candidats.",
  localBack: {
    label: "Utiliser le recto et le verso pour l’identification",
    hint: "Associe le recto et le verso de chaque carte et montre les deux au modèle : les cartes de sport impriment le numéro, l’année et la série au dos. Activé par défaut pour les cartes de sport. Environ deux fois plus long par carte.",
  },
  writeTitles: {
    label: "Générer des titres d’annonce optimisés (80 caractères au plus)",
    agentHint:
      "Votre agent IA rédige aussi le titre de l’annonce de chaque carte, avec ce que cherchent les acheteurs : la parallèle et sa couleur, l’autographe, le numéro de série, RC. Il est enregistré avec la carte, et eBay, Whatnot, Shopify et l’export CSV l’utilisent.",
    localHint:
      "Le modèle regarde chaque carte une fois de plus et rédige le titre de son annonce, avec la parallèle, l’autographe, le numéro de série ou RC s’il les voit. Il est enregistré avec la carte, et eBay, Whatnot, Shopify et l’export CSV l’utilisent. Environ deux fois plus long par carte.",
    needsModel:
      "Les petits modèles LFM ne le peuvent pas : ils inventent des numéros de série et des notes. Choisissez ci-dessus un modèle Qwen3.5 ou Gemma 4.",
    templateMakes:
      "Le modèle de titre choisi ci-dessous forme exactement les titres, d’après ce que lit votre agent. Choisissez Par défaut pour que l’agent les rédige.",
    llmHint:
      "{service} rédige aussi le titre de l’annonce de chaque carte, avec ce que cherchent les acheteurs : la parallèle et sa couleur, l’autographe, le numéro de série, RC. Il est enregistré avec la carte, et eBay, Whatnot, Shopify et l’export CSV l’utilisent.",
    llmTemplateMakes:
      "Le modèle de titre choisi ci-dessous forme exactement les titres, d’après ce que lit {service}. Choisissez Par défaut pour que {service} les rédige.",
  },
  titleTemplate: {
    label: "Modèle de titre",
    default: "Par défaut",
    defaultHint: "le premier qui s’applique à la carte",
    usual: "Titre habituel",
    usualHint: "sans modèle",
    agentNote: "Votre agent garde cet ordre et vos propres mots, et ajoute ce qui manque.",
    localNote: "Le modèle local rédige lui-même les titres. Ce modèle de titre forme ceux qu’il ne peut pas rédiger.",
    exactNote: "Le modèle de titre est suivi exactement, avec les détails que le modèle local voit sur la carte.",
    llmNote: "{service} garde cet ordre et vos propres mots, et ajoute ce qui manque.",
  },
  identifyAs: "Identifier comme",
  grading: "Gradation",
  imagesPerCard: "Images par carte",
  pairingWarning: {
    single: {
      title: "Chaque image devient une carte.",
      text: "Si les images comprennent aussi les versos, chaque verso est analysé comme une autre carte, avec ses propres appels API et son prix. Choisissez alors « Paires recto + verso ».",
    },
    frontBack: {
      title: "Deux images forment une carte.",
      text: "Rectos et versos sont appariés par nom (card_front / card_back, card_F / card_B), sinon deux par deux dans l’ordre : recto, verso, recto, verso. S’il n’y a que des rectos, une carte sur deux serait prise pour le verso de la précédente et laissée de côté.",
    },
    odd: "Ce dossier contient un nombre impair d’images ({count}) : une carte resterait sans verso, ou les paires sont décalées. Vérifiez qu’aucun côté ne manque.",
  },
  conditionScale: "Échelle d’état",
  priceStats: "Statistiques de prix",
  readSlabs: "Lire les étiquettes des slabs gradés",
  syncRemote: "Synchroniser avec Ximilar Cards Cloud",
  known: {
    title: "Plus rapide et plus précis",
    intro:
      "Indiquez à Ximilar ce que vous savez déjà des cartes, pour qu’il n’ait pas à le déduire. Ne cochez que ce qui est vrai pour chaque image : une valeur fausse dégrade les correspondances.",
    skipDetection: "Ignorer la détection",
    skipDetectionHint:
      "Pour les images déjà recadrées sur la carte : chaque image est envoyée comme la carte elle-même, Ximilar ne la cherche donc pas dans l’image.",
    skipDetectionSlab: "Les étiquettes des slabs sont trouvées par la détection : elles risquent de ne pas être lues.",
    everyCard: {
      tcg: "Chaque carte est une carte à collectionner",
      sport: "Chaque carte est une carte de sport",
      comics: "Chaque carte est un comic",
      slab: "Chaque carte est un slab gradé",
    },
    cardType: "Type de carte",
    sendsCategory: "Envoie la catégorie « {category} ».",
    chooseTypeFirst: "Choisissez d’abord un type dans « Identifier comme » ; Détection auto laisse Ximilar décider.",
    frontSide: "Recto",
    frontSideHint:
      "Les images montrent le recto (les versos envoyés avec « le recto et le verso » sont marqués comme verso).",
    upright: "À l’endroit",
    uprightHint:
      "Aucune carte n’est tournée ni à l’envers. Sinon, Ximilar remet chaque carte à l’endroit avant de l’identifier.",
    game: "Jeu",
    alphabet: "Alphabet",
    gameNote:
      "Le jeu limite la recherche à ses cartes ; l’alphabet (p. ex. japonais pour les impressions japonaises) évite qu’une carte corresponde à sa version dans une autre langue.",
    gameNoAlphabet:
      "Quand un jeu est choisi, Ximilar ne lit plus l’alphabet et suppose le latin : choisissez-le pour les impressions dans d’autres écritures.",
    sport: "Sport",
    sportNote: "Limite la recherche aux cartes de ce sport.",
  },
  subcategory: {
    anyGame: "Tous les jeux",
    anySport: "Tous les sports",
    readFromCard: "Ximilar le lit sur la carte",
  },
  alphabets: {
    detect: "Détecter",
    latin: "Latin",
    latinHint: "anglais, langues européennes",
    japanese: "Japonais",
    chinese: "Chinois",
    korean: "Coréen",
    russian: "Russe",
    thai: "Thaï",
  },
  more: {
    label: "Plus d’options",
    summary: "— ce que vous savez des cartes, recto et verso, Magic AI, endpoint personnalisé",
  },
  bothSides: {
    label: "Identifier à partir du recto et du verso",
    csv: "Utilise la colonne d’image du verso du CSV.",
    paired:
      "Les images nommées <code>card_F.jpg</code> et <code>card_B.jpg</code> (ou front/back) sont associées par nom, sinon les images consécutives.",
    why: "Le verso est envoyé à la reconnaissance avec son recto — cela aide pour les cartes de sport, dont le verso indique le joueur, l’année et le numéro.",
    frontOnly: "L’identification « {type} » ne lit que le recto : leurs versos se ressemblent tous.",
    magicAi: "Magic AI pour les cartes de sport",
    magicAiHint:
      "Quand une carte de sport n’est pas dans la base de Ximilar, un modèle d’IA l’identifie à partir de ses images. Des crédits API supplémentaires ne sont utilisés que lorsqu’il intervient.",
    magicAiSportOnly: "Ne s’applique qu’aux cartes de sport.",
    autoNote:
      "Détection auto identifie une carte en un appel ; une carte de sport est ensuite aussi envoyée à Sports ID pour ces options (un appel de plus).",
    customEndpoint: "Endpoint personnalisé (facultatif)",
    customEndpointHint:
      "Un endpoint de reconnaissance que Ximilar a configuré pour vous. Il reçoit la même requête que l’endpoint standard (recto et verso si choisi ci-dessus), et ses réponses sont lues comme « {type} ».",
    customEndpointHintAuto:
      "Un endpoint de reconnaissance que Ximilar a configuré pour vous. Il reçoit la même requête que l’endpoint standard (recto et verso si choisi ci-dessus), et ses réponses sont lues comme le type de carte détecté.",
  },
  options: {
    dpiIdentification: "identification",
    dpiGrading: "gradation",
    tradingCards: "cartes à collectionner",
    sportsCards: "cartes de sport",
    apiOnly: "API uniquement",
    multifeedOffHint: "recommandé pour les cartes",
    multifeedDefault: "Par défaut du pilote",
    single: "Une image par carte",
    frontBack: "Paires recto + verso",
  },
  openSettings: "Ouvrir les réglages",
  remote: {
    label: "Poursuivre une session Cards Cloud (facultatif)",
    placeholder: "ID ou lien de la session",
    untitled: "Sans titre",
    found: { one: "« {name} » · {count} carte", other: "« {name} » · {count} cartes" },
    paste: "Collez l’ID de la session ou son lien depuis la Ximilar App.",
    added: "{found}. Les nouvelles cartes y sont ajoutées.",
    addedSkips:
      "{found}. Les nouvelles cartes y sont ajoutées ; les images qu’elle contient déjà (reconnues par nom de fichier) sont ignorées.",
    lookingUp: "Recherche…",
    hint: "Ajoute les cartes à une session commencée plus tôt, p. ex. sur un autre ordinateur.",
    hintSkips:
      "Ajoute les cartes à une session commencée plus tôt, p. ex. sur un autre ordinateur ; les images qu’elle contient déjà (reconnues par nom de fichier) sont ignorées.",
  },
  task: "Tâche",
  gradeWith: "Grader avec",
  cropWith: "Recadrer avec",
  crop: {
    folder: "Enregistrer les recadrages dans",
    choose: "Choisissez le dossier où enregistrer les cartes détourées.",
    hint: "Des fichiers nommés d’après les images de la carte ; un nom déjà pris reçoit _2, _3…",
    level: "Équilibrer les couleurs et accentuer la netteté",
    levelHint: "Désactivé : la carte telle que numérisée, seulement détourée et redressée.",
    also: "Enregistrer aussi les cartes détourées",
    alsoHint:
      "Chaque carte détourée de son image et redressée, en images dans un dossier. Un appel API de plus par carte.",
    format: "Type de fichier",
    formats: {
      jpg: "Léger, s’ouvre partout",
      png: "Sans perte, fichiers plus lourds",
      webp: "Tel que Ximilar l’envoie : le plus léger",
      webpCut: "Sans perte : net, fichiers plus lourds",
    },
  },
  needsAgents:
    "Activez les agents IA, avec « Lancer et vérifier », dans les Réglages pour que votre agent puisse identifier les cartes.",
  agentNote:
    "Votre agent IA lit chaque carte d’après ses images : demandez-lui, p. ex. dans Claude, d’identifier les cartes de cette session dans Cardloader.",
  agentInstructions: {
    label: "Instructions pour l’agent IA",
    hint: "Données à votre agent avec les cartes de cette session, après celles de Réglages › Agents IA.",
    placeholder: "p. ex. 2024 Topps Chrome : distingue les réfracteurs Wave, Lava et Shimmer par leur fond.",
  },
  agentHint: "Claude ou un autre agent connecté par MCP",
  llm: {
    hint: "OpenAI, Claude ou OpenRouter, avec votre clé API",
    service: "Service",
    noKey: "pas de clé API",
    fromSettings: "{model} (des Réglages)",
    showModels: "Afficher les modèles du service",
    note: "{service} reçoit les images de chaque carte par son API, avec votre clé, et lit le nom, la série, le numéro et l’année. Il vous facture au token. Pas de prix ni d’autres candidats.",
    backHint:
      "Associe le recto et le verso de chaque carte et envoie les deux : les cartes de sport impriment le numéro, l’année et la série au dos. Activé par défaut pour les cartes de sport. Plus de tokens par carte.",
    gradeNote:
      "{service} évalue chaque face de la carte, puis Cardloader en calcule la note. C’est une estimation d’après des images, pas la note d’une société de gradation.",
    shared: "Les tâches LLM de cette session partagent le service et le modèle.",
  },
  whatToDo: "Que faire",
  tasks: { identify: "Identifier", prices: "Prix", grade: "Grader", crop: "Recadrer" },
  taskHints: {
    identify: "Nom, extension et numéro",
    prices: "Le prix de vente de chaque carte",
    grade: "Une note ou l’état",
    crop: "Détourée et redressée",
  },
  needsIdentify: "Nécessite Identifier",
  keepOne: "Une session fait au moins l’une de ces tâches.",
  identifyLocked: "Cette session a des cartes : elle continue de les identifier, ou de ne pas le faire.",
  priceWith: "Prix avec",
  priceEngines: {
    ximilar: "Statistiques de prix Ximilar",
    ebay: "Annonces eBay",
    agent: "Agent IA (MCP)",
    ebay_local: "Annonces eBay + modèle local",
    ebay_agent: "Annonces eBay + agent IA (MCP)",
  },
  priceHints: {
    ximilar: "Fournies avec l’identification Ximilar",
    ebay: "La médiane des annonces actives de la carte",
    agent: "Claude ou un autre agent connecté par MCP",
    ebay_local: "Le modèle local garde les annonces qui sont la carte",
    ebay_agent: "Votre agent vérifie les annonces et leurs photos",
  },
  priceNotes: {
    ximilar: "Les prix du marché de Ximilar sont fournis avec chaque identification, sans coût supplémentaire.",
    ebay: "Une fois une carte identifiée, Cardloader cherche ses annonces eBay actives à prix fixe avec votre keyset eBay et prend leur médiane comme prix. Les annonces restent sur la carte.",
    agent:
      "Votre agent IA fixe le prix de chaque carte une fois identifiée : demandez-lui, p. ex. dans Claude, de fixer le prix des cartes de cette session dans Cardloader.",
    ebay_local:
      "Une fois une carte identifiée, Cardloader cherche ses annonces eBay actives à prix fixe avec votre keyset eBay. Le modèle local lit les titres et garde celles qui sont cette carte (la même carte, variante et note ; pas de lots), et leur médiane devient son prix. Les annonces restent sur la carte, celles écartées en gris.",
    ebay_agent:
      "Une fois une carte identifiée, Cardloader cherche ses annonces eBay actives à prix fixe avec votre keyset eBay et les remet à votre agent IA, avec leurs photos et celles de la carte. L’agent garde les annonces qui sont cette carte et leur médiane devient son prix : demandez-lui, p. ex. dans Claude, de fixer le prix des cartes de cette session dans Cardloader.",
  },
  needsEbay:
    "Ajoutez votre keyset eBay dans les Réglages pour que Cardloader puisse chercher les prix dans les annonces eBay.",
  needsAgentsPrices:
    "Activez les agents IA, avec « Lancer et vérifier », dans les Réglages pour que votre agent puisse fixer le prix des cartes.",
  needsAgentsGrade:
    "Activez les agents IA, avec « Lancer et vérifier », dans les Réglages pour que votre agent puisse grader les cartes.",
  needsAgentsCrop:
    "Activez les agents IA, avec « Lancer et vérifier », dans les Réglages pour que votre agent puisse recadrer les cartes.",
  agentGradeNote:
    "Votre agent IA évalue chaque face de la carte, puis Cardloader en calcule la note : demandez-lui, p. ex. dans Claude, de grader les cartes de cette session dans Cardloader. C’est une estimation d’après des images, pas la note d’une société de gradation.",
  gradeWhat: "Que grader",
  sameModel: "Le même modèle identifie les cartes.",
  cropNotes: {
    ximilar: "Ximilar détoure chaque carte dans son scan et la redresse : un appel API de plus par carte.",
    local:
      "Le modèle de cet ordinateur trouve les coins de chaque carte, puis Cardloader la détoure et la redresse. Aucun appel API ; la précision du recadrage dépend du modèle.",
    agent:
      "Votre agent IA trouve les coins de chaque carte, puis Cardloader la détoure et la redresse : demandez-lui, p. ex. dans Claude, de recadrer les cartes de cette session dans Cardloader.",
    llm: "{service} trouve les coins de chaque carte, puis Cardloader la détoure et la redresse. La précision du recadrage dépend du modèle.",
  },
  missing: {
    csv: "Choisissez le fichier CSV à importer.",
    csvUnreadable: "Le fichier CSV ne peut pas être lu.",
  },
};
export default messages;
