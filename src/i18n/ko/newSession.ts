import type { Messages } from "..";
import type en from "../en/newSession";

const messages: Messages<typeof en> = {
  title: {
    new: "새 세션",
    edit: "세션 설정",
    duplicate: "세션 복제",
  },
  copyName: "{name}(사본)",
  importing: "가져오는 중…",
  import: "가져오기",
  create: "만들기",
  importAndRun: "가져오고 실행",
  importAndRunTitle: "가져온 다음 이미지를 분석하고 아래 설정대로 업로드합니다",
  createAndRun: "만들고 실행",
  needsToken: "세션을 실행하기 전에 설정에서 Ximilar API 토큰을 입력하세요.",
  needsModel: "이 세션을 실행하기 전에 설정에서 로컬 모델을 다운로드하세요.",
  needsLlmKey: "이 세션을 실행하기 전에 설정에서 {service} API 키를 추가하세요.",
  editNote:
    "변경 사항은 지금부터 분석하는 카드에 적용됩니다. 이미 분석한 카드는 결과가 유지됩니다. 같은 소스를 다른 설정으로 다시 분석하려면 <b>복제</b>를 사용하세요.",
  name: "이름",
  source: "소스",
  sources: {
    folder: "폴더의 이미지 분석",
    watch_folder: "다른 앱이 저장하는 이미지를 바로 분석",
    scanner: "카드 묶음 스캔(예: fi-8170)",
    csv: "스프레드시트에서 카드 또는 이미지 경로 가져오기",
  },
  browse: "찾아보기",
  csv: {
    label: "CSV 파일",
    help: "한 행에 카드 한 장. 카드 이름(및 세트, 번호, 가격, 등급…)이 있는 행은 식별된 카드로 가져오고, 이미지 경로만 있는 행은 분석합니다. cardloader CSV 내보내기 파일은 그대로 다시 가져올 수 있습니다.",
    reanalyze: "식별된 행 {count}개의 이미지를 다시 분석",
    summary: "<b>{rows}</b>: {cards} 가져오기, {images} 분석.",
    summarySkipped: "<b>{rows}</b>: {cards} 가져오기, {images} 분석, 빈 행 {skipped}개 건너뜀.",
    rows: { other: "{count}행" },
    identifiedCards: { other: "식별된 카드 {count}장" },
    images: { other: "이미지 {count}개" },
    missingImages: { other: "{count}개 행이 없는 이미지를 가리킵니다." },
    columns: "열: {columns}",
  },
  folder: {
    label: "폴더",
    chooseWatch: "스캔 앱이 이미지를 저장하는 폴더를 선택하세요.",
    choose: "카드 이미지가 있는 폴더를 선택하세요.",
    noImages: "이 폴더에 이미지가 없습니다(JPEG, PNG, WebP, TIFF 또는 BMP).",
    found: { other: "이미지 {count}개 찾음" },
    foundWatching: {
      other: "이미지 {count}개 찾음 — 세션이 실행되는 동안 새 이미지도 가져옵니다",
    },
  },
  cost: {
    local: "이 컴퓨터에서 식별, API 호출 없음",
    calls: { other: "API 호출 약 {count}회" },
    callsCloud: { other: "Cards Cloud용 API 호출 약 {count}회" },
    callsMagicAi: {
      other: "API 호출 약 {count}회(Magic AI 사용 시 늘어날 수 있음)",
    },
    localGrade: "이 컴퓨터에서 그레이딩, API 호출 없음",
    agentGrade: "AI 에이전트가 그레이딩, API 호출 없음",
    none: "API 호출 없음",
    agent: "AI 에이전트가 식별, API 호출 없음",
    llm: "Ximilar API 호출 없음, 토큰 요금은 {service}에서 청구",
    callsLlm: { other: "Ximilar API 호출 약 {count}회, {service} 토큰 별도" },
  },
  scanner: {
    label: "스캐너",
    searching: "찾는 중…",
    noneFound: "스캐너를 찾지 못함",
    resolution: "해상도",
    dpiWhenNotGrading: "그레이딩하지 않을 때는 300 dpi.",
    sides: "면",
    duplex: "앞면 + 뒷면",
    frontOnly: "앞면만",
    multifeed: "중복 급지 감지",
    shared: "이 값은 스캐너 설정입니다. 여기서 바꾸면 모든 스캐너 세션에 적용됩니다.",
  },
  identifyWith: "식별 방법",
  model: "모델",
  noModel: "다운로드한 모델 없음",
  notDownloaded: "다운로드 안 됨",
  localNote:
    "이 컴퓨터에서 실행: 각 카드에 인쇄된 이름, 컬렉터 번호, 연도를 읽고 등급과 상태를 추정합니다. 가격과 다른 후보는 없습니다.",
  localBack: {
    label: "앞면과 뒷면으로 식별",
    hint: "각 카드의 앞면과 뒷면을 짝지어 모델에 함께 보여 줍니다. 스포츠 카드는 뒷면에 카드 번호, 연도, 세트가 인쇄되어 있습니다. 스포츠 카드는 기본으로 켜져 있습니다. 카드당 시간이 약 두 배 걸립니다.",
  },
  writeTitles: {
    label: "최적화된 리스팅 제목 만들기(최대 80자)",
    agentHint:
      "AI 에이전트가 구매자가 검색하는 내용(패러렐과 색상, 사인, 시리얼 번호, RC 등)을 담아 각 카드의 리스팅 제목도 씁니다. 제목은 카드에 저장되며 eBay, Whatnot, Shopify, CSV 내보내기에 사용됩니다.",
    localHint:
      "모델이 각 카드를 한 번 더 보고, 패러렐, 사인, 시리얼 번호, RC가 보이면 이를 담아 리스팅 제목을 씁니다. 제목은 카드에 저장되며 eBay, Whatnot, Shopify, CSV 내보내기에 사용됩니다. 카드당 시간이 약 두 배 걸립니다.",
    needsModel:
      "작은 LFM 모델로는 할 수 없습니다. 시리얼 번호와 등급을 지어내기 때문입니다. 위에서 Qwen3.5 또는 Gemma 4 모델을 선택하세요.",
    templateMakes:
      "아래에서 선택한 제목 템플릿이 에이전트가 읽은 내용으로 제목을 그대로 만듭니다. 에이전트가 쓰게 하려면 기본값을 선택하세요.",
    llmHint:
      "{service}에서 구매자가 검색하는 내용(패러렐과 색상, 사인, 시리얼 번호, RC 등)을 담아 각 카드의 리스팅 제목도 씁니다. 제목은 카드에 저장되며 eBay, Whatnot, Shopify, CSV 내보내기에 사용됩니다.",
    llmTemplateMakes:
      "아래에서 선택한 제목 템플릿이 {service}에서 읽은 내용으로 제목을 그대로 만듭니다. {service}에서 쓰게 하려면 기본값을 선택하세요.",
  },
  titleTemplate: {
    label: "제목 템플릿",
    default: "기본값",
    defaultHint: "카드에 맞는 첫 번째 템플릿",
    usual: "기존 제목",
    usualHint: "템플릿 없음",
    agentNote: "에이전트는 이 순서와 직접 쓴 단어를 유지하고 빠진 것을 더합니다.",
    localNote: "제목은 모델이 씁니다. 쓰지 못한 제목은 템플릿으로 만듭니다.",
    exactNote: "모델이 카드에서 본 내용으로 템플릿을 그대로 따릅니다.",
    llmNote: "{service}에서 이 순서와 직접 쓴 단어를 유지하고 빠진 것을 더합니다.",
  },
  identifyAs: "식별 유형",
  grading: "그레이딩",
  imagesPerCard: "카드당 이미지",
  pairingWarning: {
    single: {
      title: "이미지 하나가 카드 한 장이 됩니다.",
      text: "이미지에 뒷면도 들어 있으면 뒷면마다 다른 카드로 분석되어 API 호출과 가격이 따로 붙습니다. 그럴 때는 ‘앞면 + 뒷면 쌍’을 선택하세요.",
    },
    frontBack: {
      title: "이미지 두 개가 카드 한 장이 됩니다.",
      text: "앞면과 뒷면은 이름(card_front / card_back, card_F / card_B)으로 짝을 짓고, 없으면 순서대로 두 개씩(앞, 뒤, 앞, 뒤) 짝을 짓습니다. 앞면만 있으면 카드 두 장 중 한 장이 앞 카드의 뒷면으로 처리되어 빠집니다.",
    },
    odd: "이 폴더의 이미지 수가 홀수({count}개)입니다. 뒷면 없는 카드가 한 장 생기거나 짝이 밀려 있습니다. 빠진 면이 없는지 확인하세요.",
  },
  conditionScale: "상태 기준",
  priceStats: "가격 통계",
  readSlabs: "그레이딩 슬랩 라벨 읽기",
  syncRemote: "Ximilar Cards Cloud에 동기화",
  known: {
    title: "더 빠르고 정확하게",
    intro:
      "카드에 대해 이미 아는 정보를 Ximilar에 알려 주면 그 부분을 건너뜁니다. 모든 이미지에 해당하는 항목만 체크하세요. 잘못된 값은 일치 결과를 나쁘게 만듭니다.",
    skipDetection: "감지 건너뛰기",
    skipDetectionHint:
      "이미 카드에 맞춰 잘린 이미지용: 각 이미지를 카드 자체로 보내므로 Ximilar가 사진에서 카드를 찾지 않습니다.",
    skipDetectionSlab: "슬랩 라벨은 감지로 찾기 때문에 읽히지 않을 수 있습니다.",
    everyCard: {
      tcg: "모든 카드가 트레이딩 카드",
      sport: "모든 카드가 스포츠 카드",
      comics: "모든 카드가 만화",
      slab: "모든 카드가 그레이딩 슬랩",
    },
    cardType: "카드 유형",
    sendsCategory: "카테고리 “{category}”를 보냅니다.",
    chooseTypeFirst: "먼저 “식별 유형”에서 유형을 선택하세요. 자동 감지는 Ximilar에 맡깁니다.",
    frontSide: "앞면",
    frontSideHint: "이미지가 앞면을 보여 줍니다(“앞면과 뒷면으로 식별”로 보낸 뒷면은 뒷면으로 표시됩니다).",
    upright: "똑바로 놓임",
    uprightHint: "회전되거나 거꾸로 된 카드가 없습니다. 체크하지 않으면 Ximilar가 식별 전에 각 카드를 똑바로 돌립니다.",
    game: "게임",
    alphabet: "문자",
    gameNote:
      "게임을 지정하면 해당 게임의 카드로 검색 범위가 좁혀집니다. 문자(예: 일본판은 일본어)를 지정하면 다른 언어판과 잘못 일치하지 않습니다.",
    gameNoAlphabet:
      "게임을 지정하면 Ximilar는 문자를 읽지 않고 라틴 문자로 가정합니다. 다른 문자로 인쇄된 카드라면 문자를 선택하세요.",
    sport: "스포츠",
    sportNote: "해당 스포츠의 카드로 검색 범위를 좁힙니다.",
  },
  subcategory: {
    anyGame: "모든 게임",
    anySport: "모든 스포츠",
    readFromCard: "Ximilar가 카드에서 읽음",
  },
  alphabets: {
    detect: "감지",
    latin: "라틴 문자",
    latinHint: "영어, 유럽 언어",
    japanese: "일본어",
    chinese: "중국어",
    korean: "한국어",
    russian: "러시아어",
    thai: "태국어",
  },
  more: {
    label: "추가 옵션",
    summary: "— 카드에 대해 아는 정보, 앞면과 뒷면, Magic AI, 사용자 지정 엔드포인트",
  },
  bothSides: {
    label: "앞면과 뒷면으로 식별",
    csv: "CSV의 뒷면 이미지 열을 사용합니다.",
    paired:
      "<code>card_F.jpg</code>와 <code>card_B.jpg</code>(또는 front/back)처럼 이름이 붙은 이미지는 이름으로 짝지어지고, 그렇지 않으면 연속된 이미지끼리 짝지어집니다.",
    why: "뒷면이 앞면과 함께 인식에 사용됩니다 — 뒷면에 선수, 연도, 번호가 있는 스포츠 카드에 도움이 됩니다.",
    frontOnly: "{type} 식별은 앞면만 읽습니다. 뒷면이 모두 비슷하기 때문입니다.",
    magicAi: "스포츠 카드용 Magic AI",
    magicAiHint:
      "스포츠 카드가 Ximilar 데이터베이스에 없으면 AI 모델이 대신 이미지로 식별합니다. 추가 API 크레딧은 실행될 때만 사용됩니다.",
    magicAiSportOnly: "스포츠 카드에만 적용됩니다.",
    autoNote:
      "자동 감지는 호출 한 번으로 카드를 식별합니다. 이 옵션을 쓰면 스포츠 카드는 Sports ID에도 보내집니다(호출 1회 추가).",
    customEndpoint: "사용자 지정 엔드포인트(선택)",
    customEndpointHint:
      "Ximilar가 설정해 준 인식 엔드포인트입니다. 표준 엔드포인트와 같은 요청(위에서 선택했다면 앞면과 뒷면)을 받으며, 응답은 “{type}”(으)로 읽습니다.",
    customEndpointHintAuto:
      "Ximilar가 설정해 준 인식 엔드포인트입니다. 표준 엔드포인트와 같은 요청(위에서 선택했다면 앞면과 뒷면)을 받으며, 응답은 감지된 카드 유형으로 읽습니다.",
  },
  options: {
    dpiIdentification: "식별",
    dpiGrading: "그레이딩",
    tradingCards: "트레이딩 카드",
    sportsCards: "스포츠 카드",
    apiOnly: "API 전용",
    multifeedOffHint: "카드에 권장",
    multifeedDefault: "드라이버 기본값",
    single: "카드당 이미지 1개",
    frontBack: "앞면 + 뒷면 쌍",
  },
  openSettings: "설정 열기",
  remote: {
    label: "Cards Cloud 세션 이어서 하기(선택)",
    placeholder: "세션 ID 또는 링크",
    untitled: "제목 없음",
    found: { other: "“{name}” · 카드 {count}장" },
    paste: "Ximilar App에서 세션 ID나 링크를 복사해 붙여 넣으세요.",
    added: "{found}. 새 카드가 이 세션에 추가됩니다.",
    addedSkips: "{found}. 새 카드가 이 세션에 추가되며, 이미 있는 이미지(파일 이름으로 비교)는 건너뜁니다.",
    lookingUp: "찾는 중…",
    hint: "이전에 시작한 세션(예: 다른 컴퓨터에서)에 카드를 추가합니다.",
    hintSkips:
      "이전에 시작한 세션(예: 다른 컴퓨터에서)에 카드를 추가하며, 이미 있는 이미지(파일 이름으로 비교)는 건너뜁니다.",
  },
  task: "작업",
  gradeWith: "그레이딩 방법",
  cropWith: "자르기 방법",
  crop: {
    folder: "자른 이미지 저장 위치",
    choose: "잘라낸 카드를 저장할 폴더를 고르세요.",
    hint: "카드 이미지 이름의 파일. 같은 이름이 있으면 _2, _3…이 붙습니다",
    level: "색을 고르게 하고 선명하게",
    levelHint: "끄면: 스캔한 그대로 잘라내고 똑바로 맞추기만 합니다.",
    also: "잘라낸 이미지도 저장",
    alsoHint: "카드마다 이미지에서 잘라내고 똑바로 맞춰 폴더에 이미지로 저장합니다. 카드당 API 호출이 1회 늘어납니다.",
    format: "파일 형식",
    formats: {
      jpg: "작고 어디서나 열림",
      png: "무손실, 파일이 큼",
      webp: "Ximilar가 보낸 그대로: 가장 작음",
      webpCut: "무손실: 선명함, 파일이 큼",
    },
  },
  needsAgents: "에이전트가 카드를 식별할 수 있도록 설정에서 AI 에이전트를 ‘실행 및 검토’와 함께 켜세요.",
  agentNote:
    "AI 에이전트가 이미지로 카드를 하나씩 읽습니다. Claude 등에서 ‘Cardloader의 이 세션 카드를 식별해 줘’라고 요청하세요.",
  agentInstructions: {
    label: "AI 에이전트 지시사항",
    hint: "이 세션의 카드와 함께, 설정 › AI 에이전트의 지시사항 다음에 전달됩니다.",
    placeholder: "예: 2024 Topps Chrome: Wave, Lava, Shimmer 리프랙터를 배경으로 구별하세요.",
  },
  agentHint: "MCP로 연결한 Claude 등의 에이전트",
  llm: {
    hint: "OpenAI, Claude 또는 OpenRouter, 내 API 키 사용",
    service: "서비스",
    noKey: "API 키 없음",
    fromSettings: "{model}(설정 값)",
    showModels: "서비스의 모델 보기",
    note: "각 카드의 이미지를 내 키로 API를 통해 {service}에 보내 이름, 세트, 번호, 연도를 읽습니다. 요금은 토큰 단위로 청구됩니다. 가격과 다른 후보는 없습니다.",
    backHint:
      "각 카드의 앞면과 뒷면을 짝지어 둘 다 보냅니다. 스포츠 카드는 뒷면에 카드 번호, 연도, 세트가 인쇄되어 있습니다. 스포츠 카드는 기본으로 켜져 있습니다. 카드당 토큰이 늘어납니다.",
    gradeNote:
      "{service}에서 카드의 각 면을 평가하고, Cardloader가 카드의 등급을 계산합니다. 이미지로 추정한 것이며, 감정 회사의 등급이 아닙니다.",
    shared: "이 세션의 LLM 작업은 같은 서비스와 모델을 사용합니다.",
  },
  whatToDo: "할 일",
  tasks: { identify: "식별", prices: "가격", grade: "그레이딩", crop: "자르기" },
  taskHints: {
    identify: "이름, 세트, 번호",
    prices: "카드마다 팔리는 가격",
    grade: "등급 또는 상태",
    crop: "잘라내고 똑바로 맞춤",
  },
  needsIdentify: "식별 필요",
  keepOne: "세션은 이 중 하나 이상을 합니다.",
  identifyLocked: "이 세션에는 카드가 있습니다: 식별 여부는 바꿀 수 없습니다.",
  priceWith: "가격 산정 방법",
  priceEngines: {
    ximilar: "Ximilar 가격 통계",
    ebay: "eBay 판매 목록",
    agent: "AI 에이전트(MCP)",
    ebay_local: "eBay 판매 목록 + 로컬 모델",
    ebay_agent: "eBay 판매 목록 + AI 에이전트(MCP)",
  },
  priceHints: {
    ximilar: "Ximilar 식별과 함께 제공",
    ebay: "카드의 판매 중 목록 가격의 중앙값",
    agent: "MCP로 연결한 Claude 등의 에이전트",
    ebay_local: "로컬 모델이 이 카드의 목록만 남깁니다",
    ebay_agent: "에이전트가 목록과 사진을 확인합니다",
  },
  priceNotes: {
    ximilar: "Ximilar의 시세는 식별할 때마다 추가 비용 없이 함께 제공됩니다.",
    ebay: "카드가 식별되면 Cardloader가 eBay 키셋으로 그 카드의 판매 중인 고정가 eBay 목록을 검색하고 그 중앙값을 가격으로 정합니다. 목록은 카드에 남습니다.",
    agent:
      "AI 에이전트가 식별된 카드마다 가격을 매깁니다. Claude 등에서 ‘Cardloader의 이 세션 카드 가격을 매겨 줘’라고 요청하세요.",
    ebay_local:
      "카드가 식별되면 Cardloader가 eBay 키셋으로 그 카드의 판매 중인 고정가 eBay 목록을 검색합니다. 로컬 모델이 제목을 읽고 이 카드인 목록(같은 카드, 변형, 등급. 묶음 판매 제외)만 남기며, 그 중앙값이 가격이 됩니다. 목록은 카드에 남고 제외된 목록은 회색으로 표시됩니다.",
    ebay_agent:
      "카드가 식별되면 Cardloader가 eBay 키셋으로 그 카드의 판매 중인 고정가 eBay 목록을 검색해 목록 사진, 카드 사진과 함께 AI 에이전트에게 넘깁니다. 에이전트가 이 카드인 목록만 남기고 그 중앙값이 가격이 됩니다. Claude 등에서 ‘Cardloader의 이 세션 카드 가격을 매겨 줘’라고 요청하세요.",
  },
  needsEbay: "Cardloader가 eBay 목록에서 가격을 검색할 수 있도록 설정에서 eBay 키셋을 추가하세요.",
  needsAgentsPrices: "에이전트가 카드 가격을 매길 수 있도록 설정에서 AI 에이전트를 ‘실행 및 검토’와 함께 켜세요.",
  needsAgentsGrade: "에이전트가 카드를 그레이딩할 수 있도록 설정에서 AI 에이전트를 ‘실행 및 검토’와 함께 켜세요.",
  needsAgentsCrop: "에이전트가 카드를 자를 수 있도록 설정에서 AI 에이전트를 ‘실행 및 검토’와 함께 켜세요.",
  agentGradeNote:
    "AI 에이전트가 카드의 각 면을 평가하고, Cardloader가 카드의 등급을 계산합니다. Claude 등에서 ‘Cardloader의 이 세션 카드를 그레이딩해 줘’라고 요청하세요. 이미지로 추정한 것이며, 감정 회사의 등급이 아닙니다.",
  gradeWhat: "그레이딩 대상",
  sameModel: "같은 모델이 카드를 식별합니다.",
  cropNotes: {
    ximilar: "Ximilar가 스캔에서 각 카드를 잘라내고 똑바로 맞춥니다. 카드당 API 호출이 한 번 더 듭니다.",
    local:
      "이 컴퓨터의 모델이 각 카드의 네 모서리를 찾고, Cardloader가 잘라내어 똑바로 맞춥니다. API 호출 없음. 자르기의 정확도는 모델에 따라 다릅니다.",
    agent:
      "AI 에이전트가 각 카드의 네 모서리를 찾고, Cardloader가 잘라내어 똑바로 맞춥니다. Claude 등에서 ‘Cardloader의 이 세션 카드를 잘라 줘’라고 요청하세요.",
    llm: "{service}에서 각 카드의 네 모서리를 찾고, Cardloader가 잘라내어 똑바로 맞춥니다. 자르기의 정확도는 모델에 따라 다릅니다.",
  },
  missing: {
    csv: "가져올 CSV 파일을 선택하세요.",
    csvUnreadable: "CSV 파일을 읽을 수 없습니다.",
  },
};
export default messages;
