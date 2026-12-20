import type { Messages } from "..";
import type en from "../en/newSession";

const messages: Messages<typeof en> = {
  title: {
    new: "新しいセッション",
    edit: "セッションの設定",
    duplicate: "セッションを複製",
  },
  copyName: "{name}（コピー）",
  importing: "インポート中…",
  import: "インポート",
  create: "作成",
  importAndRun: "インポートして実行",
  importAndRunTitle: "インポートしてから、下の設定どおりに画像を解析・アップロードします",
  createAndRun: "作成して実行",
  needsToken: "セッションを実行する前に、設定でXimilar APIトークンを入力してください。",
  needsModel: "このセッションを実行する前に、設定でローカルモデルをダウンロードしてください。",
  needsLlmKey: "このセッションを実行する前に、設定で{service}のAPIキーを追加してください。",
  editNote:
    "変更はこれ以降に解析するカードに適用されます。解析済みのカードの結果はそのままです。同じ取り込み元を別の設定で解析し直すには<b>複製</b>を使ってください。",
  name: "名前",
  source: "取り込み元",
  sources: {
    folder: "フォルダー内の画像を解析",
    watch_folder: "ほかのアプリが保存した画像を順次解析",
    scanner: "カードの束をスキャン（例：fi-8170）",
    csv: "スプレッドシートからカードや画像パスをインポート",
  },
  browse: "参照",
  csv: {
    label: "CSVファイル",
    help: "1行に1枚のカードです。カード名（とセット、番号、価格、グレードなど）がある行は識別済みのカードとしてインポートされ、画像パスだけの行は解析されます。CardloaderのCSVエクスポートはそのままの状態でインポートし直せます。",
    reanalyze: "識別済みの{count}行の画像を再解析する",
    summary: "<b>{rows}</b>：インポート {cards}、解析 {images}。",
    summarySkipped: "<b>{rows}</b>：インポート {cards}、解析 {images}、空行{skipped}件をスキップ。",
    rows: { other: "{count}行" },
    identifiedCards: { other: "識別済みカード{count}枚" },
    images: { other: "画像{count}枚" },
    missingImages: { other: "{count}行が存在しない画像を指しています。" },
    columns: "列：{columns}",
  },
  folder: {
    label: "フォルダー",
    chooseWatch: "スキャンアプリが画像を保存するフォルダーを選択してください。",
    choose: "カード画像のあるフォルダーを選択してください。",
    noImages: "このフォルダーには画像（JPEG、PNG、WebP、TIFF、BMP）がありません。",
    found: { other: "{count}枚の画像が見つかりました" },
    foundWatching: {
      other: "{count}枚の画像が見つかりました — セッションの実行中は新しい画像も取り込まれます",
    },
  },
  cost: {
    local: "このパソコン上で識別、API呼び出しなし",
    calls: { other: "API呼び出し約{count}回" },
    callsCloud: { other: "Cards Cloud用にAPI呼び出し約{count}回" },
    callsMagicAi: {
      other: "API呼び出し約{count}回（Magic AIで増える場合があります）",
    },
    localGrade: "このパソコン上でグレーディング、API呼び出しなし",
    agentGrade: "AIエージェントがグレーディング、API呼び出しなし",
    none: "API呼び出しなし",
    agent: "AIエージェントが識別、API呼び出しなし",
    llm: "Ximilar API呼び出しなし（トークン代は{service}が請求）",
    callsLlm: { other: "Ximilar API呼び出し約{count}回と{service}のトークン" },
  },
  scanner: {
    label: "スキャナー",
    searching: "検索中…",
    noneFound: "スキャナーが見つかりません",
    resolution: "解像度",
    dpiWhenNotGrading: "グレーディングしない場合は300 dpiです。",
    sides: "読み取り面",
    duplex: "表面＋裏面",
    frontOnly: "表面のみ",
    multifeed: "重送検知",
    shared: "これはスキャナーの共通設定です。ここで変更すると、すべてのスキャナーセッションに反映されます。",
  },
  identifyWith: "識別方法",
  model: "モデル",
  noModel: "ダウンロード済みのモデルがありません",
  notDownloaded: "未ダウンロード",
  localNote:
    "このパソコン上で動作します。各カードに印刷された名前、コレクター番号、年を読み取り、グレードとコンディションを推定します。価格やほかの候補は表示されません。",
  localBack: {
    label: "表面と裏面で識別する",
    hint: "各カードの表面と裏面を組にして、両方をモデルに見せます。スポーツカードは裏面にカード番号、年、セットが印刷されています。スポーツカードでは既定でオンです。1枚あたりの時間はおよそ2倍になります。",
  },
  writeTitles: {
    label: "最適化された出品タイトルを作成する（80文字以内）",
    agentHint:
      "AIエージェントが、買い手が検索する内容（パラレルとその色、直筆サイン、シリアルナンバー、RCなど）を入れて、各カードの出品タイトルも書きます。タイトルはカードに保存され、eBay、Whatnot、Shopify、CSVエクスポートで使われます。",
    localHint:
      "モデルが各カードをもう一度見て、パラレル、直筆サイン、シリアルナンバー、RCが見えればそれも入れて出品タイトルを書きます。タイトルはカードに保存され、eBay、Whatnot、Shopify、CSVエクスポートで使われます。1枚あたりの時間はおよそ2倍になります。",
    needsModel:
      "小型のLFMモデルでは使えません（シリアルナンバーや評価を作り上げてしまうため）。上でQwen3.5またはGemma 4のモデルを選んでください。",
    templateMakes:
      "下で選んだタイトルテンプレートが、エージェントの読み取った内容から、そのとおりにタイトルを作ります。エージェントに書かせるには「既定」を選んでください。",
    llmHint:
      "{service}が、買い手が検索する内容（パラレルとその色、直筆サイン、シリアルナンバー、RCなど）を入れて、各カードの出品タイトルも書きます。タイトルはカードに保存され、eBay、Whatnot、Shopify、CSVエクスポートで使われます。",
    llmTemplateMakes:
      "下で選んだタイトルテンプレートが、{service}の読み取った内容から、そのとおりにタイトルを作ります。{service}に書かせるには「既定」を選んでください。",
  },
  titleTemplate: {
    label: "タイトルテンプレート",
    default: "既定",
    defaultHint: "カードに合う最初のもの",
    usual: "従来のタイトル",
    usualHint: "テンプレートなし",
    agentNote: "エージェントはこの順番とあなたの言葉を保ち、足りない項目を補います。",
    localNote: "タイトルはモデルが書きます。書けないものはテンプレートで作ります。",
    exactNote: "モデルがカードで読み取った内容を使い、テンプレートのとおりに作ります。",
    llmNote: "{service}はこの順序とあなたの言葉を守り、足りないものを補います。",
  },
  identifyAs: "識別の種類",
  grading: "グレーディング",
  imagesPerCard: "カードあたりの画像",
  pairingWarning: {
    single: {
      title: "画像1つが1枚のカードになります。",
      text: "画像に裏面も含まれていると、裏面がそれぞれ別のカードとして解析され、API呼び出しも価格も別々に付きます。その場合は「表面＋裏面のペア」を選んでください。",
    },
    frontBack: {
      title: "画像2つで1枚のカードになります。",
      text: "表面と裏面は名前（card_front / card_back、card_F / card_B）で組み合わせ、なければ順番に2つずつ（表、裏、表、裏）組み合わせます。表面だけの場合、1枚おきのカードが前のカードの裏面として扱われ、抜け落ちます。",
    },
    odd: "このフォルダーの画像は奇数（{count}個）です。裏面のないカードが1枚できるか、ペアがずれています。足りない面がないか確認してください。",
  },
  conditionScale: "コンディションの基準",
  priceStats: "価格の統計",
  readSlabs: "鑑定済みスラブのラベルを読み取る",
  syncRemote: "Ximilar Cards Cloudに同期",
  known: {
    title: "より速く、より正確に",
    intro:
      "カードについてわかっていることをXimilarに伝えると、その判定を省略できます。すべての画像に当てはまるものだけをチェックしてください。誤った値は一致の精度を下げます。",
    skipDetection: "検出をスキップ",
    skipDetectionHint:
      "カードの形に切り抜き済みの画像向けです。各画像をそのままカードとして送るため、Ximilarは画像内でカードを探しません。",
    skipDetectionSlab: "スラブのラベルは検出で見つけるため、読み取れない場合があります。",
    everyCard: {
      tcg: "すべてトレーディングカード",
      sport: "すべてスポーツカード",
      comics: "すべてコミック",
      slab: "すべて鑑定済みスラブ",
    },
    cardType: "カードの種類",
    sendsCategory: "カテゴリー「{category}」を送信します。",
    chooseTypeFirst: "先に「識別の種類」で種類を選んでください。自動判別ではXimilarに任せます。",
    frontSide: "表面",
    frontSideHint: "画像は表面です（「表面と裏面」で送る裏面は裏面として扱われます）。",
    upright: "正しい向き",
    uprightHint:
      "回転や上下逆のカードはありません。チェックしない場合、Ximilarは各カードを正しい向きにしてから識別します。",
    game: "ゲーム",
    alphabet: "文字",
    gameNote:
      "ゲームを指定すると、そのゲームのカードに絞って検索します。文字（例：日本語版なら日本語）を指定すると、別の言語版との一致を防げます。",
    gameNoAlphabet:
      "ゲームを指定すると、Ximilarは文字を読み取らずラテン文字とみなします。ほかの文字で印刷されたカードでは文字を選んでください。",
    sport: "スポーツ",
    sportNote: "そのスポーツのカードに絞って検索します。",
  },
  subcategory: {
    anyGame: "すべてのゲーム",
    anySport: "すべてのスポーツ",
    readFromCard: "Ximilarがカードから読み取ります",
  },
  alphabets: {
    detect: "自動検出",
    latin: "ラテン文字",
    latinHint: "英語、ヨーロッパの言語",
    japanese: "日本語",
    chinese: "中国語",
    korean: "韓国語",
    russian: "ロシア語",
    thai: "タイ語",
  },
  more: {
    label: "その他のオプション",
    summary: "— カードについてわかっていること、表面と裏面、Magic AI、カスタムエンドポイント",
  },
  bothSides: {
    label: "表面と裏面から識別",
    csv: "CSVの裏面画像の列を使います。",
    paired:
      "<code>card_F.jpg</code>と<code>card_B.jpg</code>（またはfront/back）という名前の画像は名前でペアになり、それ以外は連続する画像がペアになります。",
    why: "裏面は表面と一緒に識別に送られます。選手名、年、番号が裏面にあるスポーツカードで役立ちます。",
    frontOnly: "{type}の識別は表面のみを読み取ります。裏面はどれも同じに見えるためです。",
    magicAi: "スポーツカード向けMagic AI",
    magicAiHint:
      "スポーツカードがXimilarのデータベースにない場合、代わりにAIモデルが画像から識別します。追加のAPIクレジットは実行時にのみ使用されます。",
    magicAiSportOnly: "スポーツカードにのみ適用されます。",
    autoNote:
      "自動判別は1回の呼び出しでカードを識別します。これらのオプションでは、スポーツカードはさらにSports IDにも送られます（呼び出し1回追加）。",
    customEndpoint: "カスタムエンドポイント（任意）",
    customEndpointHint:
      "Ximilarがあなた用に設定した識別エンドポイントです。標準のものと同じリクエスト（上で選んだ場合は表面と裏面）を受け取り、その回答は「{type}」として読み取られます。",
    customEndpointHintAuto:
      "Ximilarがあなた用に設定した識別エンドポイントです。標準のものと同じリクエスト（上で選んだ場合は表面と裏面）を受け取り、その回答は検出されたカードの種類として読み取られます。",
  },
  options: {
    dpiIdentification: "識別",
    dpiGrading: "グレーディング",
    tradingCards: "トレーディングカード",
    sportsCards: "スポーツカード",
    apiOnly: "APIのみ",
    multifeedOffHint: "カードにおすすめ",
    multifeedDefault: "ドライバーの既定値",
    single: "1枚につき画像1つ",
    frontBack: "表面＋裏面のペア",
  },
  openSettings: "設定を開く",
  remote: {
    label: "Cards Cloudのセッションを続ける（任意）",
    placeholder: "セッションIDまたはリンク",
    untitled: "無題",
    found: { other: "「{name}」· {count}枚" },
    paste: "Ximilar AppからセッションのIDまたはリンクを貼り付けてください。",
    added: "{found}。新しいカードはこのセッションに追加されます。",
    addedSkips:
      "{found}。新しいカードはこのセッションに追加されます。既にある画像（ファイル名で照合）はスキップされます。",
    lookingUp: "検索中…",
    hint: "以前に（別のパソコンなどで）開始したセッションにカードを追加します。",
    hintSkips:
      "以前に（別のパソコンなどで）開始したセッションにカードを追加します。既にある画像（ファイル名で照合）はスキップされます。",
  },
  task: "タスク",
  gradeWith: "グレーディング方法",
  cropWith: "切り抜き方法",
  crop: {
    folder: "切り抜きの保存先",
    choose: "切り抜いたカードを保存するフォルダーを選んでください。",
    hint: "カード画像の名前のファイル。同じ名前があれば _2、_3… が付きます",
    level: "色を整えてシャープにする",
    levelHint: "オフ：スキャンしたままのカードを切り抜いてまっすぐにするだけ。",
    also: "切り抜いた画像も保存",
    alsoHint:
      "各カードを画像から切り抜いてまっすぐにし、画像としてフォルダーに保存します。カード1枚につきAPI呼び出しが1回増えます。",
    format: "ファイル形式",
    formats: {
      jpg: "小さく、どこでも開ける",
      png: "劣化なし、ファイルは大きめ",
      webp: "Ximilarから届いたまま：最も小さい",
      webpCut: "劣化なし：鮮明、ファイルは大きめ",
    },
  },
  needsAgents:
    "エージェントがカードを識別できるよう、「設定」でAIエージェントを「実行と確認」付きでオンにしてください。",
  agentNote:
    "AIエージェントが各カードを画像から読み取ります。Claudeなどで「Cardloaderのこのセッションのカードを識別して」と頼んでください。",
  agentInstructions: {
    label: "AIエージェントへの指示",
    hint: "このセッションのカードと一緒に、設定 › AIエージェントの指示の後に渡されます。",
    placeholder: "例：2024 Topps Chrome：Wave、Lava、Shimmerのリフラクターを背景で見分ける。",
  },
  agentHint: "MCPで接続したClaudeなどのエージェント",
  llm: {
    hint: "OpenAI、Claude、OpenRouter（自分のAPIキーを使用）",
    service: "サービス",
    noKey: "APIキーなし",
    fromSettings: "{model}（設定の値）",
    showModels: "サービスのモデルを表示",
    note: "各カードの画像を、あなたのキーを使ってAPI経由で{service}に送り、名前、セット、番号、年を読み取ります。料金はトークン単位で請求されます。価格やほかの候補はありません。",
    backHint:
      "各カードの表面と裏面を組にして両方を送ります。スポーツカードは裏面にカード番号、年、セットが印刷されています。スポーツカードでは既定でオンです。1枚あたりのトークンが増えます。",
    gradeNote:
      "{service}がカードの各面を評価し、Cardloaderがカードのグレードを計算します。画像からの推定であり、鑑定会社のグレードではありません。",
    shared: "このセッションのLLMの作業は、同じサービスとモデルを使います。",
  },
  whatToDo: "やること",
  tasks: { identify: "識別", prices: "価格", grade: "グレーディング", crop: "切り抜き" },
  taskHints: {
    identify: "名前、セット、番号",
    prices: "各カードの売値",
    grade: "グレードまたはコンディション",
    crop: "切り抜いてまっすぐに",
  },
  needsIdentify: "識別が必要",
  keepOne: "セッションはこのうち少なくとも1つを行います。",
  identifyLocked: "このセッションにはカードがあります：識別するかどうかは変えられません。",
  priceWith: "価格の取得方法",
  priceEngines: {
    ximilar: "Ximilarの価格の統計",
    ebay: "eBayの出品",
    agent: "AIエージェント（MCP）",
    ebay_local: "eBayの出品＋ローカルモデル",
    ebay_agent: "eBayの出品＋AIエージェント（MCP）",
  },
  priceHints: {
    ximilar: "Ximilarの識別と一緒に届きます",
    ebay: "カードの出品中リストの中央値",
    agent: "MCPで接続したClaudeなどのエージェント",
    ebay_local: "ローカルモデルがこのカードの出品だけを残します",
    ebay_agent: "エージェントが出品とその写真を確認します",
  },
  priceNotes: {
    ximilar: "Ximilarの相場は識別ごとに追加料金なしで届きます。",
    ebay: "カードが識別されると、CardloaderがあなたのeBayキーセットでそのカードの出品中の固定価格リストを検索し、その中央値を価格にします。見つかった出品はカードに残ります。",
    agent:
      "AIエージェントが識別済みのカードに1枚ずつ価格を付けます。Claudeなどで「Cardloaderのこのセッションのカードに価格を付けて」と頼んでください。",
    ebay_local:
      "カードが識別されると、CardloaderがあなたのeBayキーセットでそのカードの出品中の固定価格リストを検索します。ローカルモデルがタイトルを読み、このカードの出品（同じカード・バリエーション・グレード。まとめ売りは除外）だけを残し、その中央値が価格になります。見つかった出品はカードに残り、除外されたものはグレー表示になります。",
    ebay_agent:
      "カードが識別されると、CardloaderがあなたのeBayキーセットでそのカードの出品中の固定価格リストを検索し、出品の写真とカードの写真を添えてAIエージェントに渡します。エージェントがこのカードの出品だけを残し、その中央値が価格になります。Claudeなどで「Cardloaderのこのセッションのカードに価格を付けて」と頼んでください。",
  },
  needsEbay: "CardloaderがeBayの出品から価格を検索できるよう、「設定」でeBayキーセットを追加してください。",
  needsAgentsPrices:
    "エージェントがカードに価格を付けられるよう、「設定」でAIエージェントを「実行と確認」付きでオンにしてください。",
  needsAgentsGrade:
    "エージェントがカードをグレーディングできるよう、「設定」でAIエージェントを「実行と確認」付きでオンにしてください。",
  needsAgentsCrop:
    "エージェントがカードを切り抜けるよう、「設定」でAIエージェントを「実行と確認」付きでオンにしてください。",
  agentGradeNote:
    "AIエージェントがカードの各面を評価し、Cardloaderがカードのグレードを計算します。Claudeなどで「Cardloaderのこのセッションのカードをグレーディングして」と頼んでください。画像からの推定であり、鑑定会社のグレードではありません。",
  gradeWhat: "グレーディングの内容",
  sameModel: "同じモデルがカードを識別します。",
  cropNotes: {
    ximilar: "Ximilarがスキャンから各カードを切り抜いてまっすぐにします。カード1枚につきAPI呼び出しが1回増えます。",
    local:
      "このパソコン上のモデルが各カードの四隅を見つけ、Cardloaderが切り抜いてまっすぐにします。API呼び出しなし。切り抜きの精度はモデル次第です。",
    agent:
      "AIエージェントが各カードの四隅を見つけ、Cardloaderが切り抜いてまっすぐにします。Claudeなどで「Cardloaderのこのセッションのカードを切り抜いて」と頼んでください。",
    llm: "{service}が各カードの四隅を見つけ、Cardloaderが切り抜いてまっすぐにします。切り抜きの精度はモデル次第です。",
  },
  missing: {
    csv: "インポートするCSVファイルを選んでください。",
    csvUnreadable: "CSVファイルを読み込めません。",
  },
};
export default messages;
