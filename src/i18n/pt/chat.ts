import type { Messages } from "..";
import type en from "../en/chat";

const messages: Messages<typeof en> = {
  start: {
    heading: "Pergunte sobre suas cartas ou peça para fazer algo",
    text: "O assistente lê suas sessões, cartas, preços, anúncios e caixas. Ele também pode executar sessões, revisar cartas e preparar anúncios para você.",
    examples: {
      analyse: "Analise a pasta …",
      valuable: "Qual carta da minha última sessão vale mais?",
      listings: "Quantos dos meus anúncios estão ativos no eBay?",
      boxes: "Quantas cartas há em cada caixa?",
    },
  },
  input: {
    first: "Pergunte qualquer coisa sobre suas cartas…",
    next: "Escreva uma mensagem…",
    send: "Enviar",
    stop: "Parar",
    keys: "Enter envia · Shift + Enter começa uma nova linha",
  },
  model: {
    service: "Serviço",
    model: "Modelo",
    noKey: "Ainda não há chave de API de {service}. <link>Adicione uma nas Configurações</link>",
    sends:
      "{service} recebe suas mensagens e o que o assistente consulta para respondê-las: nomes de cartas e sessões, preços, notas, caminhos de pastas, anúncios e, quando ele olha uma carta, as imagens dela. A cobrança é por token, na sua chave.",
  },
  mode: {
    label: "Alterações",
    ask: "Perguntar antes de cada alteração",
    askHint: "A leitura acontece na hora. O que altera algo espera o seu sim.",
    run: "Executar e revisar sem perguntar",
    runHint:
      "Sessões, revisões e edições acontecem na hora. Marketplaces, exclusões e configurações continuam perguntando.",
  },
  list: {
    empty: "Ainda não há conversas. Elas aparecerão aqui.",
    name: "Conversa",
    model: "Modelo",
    messages: "Mensagens",
    tokens: "Tokens",
    updated: "Última mensagem",
    answering: "Respondendo…",
    asks: "Esperando você",
    actions: "Ações para {name}",
    deleteTitle: "Excluir “{name}”?",
    deleteText: "A conversa é excluída deste computador. O que o assistente alterou fica como está.",
    deleted: "Conversa excluída",
  },
  back: "Todas as conversas",
  newChat: "Novo chat",
  gone: "Esta conversa não existe mais.",
  thinking: "Pensando…",
  step: {
    running: "Em andamento…",
    waiting: "A seguir",
    failed: "Falhou",
    declined: "Recusado",
    notRun: "Não executado",
    answered: "Resposta",
    pictures: {
      one: "{count} imagem",
      other: "{count} imagens",
    },
  },
  ask: {
    title: "O assistente quer:",
    allow: "Permitir",
    decline: "Recusar",
    run: "Isso executa ou altera sessões e cartas.",
    market: "Isso altera anúncios no eBay ou grava arquivos para marketplaces. Publicar pode gerar tarifas.",
    delete: "Isso exclui do Cardloader e não pode ser desfeito.",
    settings: "Isso altera os padrões das novas sessões.",
  },
  note: {
    stopped: "Parado.",
    steps: "O assistente parou depois de muitas etapas. Escreva “continue” para ele seguir.",
    empty: "O modelo não respondeu. Pergunte de novo.",
    error: "Sem resposta: {error}",
  },
};
export default messages;
