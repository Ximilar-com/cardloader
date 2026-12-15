import type { Messages } from "..";
import type en from "../en/ebay";

const messages: Messages<typeof en> = {
  status: {
    draft: "Non pubblicata",
    scheduled: "Programmata",
    listed: "In vendita",
    sold: "Venduta",
    ended: "Terminata",
  },
  badge: {
    draft: "eBay: non pubblicata",
    scheduled: "eBay: programmata per il {when}",
    listed: "eBay: in vendita",
    sold: "eBay: venduta",
    ended: "eBay: terminata",
  },
  section: {
    notOnEbay: "Non su eBay",
    listing: "Inserzione {id}",
    draftNote: "Non ancora sul sito di eBay: eBay mostra un’inserzione una volta pubblicata.",
    scheduledNote: "Va online il {when}. Fino ad allora gli acquirenti non la vedono.",
    publish: "Pubblica",
    reschedule: "Cambia inizio",
    endListing: "Termina inserzione",
    remove: "Rimuovi da eBay",
  },
  list: {
    title: "Metti in vendita su eBay",
    connectFirst: "Prima collega il tuo account eBay.",
    policiesFirst: "Prima scegli le regole di spedizione, pagamento e reso e da dove partono le carte.",
    total: "{cards} · {total}",
    withoutPrice: { one: "{count} senza prezzo", other: "{count} senza prezzo" },
    starting: "Avvio…",
    createDrafts: { one: "Prepara {count} inserzione", other: "Prepara {count} inserzioni" },
    intro:
      "Ogni carta viene salvata su {site} come un’inserzione non pubblicata, con le sue foto, a prezzo fisso in {currency}. eBay non la mostra da nessuna parte finché non è pubblicata, nemmeno tra le tue bozze: controlla le inserzioni qui, poi pubblicale dalla sessione. Si usa il prezzo della carta quando è in {currency}.",
    introSandbox:
      "Ogni carta viene salvata nella sandbox di eBay ({site}) come un’inserzione non pubblicata, con le sue foto, a prezzo fisso in {currency}. eBay non la mostra da nessuna parte finché non è pubblicata, nemmeno tra le tue bozze: controlla le inserzioni qui, poi pubblicale dalla sessione. Si usa il prezzo della carta quando è in {currency}.",
    condition: "Condizione delle carte non gradate",
    gradedNote: "Le carte in uno slab gradato vengono messe in vendita con l’ente di gradazione e il voto.",
    loadingCards: "Caricamento carte…",
    noCards: "Ancora nessuna carta identificata in questa sessione.",
  },
  note: {
    sold: "Venduta su eBay",
    live: "In vendita su eBay — un nuovo prezzo si applica all’inserzione · {note}",
    draft: "Già su eBay, non pubblicata — rimetterla in vendita aggiorna l’inserzione · {note}",
    scheduled: "Già programmata su eBay — rimetterla in vendita aggiorna l’inserzione · {note}",
    elsewhere: "Su {site}: rimuovila da lì per metterla in vendita qui",
  },
};
export default messages;
