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
      "Ogni carta viene salvata su {site} come un’inserzione non pubblicata, con le sue foto, a prezzo fisso in {currency}. eBay non la mostra da nessuna parte finché non è pubblicata, nemmeno tra le tue bozze: controlla le inserzioni qui, poi pubblicale dalla sessione o dalla pagina Marketplace. Si usa il prezzo della carta quando è in {currency}.",
    introSandbox:
      "Ogni carta viene salvata nella sandbox di eBay ({site}) come un’inserzione non pubblicata, con le sue foto, a prezzo fisso in {currency}. eBay non la mostra da nessuna parte finché non è pubblicata, nemmeno tra le tue bozze: controlla le inserzioni qui, poi pubblicale dalla sessione o dalla pagina Marketplace. Si usa il prezzo della carta quando è in {currency}.",
    condition: "Condizione delle carte non gradate",
    gradedNote: "Le carte in uno slab gradato vengono messe in vendita con l’ente di gradazione e il voto.",
    loadingCards: "Caricamento carte…",
    noCards: "Ancora nessuna carta identificata in questa sessione.",
    conditionOwn: "Quella di ogni carta",
    conditionOwnHint: "quella scelta nelle opzioni della sua inserzione, altrimenti Near Mint or better",
  },
  note: {
    sold: "Venduta su eBay",
    live: "In vendita su eBay — un nuovo prezzo si applica all’inserzione · {note}",
    draft: "Già su eBay, non pubblicata — rimetterla in vendita aggiorna l’inserzione · {note}",
    scheduled: "Già programmata su eBay — rimetterla in vendita aggiorna l’inserzione · {note}",
    elsewhere: "Su {site}: rimuovila da lì per metterla in vendita qui",
  },
  state: {
    error: "Errore",
    changed: "Modificata",
    changedHint:
      "Modificata qui da quando eBay ha ricevuto questa inserzione. «Aggiorna su eBay» invia le modifiche; pubblicando un’inserzione non pubblicata vengono inviate prima.",
  },
  options: {
    open: "Opzioni dell’inserzione",
    title: {
      one: "Opzioni di {count} inserzione",
      other: "Opzioni di {count} inserzioni",
    },
    titleOne: "Opzioni dell’inserzione di #{seq}",
    hint: "Resta in Cardloader. Un’inserzione già su eBay è segnata come «modificata» finché non la aggiorni lì; una non pubblicata viene prima aggiornata quando la pubblichi.",
    keep: "Lascia com’è",
    done: {
      one: "{count} inserzione modificata",
      other: "{count} inserzioni modificate",
    },
    none: "Nessuna modifica",
    price: {
      label: "Prezzo ({currency})",
      set: "Un prezzo",
      percent: "Dal prezzo della carta",
      percentOf: "<field></field> % del prezzo della carta",
      change: "Aumenta o riduci",
      changeBy: "del <field></field> % (−10 lo riduce)",
      skipped: {
        one: "{count} carta non ha un prezzo in {currency} da cui partire e resta com’è",
        other: "{count} carte non hanno un prezzo in {currency} da cui partire e restano come sono",
      },
    },
    condition: {
      label: "Condizione (non gradata)",
      note: "Descrizione",
      notePlaceholder: "Qualche parola sulla condizione, ad es. leggero sbiancamento sul retro",
    },
    offers: {
      label: "Proposta d’acquisto",
      off: "No",
      on: "Sì",
      none: "Nessuna proposta",
      allowed: "Gli acquirenti possono fare una proposta",
      accept: "Accetta subito dal <field></field> % del prezzo",
      acceptLabel: "Percentuale del prezzo accettata subito",
      decline: "Rifiuta subito sotto il <field></field> % del prezzo",
      declineLabel: "Percentuale del prezzo sotto la quale la proposta è rifiutata",
      hint: "Da 1 a 99, il secondo più basso del primo. Un campo vuoto lascia a te la risposta a quelle proposte.",
      accepts: "Le proposte da {amount} ({percent} %) in su sono accettate subito.",
      declines: "Le proposte sotto {amount} ({percent} %) sono rifiutate subito.",
      asks: "Alle altre proposte rispondi tu.",
    },
    shipping: {
      label: "Regola di spedizione",
      usual: "Come nelle Impostazioni",
      failed: "Non è stato possibile leggere le tue regole di spedizione da eBay: {error}",
    },
    specifics: {
      label: "Specifiche dell’oggetto",
      language: "Lingua",
      country: "Paese di origine",
      autographed: "Autografata",
      vintage: "Vintage",
      notSaid: "Non indicato",
      byFeatures: "Secondo le caratteristiche della carta",
      hint: "Per carte collezionabili e carte sportive; eBay le riceve nella lingua del suo sito. Il produttore è la Marca della carta, e una carta le cui Caratteristiche dicono «Auto» è messa in vendita come autografata: Modifica… cambia entrambe.",
    },
  },
};
export default messages;
