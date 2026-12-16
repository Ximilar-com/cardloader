import type { Messages } from "..";
import type en from "../en/cards";

const messages: Messages<typeof en> = {
  title: "Cartas",
  total: { one: "<b>{count}</b> carta", other: "<b>{count}</b> cartas" },
  intro:
    "Todas as cartas identificadas das suas sessões neste computador. Pesquise por nome, coleção, número, local ou notas.",
  filter: {
    all: "Todas",
    review: "Para revisar",
    graded: "Graduadas",
    duplicates: "Duplicadas",
    agent: "Por IA",
  },
  selected: "{count} selecionadas",
  accept: "Aceitar",
  accepted: { one: "{count} correspondência aceita", other: "{count} correspondências aceitas" },
  unaccept: "Desfazer aceite",
  unacceptTitle: "Desfazer os aceites",
  unaccepted: {
    one: "Aceite desfeito em {count} correspondência",
    other: "Aceite desfeito em {count} correspondências",
  },
  setLocation: "Definir local…",
  turnUpright: "Endireitar",
  turnUprightTitle: "Endireitar as cartas que o Ximilar achou de cabeça para baixo, frente e verso",
  clearSelection: "Limpar a seleção",
  searchPlaceholder: "Nome, coleção, número, local…",
  search: "Pesquisar cartas",
  showingNewest: "Mostrando as {count} mais recentes — pesquise ou filtre para achar as outras.",
  noMatch: "Nenhuma carta encontrada.",
  empty: "Nenhuma carta identificada ainda.",
  goToSessions: "Ir para as sessões",
  position: "Carta {at} de {count}",
  turned: "Endireitada",
  inSession: "Na sessão “{name}”",
  location: {
    title: { one: "Local de {count} carta", other: "Local de {count} cartas" },
    hint: "Onde elas ficam guardadas, ex. “Caixa 4” ou “Fichário 2, página 7”. Dá para pesquisar e vai para a exportação CSV.",
    confirm: "Definir local",
    done: { one: "{count} carta agora em {location}", other: "{count} cartas agora em {location}" },
  },
  ebay: {
    menu: "Preparar, publicar ou remover os anúncios do eBay das cartas marcadas",
    prepare: "Preparar anúncios… ({count})",
    publish: "Publicar… ({count})",
    nothingToPublish: "Nenhuma das cartas marcadas tem um anúncio não publicado",
    reschedule: "Mudar início… ({count})",
    remove: "Remover do eBay… ({count})",
    removeTitle: {
      one: "Remover este anúncio do eBay?",
      other: "Remover {count} anúncios do eBay?",
    },
    removeText:
      "Os anúncios não publicados são excluídos; os agendados e os que estão no ar são encerrados. As cartas continuam no Cardloader.",
    removeConfirm: "Remover",
  },
  market: {
    title: "Marketplaces",
    intro:
      "Cada carta como seu anúncio no eBay. Clique em um título, um preço ou no nome, set, número ou ano de uma carta para alterá-lo; marque cartas para preparar, atualizar, publicar ou remover seus anúncios, de qualquer sessão.",
    options: "Opções do anúncio…",
    update: "Atualizar no eBay ({count})",
    updateTitle: "Envia ao eBay os anúncios marcados que mudaram aqui desde então",
  },
};
export default messages;
