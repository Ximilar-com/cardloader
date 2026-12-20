import type { Messages } from "..";
import type en from "../en/newSession";

const messages: Messages<typeof en> = {
  title: {
    new: "Nova sessão",
    edit: "Configurações da sessão",
    duplicate: "Duplicar sessão",
  },
  copyName: "{name} (cópia)",
  importing: "Importando…",
  import: "Importar",
  create: "Criar",
  importAndRun: "Importar e executar",
  importAndRunTitle: "Importar, depois analisar as imagens e enviar conforme abaixo",
  createAndRun: "Criar e executar",
  needsToken: "Defina seu token de API do Ximilar em Configurações antes de executar uma sessão.",
  needsModel: "Baixe um modelo local em Configurações antes de executar esta sessão.",
  needsLlmKey: "Adicione sua chave de API de {service} em Configurações antes de executar esta sessão.",
  editNote:
    "As mudanças valem para as cartas analisadas daqui em diante. As cartas já analisadas mantêm seus resultados; use <b>Duplicar</b> para analisar a mesma origem de novo com outras configurações.",
  name: "Nome",
  source: "Origem",
  sources: {
    folder: "Analisar as imagens de uma pasta",
    watch_folder: "Analisar imagens conforme outro app as salva",
    scanner: "Escanear uma pilha de cartas (ex. fi-8170)",
    csv: "Importar cartas ou caminhos de imagens de uma planilha",
  },
  browse: "Procurar",
  csv: {
    label: "Arquivo CSV",
    help: "Uma carta por linha. Linhas com nome da carta (e coleção, número, preço, nota…) são importadas como cartas identificadas; linhas só com um caminho de imagem são analisadas. Uma exportação CSV do cardloader volta exatamente como era.",
    reanalyze: "Analisar de novo as imagens das {count} linhas identificadas",
    summary: "<b>{rows}</b>: {cards} para importar, {images} para analisar.",
    summarySkipped: "<b>{rows}</b>: {cards} para importar, {images} para analisar, {skipped} vazias ignoradas.",
    rows: { one: "{count} linha", other: "{count} linhas" },
    identifiedCards: { one: "{count} carta identificada", other: "{count} cartas identificadas" },
    images: { one: "{count} imagem", other: "{count} imagens" },
    missingImages: {
      one: "{count} linha aponta para imagens que não existem.",
      other: "{count} linhas apontam para imagens que não existem.",
    },
    columns: "Colunas: {columns}",
  },
  folder: {
    label: "Pasta",
    chooseWatch: "Escolha a pasta onde seu app de digitalização salva as imagens.",
    choose: "Escolha a pasta com as imagens das suas cartas.",
    noImages: "Nenhuma imagem nesta pasta (JPEG, PNG, WebP, TIFF ou BMP).",
    found: { one: "{count} imagem encontrada", other: "{count} imagens encontradas" },
    foundWatching: {
      one: "{count} imagem encontrada — novas imagens serão incluídas enquanto a sessão estiver em execução",
      other: "{count} imagens encontradas — novas imagens serão incluídas enquanto a sessão estiver em execução",
    },
  },
  cost: {
    local: "identificadas neste computador, sem chamadas à API",
    calls: { one: "cerca de {count} chamada à API", other: "cerca de {count} chamadas à API" },
    callsCloud: {
      one: "cerca de {count} chamada à API para o Cards Cloud",
      other: "cerca de {count} chamadas à API para o Cards Cloud",
    },
    callsMagicAi: {
      one: "cerca de {count} chamada à API (o Magic AI pode somar mais)",
      other: "cerca de {count} chamadas à API (o Magic AI pode somar mais)",
    },
    localGrade: "graduadas neste computador, sem chamadas à API",
    agentGrade: "graduadas pelo seu agente de IA, sem chamadas à API",
    none: "sem chamadas à API",
    agent: "identificadas pelo seu agente de IA, sem chamadas à API",
    llm: "sem chamadas à API da Ximilar; {service} cobra os tokens",
    callsLlm: {
      one: "cerca de {count} chamada à API da Ximilar, mais os tokens de {service}",
      other: "cerca de {count} chamadas à API da Ximilar, mais os tokens de {service}",
    },
  },
  scanner: {
    label: "Scanner",
    searching: "Procurando…",
    noneFound: "Nenhum scanner encontrado",
    resolution: "Resolução",
    dpiWhenNotGrading: "300 dpi quando não há graduação.",
    sides: "Lados",
    duplex: "Frente + verso",
    frontOnly: "Só a frente",
    multifeed: "Detecção de alimentação múltipla",
    shared: "Estas são suas configurações de Scanner: mudá-las aqui muda para todas as sessões de scanner.",
  },
  identifyWith: "Identificar com",
  model: "Modelo",
  noModel: "Nenhum modelo baixado",
  notDownloaded: "não baixado",
  localNote:
    "Roda neste computador: lê o nome, o número de colecionador e o ano impressos em cada carta e estima notas e condição. Sem preços nem outros candidatos.",
  localBack: {
    label: "Usar frente e verso na identificação",
    hint: "Junta a frente e o verso de cada carta e mostra os dois ao modelo: as cartas esportivas trazem o número, o ano e a coleção no verso. Ligado por padrão para cartas esportivas. Demora cerca do dobro por carta.",
  },
  writeTitles: {
    label: "Gerar títulos de anúncio otimizados (no máximo 80 caracteres)",
    agentHint:
      "Seu agente de IA também escreve o título do anúncio de cada carta, com o que os compradores procuram: a paralela e sua cor, o autógrafo, o número de série, RC. Ele fica salvo na carta, e eBay, Whatnot, Shopify e a exportação CSV o usam.",
    localHint:
      "O modelo olha cada carta mais uma vez e escreve o título do anúncio, com a paralela, o autógrafo, o número de série ou RC se os vir. Ele fica salvo na carta, e eBay, Whatnot, Shopify e a exportação CSV o usam. Demora cerca do dobro por carta.",
    needsModel:
      "Os modelos pequenos LFM não conseguem: inventam números de série e notas. Escolha acima um modelo Qwen3.5 ou Gemma 4.",
    templateMakes:
      "O modelo de título escolhido abaixo forma os títulos exatamente, com o que seu agente lê. Escolha Padrão para que o agente os escreva.",
    llmHint:
      "{service} também escreve o título do anúncio de cada carta, com o que os compradores procuram: a paralela e sua cor, o autógrafo, o número de série, RC. Ele fica salvo na carta, e eBay, Whatnot, Shopify e a exportação CSV o usam.",
    llmTemplateMakes:
      "O modelo de título escolhido abaixo forma os títulos exatamente, com o que {service} lê. Escolha Padrão para que {service} os escreva.",
  },
  titleTemplate: {
    label: "Modelo de título",
    default: "Padrão",
    defaultHint: "o primeiro que serve para cada carta",
    usual: "Título habitual",
    usualHint: "sem modelo",
    agentNote: "Seu agente mantém esta ordem e suas próprias palavras, e acrescenta o que falta.",
    localNote: "O modelo local escreve os títulos. O modelo de título forma os que ele não consegue escrever.",
    exactNote: "O modelo de título é seguido exatamente, com os detalhes que o modelo local vê na carta.",
    llmNote: "{service} mantém esta ordem e suas próprias palavras, e acrescenta o que falta.",
  },
  identifyAs: "Identificar como",
  grading: "Graduação",
  imagesPerCard: "Imagens por carta",
  pairingWarning: {
    single: {
      title: "Cada imagem vira uma carta.",
      text: "Se as imagens também incluem os versos, cada verso é analisado como outra carta, com suas próprias chamadas de API e seu preço. Nesse caso escolha “Pares frente + verso”.",
    },
    frontBack: {
      title: "Cada duas imagens formam uma carta.",
      text: "Frentes e versos são pareados pelo nome (card_front / card_back, card_F / card_B); senão, de dois em dois na ordem: frente, verso, frente, verso. Só com frentes, uma em cada duas cartas seria tomada pelo verso da anterior e ficaria de fora.",
    },
    odd: "Esta pasta tem um número ímpar de imagens ({count}): uma carta ficaria sem verso, ou os pares estão deslocados. Confira se não falta nenhum lado.",
  },
  conditionScale: "Escala de condição",
  priceStats: "Estatísticas de preço",
  readSlabs: "Ler etiquetas de slabs graduados",
  syncRemote: "Sincronizar com o Ximilar Cards Cloud",
  known: {
    title: "Mais rápido e mais preciso",
    intro:
      "Diga ao Ximilar o que você já sabe sobre as cartas, para ele não ter que descobrir. Marque só o que vale para todas as imagens: um valor errado piora as correspondências.",
    skipDetection: "Pular detecção",
    skipDetectionHint:
      "Para imagens já recortadas na carta: cada imagem é enviada como a própria carta, então o Ximilar não a procura na foto.",
    skipDetectionSlab: "As etiquetas de slab são achadas pela detecção, então podem não ser lidas.",
    everyCard: {
      tcg: "Todas são cartas colecionáveis",
      sport: "Todas são cartas esportivas",
      comics: "Todas são quadrinhos",
      slab: "Todas são slabs graduados",
    },
    cardType: "Tipo de carta",
    sendsCategory: "Envia a categoria “{category}”.",
    chooseTypeFirst: "Escolha um tipo em “Identificar como” primeiro; a Detecção automática deixa isso para o Ximilar.",
    frontSide: "Frente",
    frontSideHint: "As imagens mostram a frente (versos enviados com “frente e verso” são marcados como verso).",
    upright: "Na posição certa",
    uprightHint:
      "Nenhuma carta está girada ou de cabeça para baixo. Caso contrário, o Ximilar endireita cada carta antes de identificá-la.",
    game: "Jogo",
    alphabet: "Alfabeto",
    gameNote:
      "O jogo limita a busca às cartas dele; o alfabeto (ex. japonês para impressões japonesas) evita que as cartas correspondam à versão de outro idioma.",
    gameNoAlphabet:
      "Com um jogo definido, o Ximilar não lê mais o alfabeto e assume o latino: escolha-o para impressões em outras escritas.",
    sport: "Esporte",
    sportNote: "Limita a busca às cartas desse esporte.",
  },
  subcategory: {
    anyGame: "Qualquer jogo",
    anySport: "Qualquer esporte",
    readFromCard: "O Ximilar lê isso da carta",
  },
  alphabets: {
    detect: "Detectar",
    latin: "Latino",
    latinHint: "Inglês, idiomas europeus",
    japanese: "Japonês",
    chinese: "Chinês",
    korean: "Coreano",
    russian: "Russo",
    thai: "Tailandês",
  },
  more: {
    label: "Mais opções",
    summary: "— o que você sabe sobre as cartas, frente e verso, Magic AI, endpoint personalizado",
  },
  bothSides: {
    label: "Identificar pela frente e pelo verso",
    csv: "Usa a coluna de imagem do verso do CSV.",
    paired:
      "Imagens chamadas <code>card_F.jpg</code> e <code>card_B.jpg</code> (ou front/back) são pareadas pelo nome; caso contrário, imagens consecutivas.",
    why: "O verso vai para o reconhecimento junto com a frente — isso ajuda as cartas esportivas, cujo verso traz o jogador, o ano e o número.",
    frontOnly: "A identificação “{type}” lê só a frente: os versos são todos iguais.",
    magicAi: "Magic AI para cartas esportivas",
    magicAiHint:
      "Quando uma carta esportiva não está no banco de dados do Ximilar, um modelo de IA a identifica pelas imagens. Créditos extras de API só são usados quando ele roda.",
    magicAiSportOnly: "Vale só para cartas esportivas.",
    autoNote:
      "A Detecção automática identifica uma carta em uma chamada; uma carta esportiva é então enviada também ao Sports ID para estas opções (uma chamada a mais).",
    customEndpoint: "Endpoint personalizado (opcional)",
    customEndpointHint:
      "Um endpoint de reconhecimento que o Ximilar configurou para você. Ele recebe a mesma requisição que o padrão (frente e verso, se escolhido acima), e as respostas são lidas como “{type}”.",
    customEndpointHintAuto:
      "Um endpoint de reconhecimento que o Ximilar configurou para você. Ele recebe a mesma requisição que o padrão (frente e verso, se escolhido acima), e as respostas são lidas como o tipo de carta detectado.",
  },
  options: {
    dpiIdentification: "identificação",
    dpiGrading: "graduação",
    tradingCards: "cartas colecionáveis",
    sportsCards: "cartas esportivas",
    apiOnly: "só API",
    multifeedOffHint: "recomendado para cartas",
    multifeedDefault: "Padrão do driver",
    single: "Uma imagem por carta",
    frontBack: "Pares frente + verso",
  },
  openSettings: "Abrir Configurações",
  remote: {
    label: "Continuar uma sessão do Cards Cloud (opcional)",
    placeholder: "ID ou link da sessão",
    untitled: "Sem título",
    found: { one: "“{name}” · {count} carta", other: "“{name}” · {count} cartas" },
    paste: "Cole o ID da sessão ou o link dela do Ximilar App.",
    added: "{found}. As novas cartas são adicionadas a ela.",
    addedSkips:
      "{found}. As novas cartas são adicionadas a ela; imagens que ela já tem (comparadas pelo nome do arquivo) são ignoradas.",
    lookingUp: "Buscando…",
    hint: "Adiciona as cartas a uma sessão iniciada antes, ex. em outro computador.",
    hintSkips:
      "Adiciona as cartas a uma sessão iniciada antes, ex. em outro computador; imagens que ela já tem (comparadas pelo nome do arquivo) são ignoradas.",
  },
  task: "Tarefa",
  gradeWith: "Graduar com",
  cropWith: "Recortar com",
  crop: {
    folder: "Salvar os recortes em",
    choose: "Escolha a pasta onde salvar as cartas recortadas.",
    hint: "Arquivos com o nome das imagens da carta; um nome já usado recebe _2, _3…",
    level: "Equilibrar as cores e aumentar a nitidez",
    levelHint: "Desligado: a carta como foi digitalizada, só recortada e endireitada.",
    also: "Salvar também as cartas recortadas",
    alsoHint:
      "Cada carta recortada da imagem e endireitada, como imagens em uma pasta. Uma chamada à API a mais por carta.",
    format: "Tipo de arquivo",
    formats: {
      jpg: "Pequeno, abre em qualquer lugar",
      png: "Sem perda, arquivos maiores",
      webp: "Como a Ximilar envia: o menor",
      webpCut: "Sem perda: nítido, arquivos maiores",
    },
  },
  needsAgents:
    "Ative os agentes de IA, com “Executar e revisar”, nas Configurações para que seu agente possa identificar as cartas.",
  agentNote:
    "Seu agente de IA lê cada carta pelas imagens: peça a ele, ex. no Claude, que identifique as cartas desta sessão no Cardloader.",
  agentInstructions: {
    label: "Instruções para o agente de IA",
    hint: "Dadas ao seu agente com as cartas desta sessão, depois das de Configurações › Agentes de IA.",
    placeholder: "ex.: 2024 Topps Chrome: diferencie os refractors Wave, Lava e Shimmer pelo fundo.",
  },
  agentHint: "Claude ou outro agente conectado por MCP",
  llm: {
    hint: "OpenAI, Claude ou OpenRouter, com sua chave de API",
    service: "Serviço",
    noKey: "sem chave de API",
    fromSettings: "{model} (das Configurações)",
    showModels: "Mostrar os modelos do serviço",
    note: "{service} recebe as imagens de cada carta pela API, com a sua chave, e lê o nome, a coleção, o número e o ano. A cobrança é por token. Sem preços nem outros candidatos.",
    backHint:
      "Junta a frente e o verso de cada carta e envia os dois: as cartas esportivas trazem o número, o ano e a coleção no verso. Ligado por padrão para cartas esportivas. Mais tokens por carta.",
    gradeNote:
      "{service} avalia cada lado da carta, e o Cardloader calcula a nota dela. É uma estimativa a partir de imagens, não a nota de uma empresa de graduação.",
    shared: "As tarefas de LLM desta sessão usam o mesmo serviço e modelo.",
  },
  whatToDo: "O que fazer",
  tasks: { identify: "Identificar", prices: "Preços", grade: "Graduar", crop: "Recortar" },
  taskHints: {
    identify: "Nome, coleção e número",
    prices: "Por quanto cada carta é vendida",
    grade: "Uma nota ou a condição",
    crop: "Recortada e endireitada",
  },
  needsIdentify: "Requer Identificar",
  keepOne: "Uma sessão faz pelo menos uma destas tarefas.",
  identifyLocked: "Esta sessão tem cartas: continua identificando-as, ou continua sem identificar.",
  priceWith: "Preços com",
  priceEngines: {
    ximilar: "Estatísticas de preço da Ximilar",
    ebay: "Anúncios do eBay",
    agent: "Agente de IA (MCP)",
    ebay_local: "Anúncios do eBay + modelo local",
    ebay_agent: "Anúncios do eBay + agente de IA (MCP)",
  },
  priceHints: {
    ximilar: "Vêm com a identificação da Ximilar",
    ebay: "A mediana dos anúncios ativos da carta",
    agent: "Claude ou outro agente conectado por MCP",
    ebay_local: "O modelo local fica com os anúncios que são a carta",
    ebay_agent: "Seu agente confere os anúncios e as fotos deles",
  },
  priceNotes: {
    ximilar: "Os preços de mercado da Ximilar vêm com cada identificação, sem custo extra.",
    ebay: "Depois que uma carta é identificada, o Cardloader busca os anúncios ativos de preço fixo dela no eBay com o seu keyset do eBay e usa a mediana como preço. Os anúncios ficam na carta.",
    agent:
      "Seu agente de IA define o preço de cada carta depois que ela é identificada: peça a ele, ex. no Claude, que defina o preço das cartas desta sessão no Cardloader.",
    ebay_local:
      "Depois que uma carta é identificada, o Cardloader busca os anúncios ativos de preço fixo dela no eBay com o seu keyset do eBay. O modelo local lê os títulos e fica com os que são esta carta (a mesma carta, variante e nota; sem lotes), e a mediana deles vira o preço. Os anúncios ficam na carta, com os descartados em cinza.",
    ebay_agent:
      "Depois que uma carta é identificada, o Cardloader busca os anúncios ativos de preço fixo dela no eBay com o seu keyset do eBay e os entrega ao seu agente de IA, com as fotos deles e as da carta. O agente fica com os anúncios que são esta carta e a mediana deles vira o preço: peça a ele, ex. no Claude, que defina o preço das cartas desta sessão no Cardloader.",
  },
  needsEbay:
    "Adicione seu keyset do eBay nas Configurações para que o Cardloader possa buscar preços nos anúncios do eBay.",
  needsAgentsPrices:
    "Ative os agentes de IA, com “Executar e revisar”, nas Configurações para que seu agente possa definir o preço das cartas.",
  needsAgentsGrade:
    "Ative os agentes de IA, com “Executar e revisar”, nas Configurações para que seu agente possa graduar as cartas.",
  needsAgentsCrop:
    "Ative os agentes de IA, com “Executar e revisar”, nas Configurações para que seu agente possa recortar as cartas.",
  agentGradeNote:
    "Seu agente de IA avalia cada lado da carta, e o Cardloader calcula a nota dela: peça a ele, ex. no Claude, que gradue as cartas desta sessão no Cardloader. É uma estimativa a partir de imagens, não a nota de uma empresa de graduação.",
  gradeWhat: "O que graduar",
  sameModel: "O mesmo modelo identifica as cartas.",
  cropNotes: {
    ximilar: "A Ximilar recorta cada carta da sua digitalização e a endireita: mais uma chamada à API por carta.",
    local:
      "O modelo neste computador encontra os cantos de cada carta, e o Cardloader a recorta e endireita. Sem chamadas à API; a precisão do recorte depende do modelo.",
    agent:
      "Seu agente de IA encontra os cantos de cada carta, e o Cardloader a recorta e endireita: peça a ele, ex. no Claude, que recorte as cartas desta sessão no Cardloader.",
    llm: "{service} encontra os cantos de cada carta, e o Cardloader a recorta e endireita. A precisão do recorte depende do modelo.",
  },
  missing: {
    csv: "Escolha o arquivo CSV a importar.",
    csvUnreadable: "Não é possível ler o arquivo CSV.",
  },
};
export default messages;
