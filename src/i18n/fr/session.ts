import type { Messages } from "..";
import type en from "../en/session";

const messages: Messages<typeof en> = {
  backToSessions: "Retour aux sessions",
  grading: "Gradation : {mode}",
  created: "Créée le {date}",
  pause: "Pause",
  resume: "Reprendre",
  stop: "Arrêter",
  run: "Lancer",
  scanMore: "Numériser plus",
  runAgain: "Relancer",
  retryFailed: "Réessayer les échecs ({count})",
  upload: "Envoyer",
  uploadTitle: "Envoyer cette session vers Ximilar Cards Cloud",
  publishOnEbay: "Publier sur eBay",
  publishOnEbayTitle:
    "Publier les annonces préparées : elles seront en ligne sur eBay, maintenant ou au moment de votre choix",
  sellMenu: "Mettre en vente ou exporter les cartes",
  sellExport: "Vendre / Exporter",
  sessionActions: "Actions de la session",
  progress: {
    analysed: "<b>{done}</b> / {total} analysées",
    inProgress: "{count} en cours",
    grading: "{count} en gradation",
    failed: "{count} en échec",
    queued: "{count} en attente",
    left: "~{time} restant",
    totalValue: "Valeur totale {price}",
    apiCalls: { one: "{count} appel API", other: "{count} appels API" },
    apiCallsTitle: "Appels payants à l’API Ximilar utilisés par ces cartes",
    cropping: "{count} en recadrage",
    pricing: "{count} en estimation",
    waitingForAgent: "{count} en attente de l’agent IA",
    tokens: { one: "{count} token", other: "{count} tokens" },
    tokensTitle:
      "Tokens traités par le service LLM pour ces cartes : {input} lus (questions et images), {output} écrits",
  },
  cloud: {
    notSynced: "Cards Cloud : non synchronisée",
    synced: "Cards Cloud : {count} synchronisée(s)",
    waiting: "Cards Cloud : en attente",
    open: "ouvrir",
  },
  follow: "Suivre",
  followTitle: "Garder la carte la plus récente visible",
  tryAgain: "Réessayer",
  checkAgain: "Revérifier",
  bulk: {
    selected: "Sélection : {count}",
    accept: "Accepter",
    acceptTitle: "Accepter les correspondances",
    unaccept: "Annuler l’acceptation",
    unacceptTitle: "Retirer les acceptations",
    setLocation: "Définir l’emplacement…",
    turnUpright: "Remettre à l’endroit",
    turnUprightTitle: "Remettre à l’endroit les cartes que Ximilar a trouvées à l’envers, recto et verso",
    analyseAgain: "Réanalyser",
    analyseAgainTitle: "Analyser à nouveau ces cartes (utilise des appels API)",
    waitUntilFinished: "Attendez la fin de la session",
    delete: "Supprimer…",
    stopToDelete: "Arrêtez la session pour supprimer des cartes",
    clear: "Effacer la sélection",
  },
  toast: {
    accepted: { one: "{count} correspondance acceptée", other: "{count} correspondances acceptées" },
    unaccepted: { one: "{count} acceptation retirée", other: "{count} acceptations retirées" },
    turned: "Remise à l’endroit",
    located: { one: "{count} carte désormais à {location}", other: "{count} cartes désormais à {location}" },
  },
  filter: {
    all: "Toutes {count}",
    review: "À vérifier {count}",
    failed: "Échecs {count}",
    corrected: "Corrigées {count}",
    agent: "Par l’IA {count}",
    acceptAll: "Tout accepter ({count})",
    acceptAllTitle: "Accepter toutes les correspondances de cette liste",
    confirmAll: "Tout confirmer ({count})",
    confirmAllTitle: "Vous avez vérifié le travail de l’agent : les vérifications deviennent les vôtres",
    find: "Trouver une carte…",
    findLabel: "Trouver une carte",
  },
  empty: {
    nothingToReview: "Plus rien à vérifier.",
    noMatch: "Aucune carte ne correspond.",
    showAll: "Afficher toutes les cartes",
    waiting: "En attente de la première carte…",
    noCards: "Aucune carte pour l’instant — appuyez sur Lancer.",
  },
  position: "Carte {n} sur {total}",
  publish: {
    title: "Publier sur eBay ?",
    confirm: { one: "Publier {count} annonce", other: "Publier {count} annonces" },
    text: {
      one: "L’annonce sera mise en ligne sur eBay au prix fixé lors de sa préparation. Les frais d’eBay s’appliquent dès la mise en vente ou la vente.",
      other:
        "{count} annonces seront mises en ligne sur eBay aux prix fixés lors de leur préparation. Les frais d’eBay s’appliquent dès la mise en vente ou la vente.",
    },
    later: "Mettre en ligne plus tard",
    date: "Date",
    time: "Heure",
    laterHint:
      "eBay ne montre pas l’annonce aux acheteurs d’ici là et la met en ligne de lui-même. Le début peut être dans 3 semaines au plus. Pour modifier l’annonce avant, préparez-la de nouveau ici : eBay ne permet pas de modifier sur son site une annonce créée par une application.",
    schedule: { one: "Programmer {count} annonce", other: "Programmer {count} annonces" },
    tooSoon: "Choisissez un moment dans au moins 5 minutes.",
    tooLate: "eBay programme une annonce au plus 3 semaines à l’avance.",
    move: {
      title: {
        one: "Modifier la mise en ligne",
        other: "Modifier la mise en ligne",
      },
      text: {
        one: "L’annonce sera mise en ligne sur eBay au nouveau moment. D’ici là, les acheteurs ne la voient pas.",
        other:
          "{count} annonces seront mises en ligne sur eBay au nouveau moment. D’ici là, les acheteurs ne les voient pas.",
      },
      confirm: "Modifier le début",
    },
  },
  deleteCards: {
    title: { one: "Supprimer cette carte ?", other: "Supprimer {count} cartes ?" },
    text: {
      one: "La carte est retirée de cette session avec ses miniatures ; vos images restent où elles sont, et relancer la session ne la fera pas revenir.",
      other:
        "Les cartes sont retirées de cette session avec leurs miniatures ; vos images restent où elles sont, et relancer la session ne les fera pas revenir.",
    },
    remote: "La copie dans Cards Cloud les conserve.",
  },
  location: {
    title: { one: "Emplacement de {count} carte", other: "Emplacement de {count} cartes" },
    hint: "Où elles sont rangées, p. ex. « Boîte 4 » ou « Classeur 2, page 7 ». C’est consultable par la recherche et inclus dans l’export CSV.",
    confirm: "Définir l’emplacement",
  },
  keys: {
    title: "Raccourcis clavier",
    next: "Carte suivante",
    previous: "Carte précédente",
    accept: "Accepter la correspondance (à nouveau : annuler)",
    select: "Choisir ce candidat",
    edit: "Modifier la carte",
    delete: "Supprimer la carte",
    close: "Fermer la carte",
    shiftClick: "Maj + clic",
    range: "Sélectionner une plage de cartes",
    tip: "Astuce : le filtre « À vérifier » liste les cartes que vous n’avez pas encore acceptées. Appuyez sur A pour en accepter une et passer à la suivante ; triez par Correspondance pour voir d’abord les plus incertaines.",
  },
  ebay: {
    job: {
      drafts: "préparation des annonces",
      publish: "publication",
      refresh: "vérification des annonces",
      remove: "retrait",
      working: "en cours",
      update: "mise à jour des annonces",
    },
    running: "eBay : {job}…",
    runningProgress: "eBay : {job} {done}/{total}…",
    status: "eBay : {status}",
    drafts: { one: "{count} non publiée", other: "{count} non publiées" },
    scheduled: { one: "{count} programmée", other: "{count} programmées" },
    listed: "{count} en ligne",
    sold: "{count} vendue(s)",
    nothingListed: "rien en ligne",
    stop: "Arrêter",
    stopLabel: "Arrêter la tâche eBay",
    check: "Vérifier maintenant les annonces sur eBay",
    checkLabel: "Vérifier les annonces sur eBay",
  },
  title: {
    rename: "Cliquez pour renommer",
    name: "Nom de la session",
  },
  csvExport: {
    title: "Exporter en CSV",
    saveTo: "Enregistrer dans",
    pathPlaceholder: "Choisissez où va le fichier…",
    columns: "Colonnes, dans l’ordre ({count})",
    columnsHint:
      "Déplacez une colonne avec les flèches, retirez-la avec ×, cliquez sur son nom pour lui donner un autre en-tête dans le fichier. Le choix est gardé pour le prochain export.",
    rename: "Renommer {column} dans le fichier",
    renameOk: "OK",
    repeated: "Deux colonnes ont le même en-tête : {headers}.",
    reset: "Toutes, comme d’habitude",
    none: "Aucune",
    noColumns: "Ajoutez au moins une colonne.",
    leaveOut: "Retirer {column}",
    leftOut: "Retirées : cliquez sur l’une pour l’ajouter à la fin",
    add: "Ajouter {column}",
    header: "L’en-tête du fichier",
    export: { one: "Exporter {count} carte", other: "Exporter {count} cartes" },
  },
  actions: {
    exported: {
      one: "{count} carte exportée vers {path}",
      other: "{count} cartes exportées vers {path}",
    },
    listOnEbay: "Mettre en vente sur eBay…",
    listOnEbayTitle: "Créer des annonces eBay pour les cartes identifiées",
    waitUntilFinished: "Attendez la fin de la session",
    exportFor: "Exporter pour {market}…",
    exportCsv: "Exporter en CSV…",
    rename: "Renommer…",
    settings: "Réglages…",
    stopToChangeSettings: "Arrêtez la session pour modifier ses réglages",
    duplicate: "Dupliquer…",
    showScans: "Afficher les numérisations",
    showFolder: "Afficher le dossier",
    compare: "Comparer avec un modèle local…",
    compareTitle: "À quelle fréquence le modèle sur l’appareil lit la même carte que Ximilar",
    delete: "Supprimer…",
    renameTitle: "Renommer la session",
    renameHint: "La copie dans Cards Cloud est aussi renommée.",
    renameConfirm: "Renommer",
    showCrops: "Afficher les cartes détourées",
  },
  deleteSessions: {
    titleOne: "Supprimer la session ?",
    titleMany: "Supprimer {count} sessions ?",
    deleting: "Suppression…",
    textOne: {
      one: "« {name} » et {count} carte analysée seront retirées de cet ordinateur.",
      other: "« {name} » et ses {count} cartes analysées seront retirées de cet ordinateur.",
    },
    textMany: {
      one: "Ces sessions et {count} carte analysée seront retirées de cet ordinateur :",
      other: "Ces sessions et leurs {count} cartes analysées seront retirées de cet ordinateur :",
    },
    thumbnails: "Les miniatures et images de gradation sont supprimées avec elles.",
    scanned:
      "Les images numérisées par cardloader sont aussi supprimées ; les dossiers d’images que vous avez choisis ne sont jamais modifiés.",
    originals: "Vos images originales ne sont jamais modifiées.",
    runningStopped: "Les sessions en cours sont d’abord arrêtées.",
    alsoRemoteOne: "Supprimer aussi la copie dans Cards Cloud",
    alsoRemoteMany: "Supprimer aussi les copies dans Cards Cloud ({count})",
    remoteDeleted:
      "La session distante, ses cartes et ses images sont supprimées pour tout le monde dans l’espace de travail.",
    remoteKept: "Sinon, la copie reste dans Cards Cloud et peut toujours y être consultée.",
  },
  remote: {
    renameTitle: "Renommer la session dans Cards Cloud",
    deleteTitle: "Supprimer la session de Cards Cloud ?",
    untitled: "Sans titre",
    deleteText: {
      one: "« {name} » et {count} carte, avec ses images, sont supprimées de Cards Cloud pour tout le monde dans l’espace de travail. Une session locale d’où elle a été envoyée garde ses cartes ; l’envoyer à nouveau crée une nouvelle session là-bas.",
      other:
        "« {name} » et ses {count} cartes, avec leurs images, sont supprimées de Cards Cloud pour tout le monde dans l’espace de travail. Une session locale d’où elle a été envoyée garde ses cartes ; l’envoyer à nouveau crée une nouvelle session là-bas.",
    },
  },
  addTo: {
    menu: "Ajouter des prix, une évaluation ou des recadrages…",
    menuTitle:
      "Des prix d’eBay ou de votre agent IA, une note ou l’état, ou des images recadrées, pour des cartes déjà identifiées — sans les identifier à nouveau",
    bulk: "Ajouter des prix, une évaluation ou des recadrages…",
    title: "Ajouter des prix, une évaluation ou des recadrages",
    introAll:
      "Chaque carte identifiée de cette session reçoit ce que vous choisissez. Les cartes gardent leur identification et votre vérification, et seul ce que vous ajoutez est exécuté. La session le garde pour les cartes qu’elle recevra ensuite.",
    intro: {
      one: "La carte sélectionnée reçoit ce que vous choisissez. Elle garde son identification et votre vérification, et seul ce que vous ajoutez est exécuté. La session le garde pour les cartes qu’elle recevra ensuite.",
      other:
        "Les {count} cartes sélectionnées reçoivent ce que vous choisissez. Elles gardent leur identification et votre vérification, et seul ce que vous ajoutez est exécuté. La session le garde pour les cartes qu’elle recevra ensuite.",
    },
    ximilarNewOnly: "Nouvelles sessions seulement : les prix de Ximilar viennent avec son identification",
    run: "Ajouter et exécuter",
    started: { one: "Ajout à {count} carte…", other: "Ajout à {count} cartes…" },
    none: "Aucune carte identifiée à compléter : celles en attente, en cours ou non identifiées sont laissées de côté.",
  },
  agentPrompt: {
    identify:
      "Identifie les cartes de la session Cardloader {name} (id {id}) via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    price:
      "Fixe le prix des cartes de la session Cardloader {name} (id {id}) via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    grade:
      "Grade les cartes de la session Cardloader {name} (id {id}) via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    crop: "Recadre les cartes de la session Cardloader {name} (id {id}) via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    identifyPrice:
      "Identifie les cartes de la session Cardloader {name} (id {id}) et fixe leur prix via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    identifyGrade:
      "Identifie et grade les cartes de la session Cardloader {name} (id {id}) via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    identifyCrop:
      "Identifie et recadre les cartes de la session Cardloader {name} (id {id}) via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    priceGrade:
      "Fixe le prix des cartes de la session Cardloader {name} (id {id}) et grade-les via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    priceCrop:
      "Fixe le prix des cartes de la session Cardloader {name} (id {id}) et recadre-les via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    gradeCrop:
      "Grade et recadre les cartes de la session Cardloader {name} (id {id}) via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    identifyPriceGrade:
      "Identifie les cartes de la session Cardloader {name} (id {id}), fixe leur prix et grade-les via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    identifyPriceCrop:
      "Identifie les cartes de la session Cardloader {name} (id {id}), fixe leur prix et recadre-les via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    identifyGradeCrop:
      "Identifie, grade et recadre les cartes de la session Cardloader {name} (id {id}) via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    priceGradeCrop:
      "Fixe le prix des cartes de la session Cardloader {name} (id {id}), grade-les et recadre-les via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    identifyPriceGradeCrop:
      "Identifie les cartes de la session Cardloader {name} (id {id}), fixe leur prix, grade-les et recadre-les via MCP, et continue jusqu’à ce qu’aucune carte ne t’attende.",
    withTitles: "{prompt} Rédige aussi le titre de l’annonce de chaque carte.",
    copy: "Copier le prompt",
  },
  agentGrading: {
    one: "<b>{count} carte</b> attend que votre agent IA la grade. Demandez-lui, p. ex. dans Claude : « {prompt} »",
    other:
      "<b>{count} cartes</b> attendent que votre agent IA les grade. Demandez-lui, p. ex. dans Claude : « {prompt} »",
  },
  agentCropping: {
    one: "<b>{count} carte</b> attend que votre agent IA trouve ses coins. Demandez-lui, p. ex. dans Claude : « {prompt} »",
    other:
      "<b>{count} cartes</b> attendent que votre agent IA trouve leurs coins. Demandez-lui, p. ex. dans Claude : « {prompt} »",
  },
  agentPricing: {
    one: "<b>{count} carte</b> attend le prix de votre agent IA. Demandez-lui, p. ex. dans Claude : « {prompt} »",
    other:
      "<b>{count} cartes</b> attendent les prix de votre agent IA. Demandez-lui, p. ex. dans Claude : « {prompt} »",
  },
  agentWaiting: {
    one: "<b>{count} carte</b> attend votre agent IA. Demandez-lui, p. ex. dans Claude : « {prompt} »",
    other: "<b>{count} cartes</b> attendent votre agent IA. Demandez-lui, p. ex. dans Claude : « {prompt} »",
  },
};
export default messages;
