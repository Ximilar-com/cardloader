import type { Messages } from "..";
import type en from "../en/cards";

const messages: Messages<typeof en> = {
  title: "Carte",
  total: { one: "<b>{count}</b> carta", other: "<b>{count}</b> carte" },
  intro:
    "Tutte le carte identificate delle tue sessioni su questo computer. Cerca per nome, set, numero, posizione o note.",
  filter: {
    all: "Tutte",
    review: "Da rivedere",
    graded: "Gradate",
    duplicates: "Doppioni",
    agent: "Dall’IA",
  },
  selected: "{count} selezionate",
  accept: "Accetta",
  accepted: { one: "{count} corrispondenza accettata", other: "{count} corrispondenze accettate" },
  unaccept: "Revoca",
  unacceptTitle: "Revoca le accettazioni",
  unaccepted: {
    one: "Accettazione revocata per {count} corrispondenza",
    other: "Accettazione revocata per {count} corrispondenze",
  },
  setLocation: "Imposta posizione…",
  turnUpright: "Raddrizza",
  turnUprightTitle: "Raddrizza le carte che Ximilar ha trovato capovolte, fronte e retro",
  clearSelection: "Annulla la selezione",
  searchPlaceholder: "Nome, set, numero, posizione…",
  search: "Cerca carte",
  showingNewest: "Sono mostrate le {count} più recenti — cerca o filtra per trovare le altre.",
  noMatch: "Nessuna carta corrisponde.",
  empty: "Ancora nessuna carta identificata.",
  goToSessions: "Vai alle sessioni",
  position: "Carta {at} di {count}",
  turned: "Raddrizzata",
  inSession: "Nella sessione “{name}”",
  location: {
    title: { one: "Posizione di {count} carta", other: "Posizione di {count} carte" },
    hint: "Dove sono conservate, ad es. “Scatola 4” o “Raccoglitore 2, pagina 7”. Si può cercare e finisce nell’esportazione CSV.",
    confirm: "Imposta posizione",
    done: { one: "{count} carta ora in {location}", other: "{count} carte ora in {location}" },
  },
  ebay: {
    menu: "Prepara, pubblica o rimuovi le inserzioni eBay delle carte spuntate",
    prepare: "Prepara inserzioni… ({count})",
    publish: "Pubblica… ({count})",
    nothingToPublish: "Nessuna delle carte spuntate ha un’inserzione non pubblicata",
    reschedule: "Cambia inizio… ({count})",
    remove: "Rimuovi da eBay… ({count})",
    removeTitle: {
      one: "Rimuovere questa inserzione da eBay?",
      other: "Rimuovere {count} inserzioni da eBay?",
    },
    removeText:
      "Le inserzioni non pubblicate vengono eliminate; quelle programmate e in vendita terminano. Le carte restano in Cardloader.",
    removeConfirm: "Rimuovi",
  },
  market: {
    title: "Marketplace",
    intro:
      "Ogni carta come la sua inserzione eBay. Fai clic su un titolo, un prezzo o sul nome, set, numero o anno di una carta per cambiarlo; spunta le carte per preparare, aggiornare, pubblicare o rimuovere le loro inserzioni, di qualunque sessione siano.",
    options: "Opzioni dell’inserzione…",
    update: "Aggiorna su eBay ({count})",
    updateTitle: "Invia a eBay le inserzioni spuntate che sono cambiate qui da allora",
  },
};
export default messages;
