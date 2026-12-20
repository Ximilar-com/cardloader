import type { Messages } from "..";
import type en from "../en/session";

const messages: Messages<typeof en> = {
  backToSessions: "セッション一覧に戻る",
  grading: "グレーディング：{mode}",
  created: "作成日 {date}",
  pause: "一時停止",
  resume: "再開",
  stop: "停止",
  run: "実行",
  scanMore: "続けてスキャン",
  runAgain: "再実行",
  retryFailed: "失敗した{count}件を再試行",
  upload: "アップロード",
  uploadTitle: "このセッションをXimilar Cards Cloudにアップロード",
  publishOnEbay: "eBayで公開",
  publishOnEbayTitle: "準備した出品を公開します：今すぐ、または指定した日時にeBayに出品されます",
  sellMenu: "カードを出品またはエクスポート",
  sellExport: "出品 / エクスポート",
  sessionActions: "セッションの操作",
  progress: {
    analysed: "<b>{done}</b>/{total}件を解析済み",
    inProgress: "{count}件処理中",
    grading: "{count}件グレーディング中",
    failed: "{count}件失敗",
    queued: "{count}件待機中",
    left: "残り約{time}",
    totalValue: "合計金額 {price}",
    apiCalls: { other: "API呼び出し{count}回" },
    apiCallsTitle: "これらのカードで使用した有料のXimilar API呼び出し",
    cropping: "{count}件切り抜き中",
    pricing: "{count}件価格調査中",
    waitingForAgent: "{count}件がAIエージェント待ち",
    tokens: { other: "{count}トークン" },
    tokensTitle: "これらのカードのためにLLMサービスが処理したトークン：読み取り{input}（質問と画像）、書き出し{output}",
  },
  cloud: {
    notSynced: "Cards Cloud：未同期",
    synced: "Cards Cloud：{count}件同期済み",
    waiting: "Cards Cloud：待機中",
    open: "開く",
  },
  follow: "追従",
  followTitle: "最新のカードを常に表示",
  tryAgain: "再試行",
  checkAgain: "再確認",
  bulk: {
    selected: "{count}件を選択中",
    accept: "承認",
    acceptTitle: "一致を承認",
    unaccept: "承認を取り消す",
    unacceptTitle: "承認を取り消します",
    setLocation: "保管場所を設定…",
    turnUpright: "正しい向きにする",
    turnUprightTitle: "Ximilarが上下逆と判定したカードを、表面・裏面とも正しい向きにします",
    analyseAgain: "再解析",
    analyseAgainTitle: "これらのカードを再解析します（API呼び出しを使用）",
    waitUntilFinished: "セッションが終了するまでお待ちください",
    delete: "削除…",
    stopToDelete: "カードを削除するにはセッションを停止してください",
    clear: "選択を解除",
  },
  toast: {
    accepted: { other: "{count}件の一致を承認しました" },
    unaccepted: { other: "{count}件の一致の承認を取り消しました" },
    turned: "正しい向きにしました",
    located: { other: "{count}枚のカードを{location}に設定しました" },
  },
  filter: {
    all: "すべて {count}",
    review: "要確認 {count}",
    failed: "失敗 {count}",
    corrected: "修正済み {count}",
    agent: "AIによる確認 {count}",
    acceptAll: "{count}件をすべて承認",
    acceptAllTitle: "この一覧の一致をすべて承認",
    confirmAll: "{count}件をすべて確定",
    confirmAllTitle: "エージェントの作業を確認しました：あなたの確認として記録されます",
    find: "カードを検索…",
    findLabel: "カードを検索",
  },
  empty: {
    nothingToReview: "確認が必要なカードはもうありません。",
    noMatch: "一致するカードはありません。",
    showAll: "すべてのカードを表示",
    waiting: "最初のカードを待っています…",
    noCards: "カードはまだありません — 「実行」を押してください。",
  },
  position: "カード {n}/{total}",
  publish: {
    title: "eBayで公開しますか？",
    confirm: { other: "{count}件の出品を公開" },
    text: {
      other: "{count}件の出品が、準備時の価格でeBayに出品されます。出品時または販売時にeBayの手数料がかかります。",
    },
    later: "あとで公開する",
    date: "日付",
    time: "時刻",
    laterHint:
      "それまでeBayは出品を購入者に表示せず、時刻になると自動で開始します。開始は最大3週間先まで指定できます。それまでに出品を変更するには、ここでもう一度準備してください。アプリで作成した出品はeBayのサイトでは編集できません。",
    schedule: { other: "{count}件の出品を予約" },
    tooSoon: "5分以上先の日時を選んでください。",
    tooLate: "eBayで予約できるのは最大3週間先までです。",
    move: {
      title: {
        other: "公開日時を変更",
      },
      text: {
        other: "{count}件の出品が新しい日時にeBayで公開されます。それまで購入者には表示されません。",
      },
      confirm: "開始日時を変更",
    },
  },
  deleteCards: {
    title: { other: "{count}枚のカードを削除しますか？" },
    text: {
      other:
        "カードはサムネイルとともにこのセッションから削除されます。お使いの画像はそのまま残り、セッションを再実行しても元に戻りません。",
    },
    remote: "Cards Cloud上のコピーには残ります。",
  },
  location: {
    title: { other: "{count}枚のカードの保管場所" },
    hint: "保管している場所です（例：「箱4」「バインダー2、7ページ」）。検索でき、CSVエクスポートにも含まれます。",
    confirm: "保管場所を設定",
  },
  keys: {
    title: "キーボードショートカット",
    next: "次のカード",
    previous: "前のカード",
    accept: "一致を承認（もう一度押すと取り消し）",
    select: "その候補を選択",
    edit: "カードを編集",
    delete: "カードを削除",
    close: "カードを閉じる",
    shiftClick: "Shift + クリック",
    range: "カードを範囲選択",
    tip: "ヒント：「要確認」フィルターには、まだ承認していないカードが表示されます。Aを押すと承認して次へ進みます。「一致」で並べ替えると、不確かなカードが先に表示されます。",
  },
  ebay: {
    job: {
      drafts: "出品を準備中",
      publish: "公開中",
      refresh: "出品を確認中",
      remove: "削除中",
      working: "処理中",
      update: "出品を更新中",
    },
    running: "eBay：{job}…",
    runningProgress: "eBay：{job} {done}/{total}…",
    status: "eBay：{status}",
    drafts: { other: "未公開{count}件" },
    scheduled: { other: "予約済み{count}件" },
    listed: "出品中{count}件",
    sold: "販売済み{count}件",
    nothingListed: "出品なし",
    stop: "停止",
    stopLabel: "eBayジョブを停止",
    check: "eBayの出品を今すぐ確認",
    checkLabel: "eBayの出品を確認",
  },
  title: {
    rename: "クリックして名前を変更",
    name: "セッション名",
  },
  csvExport: {
    title: "CSVをエクスポート",
    saveTo: "保存先",
    pathPlaceholder: "ファイルの保存先を選択…",
    columns: "列と順番（{count}）",
    columnsHint:
      "矢印で列を移動し、× で除外します。名前をクリックすると、ファイルでの見出しを変えられます。選んだ内容は次回のエクスポートにも使われます。",
    rename: "ファイルでの{column}の見出しを変更",
    renameOk: "OK",
    repeated: "同じ見出しの列が2つあります：{headers}",
    reset: "すべて（標準の順番）",
    none: "なし",
    noColumns: "列を1つ以上追加してください。",
    leaveOut: "{column}を除外",
    leftOut: "除外した列：クリックすると末尾に追加します",
    add: "{column}を追加",
    header: "ファイルのヘッダー",
    export: { other: "{count}枚のカードをエクスポート" },
  },
  actions: {
    exported: { other: "{count}枚のカードを{path}にエクスポートしました" },
    listOnEbay: "eBayに出品…",
    listOnEbayTitle: "識別済みのカードのeBay出品を作成",
    waitUntilFinished: "セッションが終了するまでお待ちください",
    exportFor: "{market}用にエクスポート…",
    exportCsv: "CSVをエクスポート…",
    rename: "名前を変更…",
    settings: "設定…",
    stopToChangeSettings: "設定を変更するにはセッションを停止してください",
    duplicate: "複製…",
    showScans: "スキャン画像を表示",
    showFolder: "フォルダーを表示",
    compare: "ローカルモデルと比較…",
    compareTitle: "端末上のモデルがXimilarと同じカードを読み取る頻度",
    delete: "削除…",
    renameTitle: "セッション名を変更",
    renameHint: "Cards Cloud上のコピーの名前も変更されます。",
    renameConfirm: "名前を変更",
    showCrops: "切り抜いたカードを表示",
  },
  deleteSessions: {
    titleOne: "セッションを削除しますか？",
    titleMany: "{count}件のセッションを削除しますか？",
    deleting: "削除中…",
    textOne: {
      other: "「{name}」と解析済みのカード{count}枚がこのパソコンから削除されます。",
    },
    textMany: {
      other: "以下のセッションと解析済みのカード{count}枚がこのパソコンから削除されます：",
    },
    thumbnails: "サムネイルとグレーディング画像も削除されます。",
    scanned: "Cardloaderでスキャンした画像も削除されます。選択した画像フォルダーには一切手を加えません。",
    originals: "元の画像には一切手を加えません。",
    runningStopped: "実行中のセッションは先に停止されます。",
    alsoRemoteOne: "Cards Cloud上のコピーも削除する",
    alsoRemoteMany: "Cards Cloud上のコピー（{count}件）も削除する",
    remoteDeleted: "リモートセッションとそのカード、画像は、ワークスペースの全員に対して削除されます。",
    remoteKept: "削除しない場合、コピーはCards Cloudに残り、引き続きそこで閲覧できます。",
  },
  remote: {
    renameTitle: "Cards Cloudのセッション名を変更",
    deleteTitle: "Cards Cloudからセッションを削除しますか？",
    untitled: "無題",
    deleteText: {
      other:
        "「{name}」とそのカード{count}枚および画像は、ワークスペースの全員に対してCards Cloudから削除されます。アップロード元のローカルセッションのカードは残ります。再度アップロードすると、Cards Cloudに新しいセッションが作成されます。",
    },
  },
  addTo: {
    menu: "価格、グレーディング、切り抜きを追加…",
    menuTitle: "識別済みのカードに、eBayやAIエージェントの価格、グレードや状態、切り抜き画像を追加（再識別はしません）",
    bulk: "価格、グレーディング、切り抜きを追加…",
    title: "価格、グレーディング、切り抜きを追加",
    introAll:
      "このセッションの識別済みカードすべてに選んだ内容を追加します。カードの識別とレビューはそのままで、追加した処理だけを実行します。今後追加されるカードにも適用されます。",
    intro: {
      other:
        "選択した{count}枚のカードに選んだ内容を追加します。カードの識別とレビューはそのままで、追加した処理だけを実行します。今後追加されるカードにも適用されます。",
    },
    ximilarNewOnly: "新しいセッションのみ：Ximilarの価格は識別と一緒に取得されます",
    run: "追加して実行",
    started: { other: "{count}枚のカードに追加しています…" },
    none: "追加できる識別済みカードがありません（待機中・処理中・未識別のカードは除外されます）。",
  },
  agentPrompt: {
    identify: "MCP経由でCardloaderのセッション {name}（ID {id}）のカードを、待っているカードがなくなるまで識別して",
    price: "MCP経由でCardloaderのセッション {name}（ID {id}）のカードに、待っているカードがなくなるまで価格を付けて",
    grade:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードを、待っているカードがなくなるまでグレーディングして",
    crop: "MCP経由でCardloaderのセッション {name}（ID {id}）のカードを、待っているカードがなくなるまで切り抜いて",
    identifyPrice:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードについて、待っているカードがなくなるまで識別と価格付けをして",
    identifyGrade:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードについて、待っているカードがなくなるまで識別とグレーディングをして",
    identifyCrop:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードについて、待っているカードがなくなるまで識別と切り抜きをして",
    priceGrade:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードについて、待っているカードがなくなるまで価格付けとグレーディングをして",
    priceCrop:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードについて、待っているカードがなくなるまで価格付けと切り抜きをして",
    gradeCrop:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードについて、待っているカードがなくなるまでグレーディングと切り抜きをして",
    identifyPriceGrade:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードについて、待っているカードがなくなるまで識別・価格付け・グレーディングをして",
    identifyPriceCrop:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードについて、待っているカードがなくなるまで識別・価格付け・切り抜きをして",
    identifyGradeCrop:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードについて、待っているカードがなくなるまで識別・グレーディング・切り抜きをして",
    priceGradeCrop:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードについて、待っているカードがなくなるまで価格付け・グレーディング・切り抜きをして",
    identifyPriceGradeCrop:
      "MCP経由でCardloaderのセッション {name}（ID {id}）のカードについて、待っているカードがなくなるまで識別・価格付け・グレーディング・切り抜きをして",
    withTitles: "{prompt}。各カードの出品タイトルも書いて",
    copy: "プロンプトをコピー",
  },
  agentGrading: {
    other:
      "<b>{count}枚のカード</b>がAIエージェントによるグレーディングを待っています。Claudeなどで「{prompt}」と頼んでください。",
  },
  agentCropping: {
    other:
      "<b>{count}枚のカード</b>がAIエージェントによる四隅の検出を待っています。Claudeなどで「{prompt}」と頼んでください。",
  },
  agentPricing: {
    other:
      "<b>{count}枚のカード</b>がAIエージェントの価格付けを待っています。Claudeなどで「{prompt}」と頼んでください。",
  },
  agentWaiting: {
    other: "<b>{count}枚のカード</b>がAIエージェントを待っています。Claudeなどで「{prompt}」と頼んでください。",
  },
};
export default messages;
