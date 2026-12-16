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
      "Cada carta é salva no {site} como um anúncio não publicado, com suas fotos, a preço fixo em {currency}. O eBay não o mostra em lugar nenhum até ser publicado, nem entre seus rascunhos: confira os anúncios aqui e publique-os pela sessão ou pela página Marketplaces. O preço da carta é usado quando está em {currency}.",
    introSandbox:
      "Cada carta é salva no sandbox do eBay ({site}) como um anúncio não publicado, com suas fotos, a preço fixo em {currency}. O eBay não o mostra em lugar nenhum até ser publicado, nem entre seus rascunhos: confira os anúncios aqui e publique-os pela sessão ou pela página Marketplaces. O preço da carta é usado quando está em {currency}.",
    condition: "Condição das cartas não graduadas",
    gradedNote: "Cartas em um slab graduado são anunciadas com a empresa avaliadora e a nota.",
    loadingCards: "Carregando cartas…",
    noCards: "Ainda não há cartas identificadas nesta sessão.",
    conditionOwn: "A de cada carta",
    conditionOwnHint: "a escolhida nas opções do anúncio; se não houver, Near Mint or better",
  },
  note: {
    sold: "Vendida no eBay",
    live: "Ativa no eBay — um novo preço vale para o anúncio · {note}",
    draft: "Já está no eBay, sem publicar — anunciá-la de novo atualiza o anúncio · {note}",
    scheduled: "Já está agendada no eBay — anunciá-la de novo atualiza o anúncio · {note}",
    elsewhere: "No {site}: remova-a de lá para anunciá-la aqui",
  },
  state: {
    error: "Erro",
    changed: "Alterado",
    changedHint:
      "Alterado aqui desde que o eBay recebeu este anúncio. “Atualizar no eBay” envia as alterações; ao publicar um anúncio não publicado, elas são enviadas antes.",
  },
  options: {
    open: "Opções do anúncio",
    title: {
      one: "Opções de {count} anúncio",
      other: "Opções de {count} anúncios",
    },
    titleOne: "Opções do anúncio de #{seq}",
    hint: "Fica no Cardloader. Um anúncio que já está no eBay fica marcado como “alterado” até você atualizá-lo lá; um não publicado é atualizado antes ao ser publicado.",
    keep: "Deixar como está",
    done: {
      one: "{count} anúncio alterado",
      other: "{count} anúncios alterados",
    },
    none: "Nada mudou",
    price: {
      label: "Preço ({currency})",
      set: "Um preço",
      percent: "A partir do preço da carta",
      percentOf: "<field></field> % do preço da carta",
      change: "Aumentar ou baixar",
      changeBy: "em <field></field> % (−10 baixa)",
      skipped: {
        one: "{count} carta não tem preço em {currency} de onde partir e fica como está",
        other: "{count} cartas não têm preço em {currency} de onde partir e ficam como estão",
      },
    },
    condition: {
      label: "Condição (sem graduação)",
      note: "Descrição",
      notePlaceholder: "Algumas palavras sobre a condição, p. ex. leve esbranquiçado no verso",
    },
    offers: {
      label: "Melhor oferta",
      off: "Não",
      on: "Sim",
      none: "Sem ofertas",
      allowed: "Compradores podem fazer ofertas",
      accept: "Aceitar na hora a partir de <field></field> % do preço",
      acceptLabel: "Porcentagem do preço aceita na hora",
      decline: "Recusar na hora abaixo de <field></field> % do preço",
      declineLabel: "Porcentagem do preço abaixo da qual a oferta é recusada",
      hint: "De 1 a 99, o segundo menor que o primeiro. Um campo vazio deixa essas ofertas para você responder.",
      accepts: "Ofertas de {amount} ({percent} %) ou mais são aceitas na hora.",
      declines: "Ofertas abaixo de {amount} ({percent} %) são recusadas na hora.",
      asks: "Você responde às outras ofertas.",
    },
    shipping: {
      label: "Política de envio",
      usual: "Como nas Configurações",
      failed: "Não foi possível ler suas políticas de envio do eBay: {error}",
    },
    specifics: {
      label: "Características do item",
      language: "Idioma",
      country: "País de origem",
      autographed: "Autografada",
      vintage: "Vintage",
      notSaid: "Não informado",
      byFeatures: "Conforme as características da carta",
      hint: "Para cartas colecionáveis e cartas esportivas; o eBay as recebe no idioma do site. O fabricante é a Marca da carta, e uma carta cujas Características dizem “Auto” é anunciada como autografada: Editar… altera as duas.",
    },
  },
};
export default messages;
