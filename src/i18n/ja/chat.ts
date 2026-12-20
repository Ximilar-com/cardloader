import type { Messages } from "..";
import type en from "../en/chat";

const messages: Messages<typeof en> = {
  start: {
    heading: "カードについて質問したり、作業を頼んだりできます",
    text: "アシスタントはセッション、カード、価格、出品、箱を読み取ります。セッションの実行、カードの確認、出品の準備も任せられます。",
    examples: {
      analyse: "フォルダー … を分析して",
      valuable: "前回のセッションでいちばん価値の高いカードは？",
      listings: "eBayで公開中の出品はいくつ？",
      boxes: "それぞれの箱にカードは何枚ある？",
    },
  },
  input: {
    first: "カードについて何でも聞いてください…",
    next: "メッセージを入力…",
    send: "送信",
    stop: "停止",
    keys: "Enterで送信 · Shift + Enterで改行",
  },
  model: {
    service: "サービス",
    model: "モデル",
    noKey: "{service}のAPIキーがまだありません。<link>設定で追加</link>",
    sends:
      "{service}には、あなたのメッセージと、アシスタントがそのために調べた内容（カード名やセッション名、価格、メモ、フォルダーのパス、出品、カードを見るときはその画像）が送られます。料金はトークンごとにあなたのキーへ請求されます。",
  },
  mode: {
    label: "変更",
    ask: "変更の前に毎回確認する",
    askHint: "読み取りはすぐに実行します。何かを変更する操作は、あなたの許可を待ちます。",
    run: "実行と確認は聞かずに行う",
    runHint: "セッション、確認、編集はすぐに実行します。マーケット、削除、設定は引き続き確認します。",
  },
  list: {
    empty: "会話はまだありません。ここに一覧表示されます。",
    name: "会話",
    model: "モデル",
    messages: "メッセージ",
    tokens: "トークン",
    updated: "最後のメッセージ",
    answering: "回答中…",
    asks: "あなたの返事待ち",
    actions: "{name}の操作",
    deleteTitle: "「{name}」を削除しますか？",
    deleteText: "会話はこのコンピューターから削除されます。アシスタントが変更した内容はそのまま残ります。",
    deleted: "会話を削除しました",
  },
  back: "すべての会話",
  newChat: "新しいチャット",
  gone: "この会話はもうありません。",
  thinking: "考え中…",
  step: {
    running: "実行中…",
    waiting: "次に実行",
    failed: "失敗",
    declined: "拒否しました",
    notRun: "未実行",
    answered: "結果",
    pictures: {
      other: "画像{count}枚",
    },
  },
  ask: {
    title: "アシスタントが次の操作を求めています:",
    allow: "許可",
    decline: "拒否",
    run: "セッションやカードを実行または変更します。",
    market: "eBayの出品を変更するか、マーケット用のファイルを書き出します。公開には手数料がかかることがあります。",
    delete: "Cardloaderから削除します。元に戻せません。",
    settings: "新しいセッションの既定値を変更します。",
  },
  note: {
    stopped: "停止しました。",
    steps: "ステップが多くなったため、アシスタントは停止しました。続けるには「続けて」と入力してください。",
    empty: "モデルから回答がありませんでした。もう一度質問してください。",
    error: "回答なし: {error}",
  },
};
export default messages;
