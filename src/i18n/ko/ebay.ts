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
      "각 카드는 사진과 함께 {currency} 고정 가격의 게시되지 않은 리스팅으로 {site}에 저장됩니다. 게시하기 전에는 eBay 어디에도 표시되지 않으며, eBay의 초안 목록에도 나타나지 않습니다. 리스팅을 여기에서 확인한 다음 세션이나 마켓 페이지에서 게시하세요. 카드의 가격이 {currency}이면 그 가격을 사용합니다.",
    introSandbox:
      "각 카드는 사진과 함께 {currency} 고정 가격의 게시되지 않은 리스팅으로 eBay 샌드박스({site})에 저장됩니다. 게시하기 전에는 eBay 어디에도 표시되지 않으며, eBay의 초안 목록에도 나타나지 않습니다. 리스팅을 여기에서 확인한 다음 세션이나 마켓 페이지에서 게시하세요. 카드의 가격이 {currency}이면 그 가격을 사용합니다.",
    condition: "그레이딩되지 않은 카드의 상태",
    gradedNote: "그레이딩 슬랩에 든 카드는 감정 회사와 등급을 포함해 등록됩니다.",
    loadingCards: "카드 불러오는 중…",
    noCards: "이 세션에 아직 식별된 카드가 없습니다.",
    conditionOwn: "카드별 설정",
    conditionOwnHint: "리스팅 옵션에서 고른 상태, 없으면 Near Mint or better",
  },
  note: {
    sold: "eBay에서 판매됨",
    live: "eBay에 공개 중 — 새 가격이 리스팅에 적용됩니다 · {note}",
    draft: "이미 eBay에 게시되지 않은 리스팅이 있습니다 — 다시 등록하면 업데이트됩니다 · {note}",
    scheduled: "이미 eBay에 예약된 리스팅이 있습니다 — 다시 등록하면 업데이트됩니다 · {note}",
    elsewhere: "{site}에 있습니다. 여기에 등록하려면 먼저 그곳에서 삭제하세요",
  },
  state: {
    error: "오류",
    changed: "변경됨",
    changedHint:
      "eBay가 이 리스팅을 받은 뒤 여기에서 변경되었습니다. “eBay에서 업데이트”가 변경 사항을 보냅니다. 게시되지 않은 리스팅은 게시할 때 먼저 전송됩니다.",
  },
  options: {
    open: "리스팅 옵션",
    title: {
      other: "리스팅 {count}개의 옵션",
    },
    titleOne: "#{seq} 리스팅 옵션",
    hint: "Cardloader에 저장됩니다. 이미 eBay에 있는 리스팅은 eBay에서 업데이트할 때까지 “변경됨”으로 표시됩니다. 게시되지 않은 리스팅은 게시할 때 먼저 업데이트됩니다.",
    keep: "그대로 두기",
    done: {
      other: "리스팅 {count}개를 변경했습니다",
    },
    none: "변경된 것이 없습니다",
    price: {
      label: "가격 ({currency})",
      set: "같은 가격",
      percent: "카드 가격에서",
      percentOf: "카드 가격의 <field></field> %",
      change: "올리거나 내리기",
      changeBy: "<field></field> % (−10이면 내려갑니다)",
      skipped: {
        other: "카드 {count}장은 기준이 될 {currency} 가격이 없어 그대로 둡니다",
      },
    },
    condition: {
      label: "상태 (등급 없음)",
      note: "설명",
      notePlaceholder: "상태에 대한 간단한 설명 (예: 뒷면에 약한 백화)",
    },
    offers: {
      label: "가격 제안",
      off: "끔",
      on: "켬",
      none: "제안 받지 않음",
      allowed: "구매자가 가격을 제안할 수 있음",
      accept: "가격의 <field></field> % 이상이면 바로 수락",
      acceptLabel: "바로 수락하는 가격 비율",
      decline: "가격의 <field></field> % 미만이면 바로 거절",
      declineLabel: "이 비율 미만의 제안을 거절",
      hint: "1~99, 두 번째 값은 첫 번째보다 작아야 합니다. 비워 두면 해당 제안에 직접 답합니다.",
      accepts: "{amount} ({percent} %) 이상의 제안은 바로 수락됩니다.",
      declines: "{amount} ({percent} %) 미만의 제안은 바로 거절됩니다.",
      asks: "나머지 제안에는 직접 답합니다.",
    },
    shipping: {
      label: "배송 정책",
      usual: "설정과 같이",
      failed: "eBay에서 배송 정책을 읽지 못했습니다: {error}",
    },
    specifics: {
      label: "상품 세부 정보",
      language: "언어",
      country: "원산지",
      autographed: "사인 카드",
      vintage: "빈티지",
      notSaid: "지정 안 함",
      byFeatures: "카드의 특징에 따름",
      hint: "트레이딩 카드와 스포츠 카드에 적용됩니다. eBay에는 각 사이트의 언어로 전송됩니다. 제조사는 카드의 “브랜드”이며, “특징”에 “Auto”가 있는 카드는 사인 카드로 등록됩니다. 둘 다 “편집…”에서 바꿀 수 있습니다.",
    },
    description: {
      label: "리스팅 설명",
      own: "이 리스팅들에 자체 설명 지정",
      kept: "각 리스팅의 설명은 그대로 유지됩니다.",
      placeholder: "비워 두면 모든 리스팅에 쓰이는 설명이 적용됩니다(설정 › 판매)",
    },
    sku: {
      label: "사용자 지정 라벨(SKU)",
      automatic: "자동",
      hint: "eBay는 이 라벨을 리스팅과 함께 보관하고 판매자에게만 보여 줍니다. 리스팅에는 라벨이 꼭 필요하므로, 비워 두면 Cardloader가 세션과 카드로 만듭니다. 영문자, 숫자, - _ . 를 50자까지 쓸 수 있고(cl-로 시작할 수 없음), 두 카드가 같은 라벨을 쓸 수 없습니다.",
      locked: "리스팅은 eBay에 있는 동안 라벨을 유지합니다. 다른 라벨을 주려면 eBay에서 리스팅을 제거하세요.",
      last: "마지막으로 준비된 라벨: {sku}",
    },
  },
  description: {
    insert: "삽입:",
    details: "Cardloader의 설명: 제목, 카드에 대해 알려진 내용, 사진이 판매되는 실제 카드라는 안내",
    hint: "일반 텍스트입니다. 빈 줄은 새 단락을 시작합니다. 중괄호 안의 항목은 카드마다 채워지며, 카드에 없는 항목만 있는 줄은 생략됩니다. {details}는 Cardloader의 설명을 뜻합니다.",
    preview: "미리보기",
    noPreview: "미리보기 없음: {error}",
    tooLong:
      "eBay는 {limit}자까지 받는데, 이 설명은 서식을 포함해 {length}자입니다. 줄이지 않으면 리스팅이 거부됩니다.",
  },
};
export default messages;
