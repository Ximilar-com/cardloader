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
      "各カードは画像付き・{currency}の固定価格の未公開の出品として{site}に保存されます。公開するまでeBayのどこにも表示されず、eBayの下書きにも入りません。出品をここで確認してから、セッションで公開してください。カードの価格が{currency}の場合はその価格を使います。",
    introSandbox:
      "各カードは画像付き・{currency}の固定価格の未公開の出品としてeBayのサンドボックス（{site}）に保存されます。公開するまでeBayのどこにも表示されず、eBayの下書きにも入りません。出品をここで確認してから、セッションで公開してください。カードの価格が{currency}の場合はその価格を使います。",
    condition: "グレードなしカードのコンディション",
    gradedNote: "鑑定済みスラブのカードは、鑑定会社とグレード付きで出品されます。",
    loadingCards: "カードを読み込み中…",
    noCards: "このセッションには識別済みのカードがまだありません。",
  },
  note: {
    sold: "eBayで販売済み",
    live: "eBayで出品中 — 新しい価格が出品に反映されます · {note}",
    draft: "eBayに未公開の出品があります — もう一度出品すると更新されます · {note}",
    scheduled: "eBayで公開予約済み — もう一度出品すると更新されます · {note}",
    elsewhere: "{site}に出品中です。ここで出品するには、先にそちらから削除してください",
  },
};
export default messages;
