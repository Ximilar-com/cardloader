import type { Messages } from "..";
import type en from "../en/chat";

const messages: Messages<typeof en> = {
  start: {
    heading: "카드에 대해 물어보거나 작업을 맡겨 보세요",
    text: "어시스턴트는 세션, 카드, 가격, 리스팅, 상자를 읽습니다. 세션 실행, 카드 검토, 리스팅 준비도 대신할 수 있습니다.",
    examples: {
      analyse: "폴더 … 를 분석해 줘",
      valuable: "지난 세션에서 가장 가치가 높은 카드는?",
      listings: "eBay에 게시된 내 리스팅은 몇 개야?",
      boxes: "상자마다 카드가 몇 장 있어?",
    },
  },
  input: {
    first: "카드에 대해 무엇이든 물어보세요…",
    next: "메시지 입력…",
    send: "보내기",
    stop: "중지",
    keys: "Enter로 전송 · Shift + Enter로 줄바꿈",
  },
  model: {
    service: "서비스",
    model: "모델",
    noKey: "아직 {service} API 키가 없습니다. <link>설정에서 추가</link>",
    sends:
      "{service}에 내 메시지와 어시스턴트가 답하려고 조회한 내용(카드 및 세션 이름, 가격, 메모, 폴더 경로, 리스팅, 카드를 볼 때는 그 이미지)이 전송됩니다. 요금은 토큰 단위로 내 키에 청구됩니다.",
  },
  mode: {
    label: "변경",
    ask: "변경할 때마다 먼저 묻기",
    askHint: "읽기는 바로 실행됩니다. 무언가를 바꾸는 작업은 허락을 기다립니다.",
    run: "실행과 검토는 묻지 않고 진행",
    runHint: "세션, 검토, 편집은 바로 실행됩니다. 마켓, 삭제, 설정은 계속 묻습니다.",
  },
  list: {
    empty: "아직 대화가 없습니다. 여기에 표시됩니다.",
    name: "대화",
    model: "모델",
    messages: "메시지",
    tokens: "토큰",
    updated: "마지막 메시지",
    answering: "답변 중…",
    asks: "응답 대기 중",
    actions: "{name} 작업",
    deleteTitle: "“{name}” 대화를 삭제할까요?",
    deleteText: "대화가 이 컴퓨터에서 삭제됩니다. 어시스턴트가 변경한 내용은 그대로 남습니다.",
    deleted: "대화를 삭제했습니다",
  },
  back: "모든 대화",
  newChat: "새 채팅",
  gone: "이 대화는 더 이상 없습니다.",
  thinking: "생각 중…",
  step: {
    running: "실행 중…",
    waiting: "다음 차례",
    failed: "실패",
    declined: "거절됨",
    notRun: "실행 안 됨",
    answered: "결과",
    pictures: {
      other: "이미지 {count}장",
    },
  },
  ask: {
    title: "어시스턴트가 다음 작업을 하려고 합니다:",
    allow: "허용",
    decline: "거절",
    run: "세션과 카드를 실행하거나 변경합니다.",
    market: "eBay 리스팅을 변경하거나 마켓용 파일을 만듭니다. 게시하면 수수료가 들 수 있습니다.",
    delete: "Cardloader에서 삭제하며 되돌릴 수 없습니다.",
    settings: "새 세션의 기본값을 변경합니다.",
  },
  note: {
    stopped: "중지했습니다.",
    steps: "단계가 많아져 어시스턴트가 멈췄습니다. 계속하려면 “계속”이라고 입력하세요.",
    empty: "모델이 답하지 않았습니다. 다시 물어보세요.",
    error: "답변 없음: {error}",
  },
};
export default messages;
