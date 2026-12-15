import type { Messages } from "..";
import type en from "../en/ebay";

const messages: Messages<typeof en> = {
  status: {
    draft: "Não publicada",
    scheduled: "Agendada",
    listed: "Anunciada",
    sold: "Vendida",
    ended: "Encerrada",
  },
  badge: {
    draft: "eBay: não publicada",
    scheduled: "eBay: agendada para {when}",
    listed: "eBay: anunciada",
    sold: "eBay: vendida",
    ended: "eBay: encerrada",
  },
  section: {
    notOnEbay: "Não está no eBay",
    listing: "Anúncio {id}",
    draftNote: "Ainda não está no site do eBay: o eBay mostra um anúncio depois de publicado.",
    scheduledNote: "Entra no ar em {when}. Até lá, os compradores não o veem.",
    publish: "Publicar",
    reschedule: "Mudar início",
    endListing: "Encerrar anúncio",
    remove: "Remover do eBay",
  },
  list: {
    title: "Anunciar no eBay",
    connectFirst: "Conecte sua conta do eBay primeiro.",
    policiesFirst: "Primeiro escolha suas políticas de envio, pagamento e devolução e de onde as cartas são enviadas.",
    total: "{cards} · {total}",
    withoutPrice: { one: "{count} sem preço", other: "{count} sem preço" },
    starting: "Iniciando…",
    createDrafts: { one: "Preparar {count} anúncio", other: "Preparar {count} anúncios" },
    intro:
      "Cada carta é salva no {site} como um anúncio não publicado, com suas fotos, a preço fixo em {currency}. O eBay não o mostra em lugar nenhum até ser publicado, nem entre seus rascunhos: confira os anúncios aqui e publique-os pela sessão. O preço da carta é usado quando está em {currency}.",
    introSandbox:
      "Cada carta é salva no sandbox do eBay ({site}) como um anúncio não publicado, com suas fotos, a preço fixo em {currency}. O eBay não o mostra em lugar nenhum até ser publicado, nem entre seus rascunhos: confira os anúncios aqui e publique-os pela sessão. O preço da carta é usado quando está em {currency}.",
    condition: "Condição das cartas não graduadas",
    gradedNote: "Cartas em um slab graduado são anunciadas com a empresa avaliadora e a nota.",
    loadingCards: "Carregando cartas…",
    noCards: "Ainda não há cartas identificadas nesta sessão.",
  },
  note: {
    sold: "Vendida no eBay",
    live: "Ativa no eBay — um novo preço vale para o anúncio · {note}",
    draft: "Já está no eBay, sem publicar — anunciá-la de novo atualiza o anúncio · {note}",
    scheduled: "Já está agendada no eBay — anunciá-la de novo atualiza o anúncio · {note}",
    elsewhere: "No {site}: remova-a de lá para anunciá-la aqui",
  },
};
export default messages;
