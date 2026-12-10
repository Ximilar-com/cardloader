import type { Messages } from "..";
import type en from "../en/wizard";

const messages: Messages<typeof en> = {
  title: "Configurer Cardloader",
  progress: "Étape {step} sur {steps} · vous pourrez tout modifier plus tard dans Réglages",
  alwaysIncluded: "Toujours inclus",
  language: {
    title: "Choisissez votre langue",
    text: "Cardloader l’utilisera désormais.",
  },
  interests: {
    title: "Qu’allez-vous numériser ?",
    text: "Cochez tout ce que vous collectionnez.",
    tcg: "Jeux de cartes à collectionner",
    tcgHint: "Pokémon, Magic, Yu-Gi-Oh!, One Piece, Lorcana…",
    sport: "Cartes de sport",
    sportHint: "Baseball, basket, football américain, hockey, football…",
    comics: "Comics",
    comicsHint: "Comics, magazines et mangas",
  },
  games: {
    title: "Quels jeux ?",
    text: "Choisissez-en un et chaque nouvelle session y sera réglée, pour que Ximilar ne cherche que dans ce jeu. Choisissez-en plusieurs, ou aucun, pour choisir à chaque session.",
  },
  goals: {
    title: "Que doivent inclure les résultats ?",
    text: "Cochez tout ce dont vous avez besoin.",
    identification: "Identification",
    identificationHint: "Nom, set et numéro de chaque carte",
    grading: "Gradation",
    gradingHint: "Une note complète : coins, bords, surface et centrage",
    condition: "État",
    conditionHint: "Un état rapide, p. ex. Near Mint, pour les annonces",
    prices: "Prix",
    pricesHint: "Prix du marché de chaque carte",
    crops: "Cartes détourées",
    cropsHint: "Chaque carte détourée et redressée, enregistrée dans un dossier",
  },
  sources: {
    title: "D’où viennent vos cartes ?",
    text: "Cochez tout ce que vous utilisez. Nouvelle session présélectionne la première de vos options, dans l’ordre de cette liste.",
    scanner: "Scanner",
    scannerHint: "Un scanner de documents avec chargeur, p. ex. RICOH fi-8170",
    folder: "Dossier",
    folderHint: "Photos ou numérisations déjà sur cet ordinateur",
    watchFolder: "Dossier surveillé",
    watchFolderHint: "Les cartes sont analysées dès que de nouvelles images arrivent dans un dossier",
    csv: "Fichier CSV",
    csvHint: "Une liste de cartes ou de chemins d’images",
  },
  engine: {
    title: "Qu’est-ce qui doit identifier les cartes ?",
    ximilar: "API Ximilar",
    ximilarHint: "Identification précise, prix et gradation. Nécessite un jeton API et Internet.",
    local: "Modèle IA local",
    localHint:
      "Fonctionne sur cet ordinateur, hors ligne et gratuitement. Lit le nom, le numéro et le set et estime l’état ; moins précis.",
    token: "Jeton API",
    tokenSaved: "Déjà enregistré, laissez vide pour le conserver",
    tokenPaste: "Collez votre jeton",
    tokenHelp:
      "Vous le trouverez dans l’<link>Ximilar App</link>, sous votre profil. Vous pourrez l’ajouter plus tard dans Réglages. Pas encore de compte ? <signup>Inscrivez-vous</signup> – Collectibles Recognition nécessite le plan Business ou un essai.",
    pricesNeedApi:
      "Les prix de Ximilar ne viennent qu’avec son identification : avec le modèle local, prenez les prix des annonces eBay (vos clés eBay dans les Réglages).",
    roughGrades:
      "Les notes et états du modèle local sont des estimations grossières d’un petit modèle, pas celles d’un gradeur.",
    cropsNeedApi:
      "Les images recadrées sont faites par l’API Ximilar (ajoutez votre jeton dans les Réglages), sauf si vous choisissez le modèle local dans l’onglet Recadrer de Nouvelle session.",
    gradeTitle: "Qu’est-ce qui doit grader les cartes ?",
  },
  task: {
    title: "Que doit faire Cardloader de vos cartes ?",
    text: "Les nouvelles sessions partent de ce choix ; vous pouvez le changer pour chaque session.",
    identify: "Les identifier",
    identifyHint: "Nom, extension, numéro et prix de chaque carte, et une note si vous voulez",
    grade: "Seulement les grader",
    gradeHint: "Une note complète de chaque carte (coins, bords, surface, centrage), sans l’identifier",
    condition: "Seulement leur état",
    conditionHint: "L’état de chaque carte, p. ex. Near Mint, pour les annonces, sans l’identifier",
    crop: "Seulement les détourer",
    cropHint: "Chaque carte détourée de son image et redressée, enregistrée comme image dans un dossier",
  },
  token: {
    title: "Connecter l’API Ximilar",
    text: "Le détourage passe par l’API Ximilar : il faut un jeton d’API et internet.",
  },
};
export default messages;
