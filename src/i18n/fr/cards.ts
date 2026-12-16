import type { Messages } from "..";
import type en from "../en/cards";

const messages: Messages<typeof en> = {
  title: "Cartes",
  total: { one: "<b>{count}</b> carte", other: "<b>{count}</b> cartes" },
  intro:
    "Toutes les cartes identifiées de vos sessions sur cet ordinateur. Recherchez par nom, set, numéro, emplacement ou notes.",
  filter: {
    all: "Toutes",
    review: "À vérifier",
    graded: "Gradées",
    duplicates: "Doublons",
    agent: "Par l’IA",
  },
  selected: "Sélection : {count}",
  accept: "Accepter",
  accepted: { one: "{count} correspondance acceptée", other: "{count} correspondances acceptées" },
  unaccept: "Annuler l’acceptation",
  unacceptTitle: "Retirer les acceptations",
  unaccepted: { one: "{count} acceptation retirée", other: "{count} acceptations retirées" },
  setLocation: "Définir l’emplacement…",
  turnUpright: "Remettre à l’endroit",
  turnUprightTitle: "Remettre à l’endroit les cartes que Ximilar a trouvées à l’envers, recto et verso",
  clearSelection: "Effacer la sélection",
  searchPlaceholder: "Nom, set, numéro, emplacement…",
  search: "Rechercher des cartes",
  showingNewest: "Affichage des {count} plus récentes — recherchez ou filtrez pour trouver les autres.",
  noMatch: "Aucune carte ne correspond.",
  empty: "Aucune carte identifiée pour l’instant.",
  goToSessions: "Aller aux sessions",
  position: "Carte {at} sur {count}",
  turned: "Remise à l’endroit",
  inSession: "Dans la session « {name} »",
  location: {
    title: { one: "Emplacement de {count} carte", other: "Emplacement de {count} cartes" },
    hint: "Où elles sont rangées, p. ex. « Boîte 4 » ou « Classeur 2, page 7 ». C’est consultable par la recherche et inclus dans l’export CSV.",
    confirm: "Définir l’emplacement",
    done: { one: "{count} carte désormais à {location}", other: "{count} cartes désormais à {location}" },
  },
  ebay: {
    menu: "Préparer, publier ou retirer les annonces eBay des cartes cochées",
    prepare: "Préparer les annonces… ({count})",
    publish: "Publier… ({count})",
    nothingToPublish: "Aucune des cartes cochées n’a d’annonce non publiée",
    reschedule: "Modifier le début… ({count})",
    remove: "Retirer d’eBay… ({count})",
    removeTitle: {
      one: "Retirer cette annonce d’eBay ?",
      other: "Retirer {count} annonces d’eBay ?",
    },
    removeText:
      "Les annonces non publiées sont supprimées ; les annonces programmées et en ligne prennent fin. Les cartes restent dans Cardloader.",
    removeConfirm: "Retirer",
  },
  market: {
    title: "Places de marché",
    intro:
      "Chaque carte comme son annonce eBay. Cliquez sur un titre, un prix ou sur le nom, la série, le numéro ou l’année d’une carte pour le modifier ; cochez des cartes pour préparer, mettre à jour, publier ou retirer leurs annonces, quelles que soient leurs sessions.",
    options: "Options de l’annonce…",
    update: "Mettre à jour sur eBay ({count})",
    updateTitle: "Envoie à eBay les annonces cochées modifiées ici depuis",
  },
};
export default messages;
