import type { Messages } from "..";
import type en from "../en/ebay";

const messages: Messages<typeof en> = {
  status: {
    draft: "未公開",
    scheduled: "予約済み",
    listed: "出品中",
    sold: "販売済み",
    ended: "終了",
  },
  badge: {
    draft: "eBay：未公開",
    scheduled: "eBay：{when}に公開予約",
    listed: "eBay：出品中",
    sold: "eBay：販売済み",
    ended: "eBay：終了",
  },
  section: {
    notOnEbay: "eBay未出品",
    listing: "出品 {id}",
    draftNote: "まだeBayのサイトには表示されません。公開するとeBayに表示されます。",
    scheduledNote: "{when}に公開されます。それまで購入者には表示されません。",
    publish: "公開",
    reschedule: "開始日時を変更",
    endListing: "出品を終了",
    remove: "eBayから削除",
  },
  list: {
    title: "eBayに出品",
    connectFirst: "先にeBayアカウントを接続してください。",
    policiesFirst: "先に配送、支払い、返品のポリシーと発送元を選択してください。",
    total: "{cards} · {total}",
    withoutPrice: { other: "{count}枚は価格なし" },
    starting: "開始中…",
    createDrafts: { other: "{count}件の出品を準備" },
    intro:
      "各カードは画像付き・{currency}の固定価格の未公開の出品として{site}に保存されます。公開するまでeBayのどこにも表示されず、eBayの下書きにも入りません。出品をここで確認してから、セッションまたは「マーケット」ページで公開してください。カードの価格が{currency}の場合はその価格を使います。",
    introSandbox:
      "各カードは画像付き・{currency}の固定価格の未公開の出品としてeBayのサンドボックス（{site}）に保存されます。公開するまでeBayのどこにも表示されず、eBayの下書きにも入りません。出品をここで確認してから、セッションまたは「マーケット」ページで公開してください。カードの価格が{currency}の場合はその価格を使います。",
    condition: "グレードなしカードのコンディション",
    gradedNote: "鑑定済みスラブのカードは、鑑定会社とグレード付きで出品されます。",
    loadingCards: "カードを読み込み中…",
    noCards: "このセッションには識別済みのカードがまだありません。",
    conditionOwn: "カードごとの設定",
    conditionOwnHint: "出品オプションで選んだコンディション。未設定ならNear Mint or better",
  },
  note: {
    sold: "eBayで販売済み",
    live: "eBayで出品中 — 新しい価格が出品に反映されます · {note}",
    draft: "eBayに未公開の出品があります — もう一度出品すると更新されます · {note}",
    scheduled: "eBayで公開予約済み — もう一度出品すると更新されます · {note}",
    elsewhere: "{site}に出品中です。ここで出品するには、先にそちらから削除してください",
  },
  state: {
    error: "エラー",
    changed: "変更あり",
    changedHint:
      "eBayがこの出品を受け取った後に、ここで変更されました。「eBayで更新」で変更を送信します。未公開の出品は公開時に先に送信されます。",
  },
  options: {
    open: "出品オプション",
    title: {
      other: "{count}件の出品のオプション",
    },
    titleOne: "#{seq}の出品オプション",
    hint: "Cardloaderに保存されます。すでにeBayにある出品は、eBayで更新するまで「変更あり」と表示されます。未公開の出品は公開時に先に更新されます。",
    keep: "そのままにする",
    done: {
      other: "{count}件の出品を変更しました",
    },
    none: "変更はありません",
    price: {
      label: "価格（{currency}）",
      set: "同じ価格",
      percent: "カードの価格から",
      percentOf: "カードの価格の<field></field> %",
      change: "上げる・下げる",
      changeBy: "<field></field> %（−10で下がります）",
      skipped: {
        other: "{count}枚のカードには基準となる{currency}の価格がないため、そのままにします",
      },
    },
    condition: {
      label: "状態（未鑑定）",
      note: "説明",
      notePlaceholder: "状態について一言（例：裏面にわずかな白かけ）",
    },
    offers: {
      label: "ベストオファー",
      off: "オフ",
      on: "オン",
      none: "オファーなし",
      allowed: "購入者がオファーできる",
      accept: "価格の<field></field> %以上はすぐに承諾",
      acceptLabel: "すぐに承諾する価格の割合",
      decline: "価格の<field></field> %未満はすぐに辞退",
      declineLabel: "この割合未満のオファーを辞退",
      hint: "1〜99で、2つ目は1つ目より小さくしてください。空欄の場合、そのオファーには自分で回答します。",
      accepts: "{amount}（{percent} %）以上のオファーはすぐに承諾されます。",
      declines: "{amount}（{percent} %）未満のオファーはすぐに辞退されます。",
      asks: "それ以外のオファーには自分で回答します。",
    },
    shipping: {
      label: "配送ポリシー",
      usual: "設定のとおり",
      failed: "eBayから配送ポリシーを読み込めませんでした：{error}",
    },
    specifics: {
      label: "商品の詳細",
      language: "言語",
      country: "原産国",
      autographed: "サイン入り",
      vintage: "ヴィンテージ",
      notSaid: "指定なし",
      byFeatures: "カードの特徴に従う",
      hint: "トレーディングカードとスポーツカードが対象です。eBayには各サイトの言語で送られます。メーカーはカードの「ブランド」で、「特徴」に「Auto」とあるカードはサイン入りとして出品されます。どちらも「編集…」で変更できます。",
    },
    description: {
      label: "出品の説明",
      own: "これらの出品に独自の説明を付ける",
      kept: "各出品の説明はそのままです。",
      placeholder: "空欄にすると、すべての出品に共通の説明になります（設定 › 販売）",
    },
    sku: {
      label: "カスタムラベル（SKU）",
      automatic: "自動",
      hint: "eBayはこのラベルを出品と一緒に保存し、出品者だけに表示します。出品には必ず必要なため、空欄の場合はCardloaderがセッションとカードから作成します。英数字と - _ . を50文字まで（cl- で始まるものは不可）。同じラベルを2枚のカードには使えません。",
      locked: "eBayにある間、出品のラベルは変わりません。別のラベルにするには、出品をeBayから削除してください。",
      last: "前回は {sku} として準備されました",
    },
  },
  description: {
    insert: "挿入：",
    details: "Cardloaderの説明：タイトル、カードについて分かっていること、画像が実際に販売するカードであること",
    hint: "プレーンテキストです。空行で段落が変わります。波かっこ内の項目はカードごとに置き換えられ、カードにない項目だけの行は省かれます。{details} はCardloaderの説明を表します。",
    preview: "プレビュー",
    noPreview: "プレビューできません：{error}",
    tooLong:
      "eBayが受け付けるのは{limit}文字までですが、この説明は書式を含めて{length}文字です。短くしないと出品が拒否されます。",
  },
};
export default messages;
