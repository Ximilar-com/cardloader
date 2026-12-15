import type { Messages } from "..";
import type en from "../en/ebay";

const messages: Messages<typeof en> = {
  status: {
    draft: "미게시",
    scheduled: "예약됨",
    listed: "등록됨",
    sold: "판매됨",
    ended: "종료됨",
  },
  badge: {
    draft: "eBay: 미게시",
    scheduled: "eBay: {when}에 공개 예약",
    listed: "eBay: 등록됨",
    sold: "eBay: 판매됨",
    ended: "eBay: 종료됨",
  },
  section: {
    notOnEbay: "eBay에 없음",
    listing: "리스팅 {id}",
    draftNote: "아직 eBay 사이트에 표시되지 않습니다. 게시하면 eBay에 표시됩니다.",
    scheduledNote: "{when}에 공개됩니다. 그때까지 구매자에게 표시되지 않습니다.",
    publish: "게시",
    reschedule: "시작 시간 변경",
    endListing: "리스팅 종료",
    remove: "eBay에서 제거",
  },
  list: {
    title: "eBay에 등록",
    connectFirst: "먼저 eBay 계정을 연결하세요.",
    policiesFirst: "먼저 배송, 결제, 반품 정책과 카드 발송지를 선택하세요.",
    total: "{cards} · {total}",
    withoutPrice: { other: "가격 없음 {count}장" },
    starting: "시작 중…",
    createDrafts: { other: "리스팅 {count}개 준비" },
    intro:
      "각 카드는 사진과 함께 {currency} 고정 가격의 게시되지 않은 리스팅으로 {site}에 저장됩니다. 게시하기 전에는 eBay 어디에도 표시되지 않으며, eBay의 초안 목록에도 나타나지 않습니다. 리스팅을 여기에서 확인한 다음 세션에서 게시하세요. 카드의 가격이 {currency}이면 그 가격을 사용합니다.",
    introSandbox:
      "각 카드는 사진과 함께 {currency} 고정 가격의 게시되지 않은 리스팅으로 eBay 샌드박스({site})에 저장됩니다. 게시하기 전에는 eBay 어디에도 표시되지 않으며, eBay의 초안 목록에도 나타나지 않습니다. 리스팅을 여기에서 확인한 다음 세션에서 게시하세요. 카드의 가격이 {currency}이면 그 가격을 사용합니다.",
    condition: "그레이딩되지 않은 카드의 상태",
    gradedNote: "그레이딩 슬랩에 든 카드는 감정 회사와 등급을 포함해 등록됩니다.",
    loadingCards: "카드 불러오는 중…",
    noCards: "이 세션에 아직 식별된 카드가 없습니다.",
  },
  note: {
    sold: "eBay에서 판매됨",
    live: "eBay에 공개 중 — 새 가격이 리스팅에 적용됩니다 · {note}",
    draft: "이미 eBay에 게시되지 않은 리스팅이 있습니다 — 다시 등록하면 업데이트됩니다 · {note}",
    scheduled: "이미 eBay에 예약된 리스팅이 있습니다 — 다시 등록하면 업데이트됩니다 · {note}",
    elsewhere: "{site}에 있습니다. 여기에 등록하려면 먼저 그곳에서 삭제하세요",
  },
};
export default messages;
