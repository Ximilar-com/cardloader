import type { Messages } from "..";
import type en from "../en/sidebar";

const messages: Messages<typeof en> = {
  nav: {
    home: "Início",
    chat: "Chat",
    sessions: "Sessões",
    cards: "Cartas",
    settings: "Configurações",
    marketplaces: "Marketplaces",
  },
  unsavedSettings: "Configurações não salvas",
  poweredBy: "Com tecnologia Ximilar",
  update: "Atualizar",
  updateAvailable: "O Cardloader {version} está disponível",
  toast: {
    noneUpsideDown: "Nenhuma destas cartas está de cabeça para baixo",
    turned: { one: "{count} carta endireitada", other: "{count} cartas endireitadas" },
    turnedSkipped: {
      one: "{count} carta endireitada · {skipped} não estavam de cabeça para baixo",
      other: "{count} cartas endireitadas · {skipped} não estavam de cabeça para baixo",
    },
  },
};
export default messages;
