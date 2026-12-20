import type { Messages } from "..";
import type en from "../en/session";

const messages: Messages<typeof en> = {
  backToSessions: "Voltar às sessões",
  grading: "Graduação: {mode}",
  created: "Criada em {date}",
  pause: "Pausar",
  resume: "Retomar",
  stop: "Parar",
  run: "Executar",
  scanMore: "Escanear mais",
  runAgain: "Executar de novo",
  retryFailed: "Repetir {count} com falha",
  upload: "Enviar",
  uploadTitle: "Enviar esta sessão ao Ximilar Cards Cloud",
  publishOnEbay: "Publicar no eBay",
  publishOnEbayTitle: "Publicar os anúncios preparados: eles entram no ar no eBay, agora ou quando você escolher",
  sellMenu: "Anunciar ou exportar as cartas",
  sellExport: "Vender / Exportar",
  sessionActions: "Ações da sessão",
  progress: {
    analysed: "<b>{done}</b> / {total} analisadas",
    inProgress: "{count} em andamento",
    grading: "{count} em graduação",
    failed: "{count} com falha",
    queued: "{count} na fila",
    left: "faltam ~{time}",
    totalValue: "Valor total {price}",
    apiCalls: { one: "{count} chamada à API", other: "{count} chamadas à API" },
    apiCallsTitle: "Chamadas pagas à API do Ximilar que estas cartas usaram",
    cropping: "{count} recortando",
    pricing: "{count} precificando",
    waitingForAgent: "{count} aguardando o agente de IA",
    tokens: { one: "{count} token", other: "{count} tokens" },
    tokensTitle:
      "Tokens que o serviço de LLM processou para estas cartas: {input} lidos (perguntas e imagens), {output} escritos",
  },
  cloud: {
    notSynced: "Cards Cloud: não sincronizada",
    synced: "Cards Cloud: {count} sincronizadas",
    waiting: "Cards Cloud: aguardando",
    open: "abrir",
  },
  follow: "Acompanhar",
  followTitle: "Manter a carta mais recente à vista",
  tryAgain: "Tentar de novo",
  checkAgain: "Verificar de novo",
  bulk: {
    selected: "{count} selecionadas",
    accept: "Aceitar",
    acceptTitle: "Aceitar as correspondências",
    unaccept: "Desfazer aceite",
    unacceptTitle: "Desfazer os aceites",
    setLocation: "Definir local…",
    turnUpright: "Endireitar",
    turnUprightTitle: "Endireitar as cartas que o Ximilar achou de cabeça para baixo, frente e verso",
    analyseAgain: "Analisar de novo",
    analyseAgainTitle: "Analisar estas cartas de novo (usa chamadas à API)",
    waitUntilFinished: "Aguarde a sessão terminar",
    delete: "Excluir…",
    stopToDelete: "Pare a sessão para excluir cartas",
    clear: "Limpar a seleção",
  },
  toast: {
    accepted: { one: "{count} correspondência aceita", other: "{count} correspondências aceitas" },
    unaccepted: {
      one: "Aceite desfeito em {count} correspondência",
      other: "Aceite desfeito em {count} correspondências",
    },
    turned: "Endireitada",
    located: { one: "{count} carta agora em {location}", other: "{count} cartas agora em {location}" },
  },
  filter: {
    all: "Todas {count}",
    review: "Para revisar {count}",
    failed: "Com falha {count}",
    corrected: "Corrigidas {count}",
    agent: "Por IA {count}",
    acceptAll: "Aceitar todas as {count}",
    acceptAllTitle: "Aceitar todas as correspondências desta lista",
    confirmAll: "Confirmar todas as {count}",
    confirmAllTitle: "Você conferiu o que o agente fez: as revisões passam a ser suas",
    find: "Encontrar uma carta…",
    findLabel: "Encontrar uma carta",
  },
  empty: {
    nothingToReview: "Nada mais para revisar.",
    noMatch: "Nenhuma carta encontrada.",
    showAll: "Mostrar todas as cartas",
    waiting: "Aguardando a primeira carta…",
    noCards: "Nenhuma carta ainda — clique em Executar.",
  },
  position: "Carta {n} de {total}",
  publish: {
    title: "Publicar no eBay?",
    confirm: { one: "Publicar {count} anúncio", other: "Publicar {count} anúncios" },
    text: {
      one: "O anúncio entra no ar no eBay pelo preço com que foi preparado. As taxas do eBay se aplicam quando anunciado ou vendido.",
      other:
        "{count} anúncios entram no ar no eBay pelos preços com que foram preparados. As taxas do eBay se aplicam quando anunciados ou vendidos.",
    },
    later: "Entrar no ar mais tarde",
    date: "Data",
    time: "Hora",
    laterHint:
      "O eBay não mostra o anúncio aos compradores até lá e o inicia sozinho. O início pode ser em até 3 semanas. Para mudar o anúncio antes, prepare-o de novo aqui: o eBay não deixa editar no site um anúncio criado por um aplicativo.",
    schedule: { one: "Agendar {count} anúncio", other: "Agendar {count} anúncios" },
    tooSoon: "Escolha um horário pelo menos 5 minutos à frente.",
    tooLate: "O eBay agenda um anúncio com no máximo 3 semanas de antecedência.",
    move: {
      title: {
        one: "Mudar quando entra no ar",
        other: "Mudar quando entram no ar",
      },
      text: {
        one: "O anúncio entra no ar no eBay no novo horário. Até lá, os compradores não o veem.",
        other: "{count} anúncios entram no ar no eBay no novo horário. Até lá, os compradores não os veem.",
      },
      confirm: "Mudar início",
    },
  },
  deleteCards: {
    title: { one: "Excluir esta carta?", other: "Excluir {count} cartas?" },
    text: {
      one: "A carta é removida desta sessão com suas miniaturas; suas imagens ficam onde estão, e executar a sessão de novo não a traz de volta.",
      other:
        "As cartas são removidas desta sessão com suas miniaturas; suas imagens ficam onde estão, e executar a sessão de novo não as traz de volta.",
    },
    remote: "A cópia no Cards Cloud as mantém.",
  },
  location: {
    title: { one: "Local de {count} carta", other: "Local de {count} cartas" },
    hint: "Onde elas ficam guardadas, ex. “Caixa 4” ou “Fichário 2, página 7”. Dá para pesquisar e vai para a exportação CSV.",
    confirm: "Definir local",
  },
  keys: {
    title: "Atalhos de teclado",
    next: "Próxima carta",
    previous: "Carta anterior",
    accept: "Aceitar a correspondência (de novo: desfazer)",
    select: "Escolher esse candidato",
    edit: "Editar a carta",
    delete: "Excluir a carta",
    close: "Fechar a carta",
    shiftClick: "Shift + clique",
    range: "Selecionar um intervalo de cartas",
    tip: "Dica: o filtro “Para revisar” lista as cartas que você ainda não aceitou. Pressione A para aceitar uma e ir para a próxima; ordene por Correspondência para ver as incertas primeiro.",
  },
  ebay: {
    job: {
      drafts: "preparando anúncios",
      publish: "publicando",
      refresh: "verificando anúncios",
      remove: "removendo",
      working: "trabalhando",
      update: "atualizando anúncios",
    },
    running: "eBay: {job}…",
    runningProgress: "eBay: {job} {done}/{total}…",
    status: "eBay: {status}",
    drafts: { one: "{count} não publicada", other: "{count} não publicadas" },
    scheduled: { one: "{count} agendada", other: "{count} agendadas" },
    listed: "{count} anunciadas",
    sold: "{count} vendidas",
    nothingListed: "nada anunciado",
    stop: "Parar",
    stopLabel: "Parar a tarefa do eBay",
    check: "Verificar os anúncios no eBay agora",
    checkLabel: "Verificar os anúncios no eBay",
  },
  title: {
    rename: "Clique para renomear",
    name: "Nome da sessão",
  },
  csvExport: {
    title: "Exportar CSV",
    saveTo: "Salvar em",
    pathPlaceholder: "Escolha onde o arquivo vai ficar…",
    columns: "Colunas, em ordem ({count})",
    columnsHint:
      "Mova uma coluna com as setas, tire-a com × e clique no nome para dar a ela outro cabeçalho no arquivo. A escolha fica guardada para a próxima exportação.",
    rename: "Renomear {column} no arquivo",
    renameOk: "OK",
    repeated: "Duas colunas têm o mesmo cabeçalho: {headers}.",
    reset: "Todas, como sempre",
    none: "Nenhuma",
    noColumns: "Adicione pelo menos uma coluna.",
    leaveOut: "Tirar {column}",
    leftOut: "De fora: clique em uma para adicioná-la no final",
    add: "Adicionar {column}",
    header: "O cabeçalho do arquivo",
    export: { one: "Exportar {count} card", other: "Exportar {count} cards" },
  },
  actions: {
    exported: {
      one: "{count} carta exportada para {path}",
      other: "{count} cartas exportadas para {path}",
    },
    listOnEbay: "Anunciar no eBay…",
    listOnEbayTitle: "Criar anúncios no eBay para as cartas identificadas",
    waitUntilFinished: "Aguarde a sessão terminar",
    exportFor: "Exportar para {market}…",
    exportCsv: "Exportar CSV…",
    rename: "Renomear…",
    settings: "Configurações…",
    stopToChangeSettings: "Pare a sessão para mudar as configurações",
    duplicate: "Duplicar…",
    showScans: "Mostrar digitalizações",
    showFolder: "Mostrar pasta",
    compare: "Comparar com modelo local…",
    compareTitle: "Com que frequência o modelo no dispositivo lê a mesma carta que o Ximilar",
    delete: "Excluir…",
    renameTitle: "Renomear sessão",
    renameHint: "A cópia no Cards Cloud também é renomeada.",
    renameConfirm: "Renomear",
    showCrops: "Mostrar as cartas recortadas",
  },
  deleteSessions: {
    titleOne: "Excluir sessão?",
    titleMany: "Excluir {count} sessões?",
    deleting: "Excluindo…",
    textOne: {
      one: "“{name}” e sua {count} carta analisada serão removidas deste computador.",
      other: "“{name}” e suas {count} cartas analisadas serão removidas deste computador.",
    },
    textMany: {
      one: "Estas sessões e sua {count} carta analisada serão removidas deste computador:",
      other: "Estas sessões e suas {count} cartas analisadas serão removidas deste computador:",
    },
    thumbnails: "As miniaturas e as imagens de graduação vão junto.",
    scanned:
      "As imagens escaneadas pelo cardloader também são excluídas; as pastas de imagens que você escolheu nunca são tocadas.",
    originals: "Suas imagens originais nunca são tocadas.",
    runningStopped: "As sessões em execução são interrompidas primeiro.",
    alsoRemoteOne: "Excluir também a cópia no Cards Cloud",
    alsoRemoteMany: "Excluir também as cópias no Cards Cloud ({count})",
    remoteDeleted: "A sessão remota, suas cartas e imagens são excluídas para todos no workspace.",
    remoteKept: "Caso contrário, a cópia fica no Cards Cloud e ainda pode ser consultada lá.",
  },
  remote: {
    renameTitle: "Renomear sessão no Cards Cloud",
    deleteTitle: "Excluir sessão do Cards Cloud?",
    untitled: "Sem título",
    deleteText: {
      one: "“{name}” e sua {count} carta com as imagens são excluídas do Cards Cloud para todos no workspace. Uma sessão local da qual ela foi enviada mantém suas cartas; enviá-la de novo cria uma nova sessão lá.",
      other:
        "“{name}” e suas {count} cartas com as imagens são excluídas do Cards Cloud para todos no workspace. Uma sessão local da qual ela foi enviada mantém suas cartas; enviá-la de novo cria uma nova sessão lá.",
    },
  },
  addTo: {
    menu: "Adicionar preços, graduação ou recortes…",
    menuTitle:
      "Preços do eBay ou do seu agente de IA, uma nota ou a condição, ou imagens recortadas, para cartas já identificadas, sem identificá-las de novo",
    bulk: "Adicionar preços, graduação ou recortes…",
    title: "Adicionar preços, graduação ou recortes",
    introAll:
      "Cada carta identificada desta sessão recebe o que você escolher. As cartas mantêm a identificação e a sua revisão, e só o que você adiciona é executado. A sessão mantém isso para as cartas que receber depois.",
    intro: {
      one: "A carta selecionada recebe o que você escolher. Ela mantém a identificação e a sua revisão, e só o que você adiciona é executado. A sessão mantém isso para as cartas que receber depois.",
      other:
        "As {count} cartas selecionadas recebem o que você escolher. Elas mantêm a identificação e a sua revisão, e só o que você adiciona é executado. A sessão mantém isso para as cartas que receber depois.",
    },
    ximilarNewOnly: "Só sessões novas: os preços da Ximilar vêm com a identificação dela",
    run: "Adicionar e executar",
    started: { one: "Adicionando a {count} carta…", other: "Adicionando a {count} cartas…" },
    none: "Nenhuma carta identificada para completar: as que aguardam, estão em execução ou não foram identificadas ficam de fora.",
  },
  agentPrompt: {
    identify:
      "Identifique as cartas da sessão {name} (id {id}) do Cardloader via MCP, e continue até que nenhuma carta espere por você.",
    price:
      "Defina o preço das cartas da sessão {name} (id {id}) do Cardloader via MCP, e continue até que nenhuma carta espere por você.",
    grade:
      "Gradue as cartas da sessão {name} (id {id}) do Cardloader via MCP, e continue até que nenhuma carta espere por você.",
    crop: "Recorte as cartas da sessão {name} (id {id}) do Cardloader via MCP, e continue até que nenhuma carta espere por você.",
    identifyPrice:
      "Identifique as cartas da sessão {name} (id {id}) do Cardloader e defina o preço delas via MCP, e continue até que nenhuma carta espere por você.",
    identifyGrade:
      "Identifique e gradue as cartas da sessão {name} (id {id}) do Cardloader via MCP, e continue até que nenhuma carta espere por você.",
    identifyCrop:
      "Identifique e recorte as cartas da sessão {name} (id {id}) do Cardloader via MCP, e continue até que nenhuma carta espere por você.",
    priceGrade:
      "Defina o preço das cartas da sessão {name} (id {id}) do Cardloader e gradue-as via MCP, e continue até que nenhuma carta espere por você.",
    priceCrop:
      "Defina o preço das cartas da sessão {name} (id {id}) do Cardloader e recorte-as via MCP, e continue até que nenhuma carta espere por você.",
    gradeCrop:
      "Gradue e recorte as cartas da sessão {name} (id {id}) do Cardloader via MCP, e continue até que nenhuma carta espere por você.",
    identifyPriceGrade:
      "Identifique as cartas da sessão {name} (id {id}) do Cardloader, defina o preço delas e gradue-as via MCP, e continue até que nenhuma carta espere por você.",
    identifyPriceCrop:
      "Identifique as cartas da sessão {name} (id {id}) do Cardloader, defina o preço delas e recorte-as via MCP, e continue até que nenhuma carta espere por você.",
    identifyGradeCrop:
      "Identifique, gradue e recorte as cartas da sessão {name} (id {id}) do Cardloader via MCP, e continue até que nenhuma carta espere por você.",
    priceGradeCrop:
      "Defina o preço das cartas da sessão {name} (id {id}) do Cardloader, gradue-as e recorte-as via MCP, e continue até que nenhuma carta espere por você.",
    identifyPriceGradeCrop:
      "Identifique as cartas da sessão {name} (id {id}) do Cardloader, defina o preço delas, gradue-as e recorte-as via MCP, e continue até que nenhuma carta espere por você.",
    withTitles: "{prompt} Escreva também o título do anúncio de cada carta.",
    copy: "Copiar o prompt",
  },
  agentGrading: {
    one: "<b>{count} carta</b> aguarda seu agente de IA graduá-la. Peça a ele, ex. no Claude: “{prompt}”",
    other: "<b>{count} cartas</b> aguardam seu agente de IA graduá-las. Peça a ele, ex. no Claude: “{prompt}”",
  },
  agentCropping: {
    one: "<b>{count} carta</b> aguarda seu agente de IA encontrar os cantos dela. Peça a ele, ex. no Claude: “{prompt}”",
    other:
      "<b>{count} cartas</b> aguardam seu agente de IA encontrar os cantos delas. Peça a ele, ex. no Claude: “{prompt}”",
  },
  agentPricing: {
    one: "<b>{count} carta</b> aguarda o preço do seu agente de IA. Peça a ele, ex. no Claude: “{prompt}”",
    other: "<b>{count} cartas</b> aguardam os preços do seu agente de IA. Peça a ele, ex. no Claude: “{prompt}”",
  },
  agentWaiting: {
    one: "<b>{count} carta</b> aguarda seu agente de IA. Peça a ele, ex. no Claude: “{prompt}”",
    other: "<b>{count} cartas</b> aguardam seu agente de IA. Peça a ele, ex. no Claude: “{prompt}”",
  },
};
export default messages;
