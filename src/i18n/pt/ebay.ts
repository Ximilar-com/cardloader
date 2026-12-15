import type { Messages } from "..";
import type en from "../en/ebay";

const messages: Messages<typeof en> = {
  status: {
    draft: "Rascunho",
    listed: "Anunciada",
    sold: "Vendida",
    ended: "Encerrada",
  },
  badge: {
    draft: "eBay: rascunho",
    listed: "eBay: anunciada",
    sold: "eBay: vendida",
    ended: "eBay: encerrada",
  },
  section: {
    notOnEbay: "Não está no eBay",
    listing: "Anúncio {id}",
    draftNote:
      "Um anúncio não publicado. Ele não aparece entre seus rascunhos no eBay: o eBay o mostra depois de publicado.",
    publish: "Publicar",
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
    createDrafts: { one: "Criar {count} rascunho", other: "Criar {count} rascunhos" },
    intro:
      "Cada carta vira um anúncio não publicado (um rascunho) no {site}, com suas fotos, a preço fixo em {currency}. Confira os rascunhos aqui e publique-os pela sessão. Eles não aparecem entre seus rascunhos no eBay: o eBay mostra um anúncio depois de publicado. O preço da carta é usado quando está em {currency}.",
    introSandbox:
      "Cada carta vira um anúncio não publicado (um rascunho) no sandbox do eBay ({site}), com suas fotos, a preço fixo em {currency}. Confira os rascunhos aqui e publique-os pela sessão. Eles não aparecem entre seus rascunhos no eBay: o eBay mostra um anúncio depois de publicado. O preço da carta é usado quando está em {currency}.",
    condition: "Condição das cartas não graduadas",
    gradedNote: "Cartas em um slab graduado são anunciadas com a empresa avaliadora e a nota.",
    loadingCards: "Carregando cartas…",
    noCards: "Ainda não há cartas identificadas nesta sessão.",
  },
  note: {
    sold: "Vendida no eBay",
    live: "Ativa no eBay — um novo preço vale para o anúncio · {note}",
    draft: "Já é um rascunho no eBay — anunciá-la de novo o atualiza · {note}",
    elsewhere: "No {site}: remova-a de lá para anunciá-la aqui",
  },
};
export default messages;
