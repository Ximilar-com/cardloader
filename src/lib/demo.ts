// Browser preview: `npm run dev` outside Tauri answers the Rust commands with demo data, so the UI can be
// developed (and reviewed) in a plain browser. Never part of a production build. With `VITE_DEMO_SNAPSHOT` the
// sessions are real ones the app made (`db::tests::snapshot_for_the_browser_ui`), for screenshots of real results.

import { emit } from "@tauri-apps/api/event";
import { demoChat, demoChatCount } from "./demoChat";
import { mockConvertFileSrc, mockIPC } from "@tauri-apps/api/mocks";
import type {
  BulkEdit,
  CardGroup,
  CardQuery,
  EbayListing,
  EbayPreview,
  CardCondition,
  ListingEdit,
  ListingPlan,
  EbayProgress,
  Inventory,
  ItemDetail,
  ItemEdit,
  ItemSummary,
  Json,
  LlmModel,
  LlmService,
  MarketListing,
  ModelStatus,
  PriceRange,
  SaleInput,
  SavedView,
  Session,
  SettingsView,
  TitleField,
  TitlePreview,
  TitleTemplate,
} from "./api";
import { MAX_TITLE, NO_GROUP, USUAL_TITLE, type GroupKind, type Money } from "./api";
import { matchOf, needsReview, representativePrice, rotationOf, tier } from "./cardview";
import { EBAY_COUNTRIES, EBAY_LANGUAGES } from "./ebayLists";
import { EBAY_SITES } from "./ebaySites";
import { addMoney, LLM_NAMES } from "./format";
import { patternOf, piecesOf, wordsOf } from "./titlePattern";

const CARDS = [
  ["Charizard ex", "Obsidian Flames", "OBF", "125", "2023", "Pokemon", 0.12, 24.99, 9.0, "Mint", "#f97316"],
  ["Black Lotus", "Alpha", "LEA", "232", "1993", "Magic The Gathering", 0.22, 18500, null, null, "#334155"],
  [
    "Blue-Eyes White Dragon",
    "Legend of Blue Eyes",
    "LOB",
    "001",
    "2002",
    "Yu-Gi-Oh!",
    0.35,
    89.5,
    7.5,
    "Near Mint",
    "#2563eb",
  ],
  ["Monkey D. Luffy", "Romance Dawn", "OP01", "024", "2022", "One Piece", 0.18, 12.0, 8.5, "Near Mint", "#dc2626"],
  ["Shohei Ohtani", "Topps Chrome", "TC", "150", "2018", "Baseball", 0.28, 310.0, 6.0, "Excellent", "#0d9488"],
  ["Pikachu", "Base Set", "BS", "58", "1999", "Pokemon", 0.44, 4.5, 8.0, "Near Mint", "#eab308"],
] as const;

function cardSvg(name: string, color: string): string {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="315" height="440" viewBox="0 0 315 440">
    <rect width="315" height="440" rx="16" fill="${color}"/>
    <rect x="18" y="18" width="279" height="404" rx="10" fill="white" opacity="0.92"/>
    <rect x="34" y="70" width="247" height="190" rx="6" fill="${color}" opacity="0.35"/>
    <text x="34" y="54" font-family="sans-serif" font-size="20" font-weight="700" fill="#0f172a">${name}</text>
    <rect x="34" y="285" width="247" height="10" rx="5" fill="#cbd5e1"/>
    <rect x="34" y="305" width="200" height="10" rx="5" fill="#cbd5e1"/>
    <rect x="34" y="325" width="220" height="10" rx="5" fill="#cbd5e1"/></svg>`;
  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}

const now = () => new Date().toISOString();

/** TCGplayer's name of a graded condition, as `CardCondition::read` + `tcgplayer::condition_name` give it. */
function tcgplayerCondition(text: string): string | null {
  const t = text
    .trim()
    .toLowerCase()
    .split(" (")[0]
    .replace(/^raw - /, "")
    .replace(/ or better$/, "");
  if (["gem mint", "mint", "near mint", "nm", "nm-mt", "near mint-mint"].includes(t)) return "Near Mint";
  if (["excellent", "ex", "lightly played", "light played", "lp"].includes(t)) return "Lightly Played";
  if (["very good", "vg", "good", "moderately played", "mp"].includes(t)) return "Moderately Played";
  if (["poor", "fair", "heavily played", "hp", "damaged", "dmg", "played"].includes(t)) return "Heavily Played";
  return null;
}

/** A card in a graded slab whose label was read, as `market::slabbed` decides: a slab Ximilar saw without reading its
 * company or grade is sold as ungraded. */
const slabbed = (i: Pick<ItemSummary, "slab">) => !!i.slab && !!(i.slab.company.trim() || i.slab.grade.trim());

const settings: SettingsView = {
  apiBaseUrl: "https://api.ximilar.com",
  workspace: null,
  defaultFolder: "/Users/demo/Cards",
  defaultCropFolder: null,
  defaultSaveCrops: false,
  defaultCropFormat: "jpg",
  defaultScanner: "fujitsu:fi-8170:1234",
  scan: {
    dpi: 600,
    color: "color",
    duplex: true,
    pageWidthMm: 66,
    pageHeightMm: 92,
    multifeed: "off",
    rotation: "none",
    backFirst: false,
  },
  defaultTask: "identify",
  defaultIdMode: "auto",
  defaultGrading: "grade",
  defaultPairing: "single",
  defaultSubcategory: "",
  defaultConditionMode: "ebay_tcg",
  defaultSources: ["scanner", "folder"],
  // The demo starts with the setup, as a first launch does.
  setupDone: false,
  language: "en",
  theme: "",
  priceStats: true,
  concurrency: 3,
  syncByDefault: true,
  engine: "ximilar",
  localModel: "lfm2.5-vl-3b",
  localDevice: "",
  llm: {
    service: "claude",
    openaiModel: "gpt-6.2-sol",
    claudeModel: "claude-opus-5-5",
    openrouterModel: "google/gemini-3.8-flash",
  },
  ebay: {
    sandbox: true,
    appId: "Demo-Cardload-SBX-0a1b2c3d4-5e6f7a8b",
    ruName: "Demo-Demo-Cardload-abcdef",
    marketplace: "EBAY_US",
    searchMarketplace: "EBAY_US",
    fulfillmentPolicyId: "ship-1",
    paymentPolicyId: "pay-1",
    returnPolicyId: "return-1",
    locationKey: "home",
    username: "demo-seller",
  },
  titles: [],
  csvColumns: [],
  csvHeaders: {},
  csvFolder: null,
  cardViews: [],
  cardColumns: null,
  listingColumns: null,
  mcp: {
    enabled: true,
    port: 47821,
    allowRun: true,
    allowDelete: false,
    allowMarket: false,
    allowSettings: false,
    allowWeb: false,
    instructions: "",
  },
  chat: { mode: "ask", service: "", model: "" },
  tokenSet: true,
  tokenStorage: "keychain",
  ebayCertSet: true,
  ebayConnected: true,
  imgbbKeySet: true,
  llmKeys: ["claude", "openrouter"],
  ebaySearch: true,
};

/** A few of each service's models, as `llm_models` lists them. */
const llmModels: Record<LlmService, LlmModel[]> = {
  openai: ["gpt-6.2-sol", "gpt-5.5", "o4-mini"].map((id) => ({ id, name: id })),
  claude: [
    { id: "claude-opus-5-5", name: "Claude Opus 5.5" },
    { id: "claude-sonnet-5-5", name: "Claude Sonnet 5.5" },
    { id: "claude-haiku-5-5", name: "Claude Haiku 5.5" },
  ],
  openrouter: [
    { id: "google/gemini-3.8-flash", name: "Google: Gemini 3.8 Flash" },
    { id: "openai/gpt-6.2-sol", name: "OpenAI: GPT-6.2 Sol" },
    { id: "anthropic/claude-opus-5.5", name: "Anthropic: Claude Opus 5.5" },
    { id: "anthropic/claude-haiku-5.5", name: "Anthropic: Claude Haiku 5.5" },
  ],
};

/** What the demo's assistant (the Chat page) answers from. */
const chatData = {
  settings,
  sessions: () => sessions.map((s) => session(s.id)),
  cards: () => [...items.values()].flat().map(summary),
};

let mcpToken = "cl_demo0a1b2c3d4e5f60718293a4b5c6d7e8f9";

/** Claude Desktop is installed and not set up yet, until "Add to Claude Desktop". */
const claudeDesktop = {
  installed: true,
  configured: false,
  path: "/Users/demo/Library/Application Support/Claude/claude_desktop_config.json",
};

/** What `mcp_status` says: the server runs while agents are turned on. */
function mcpStatus() {
  const { enabled, port } = settings.mcp;
  return {
    enabled,
    running: enabled,
    url: enabled ? `http://127.0.0.1:${port}/mcp` : null,
    token: enabled ? mcpToken : null,
    command: "/Applications/Cardloader.app/Contents/MacOS/cardloader",
    error: null,
    lastUsed: enabled ? new Date(Date.now() - 4 * 60_000).toISOString() : null,
  };
}

const ebaySetup = {
  username: "demo-seller",
  optedIn: true,
  fulfillmentPolicies: [
    { id: "ship-1", name: "Cards — tracked letter" },
    { id: "ship-2", name: "Cards — free shipping over $50" },
  ],
  paymentPolicies: [{ id: "pay-1", name: "Managed payments" }],
  returnPolicies: [
    { id: "return-1", name: "30 days, buyer pays" },
    { id: "return-2", name: "No returns" },
  ],
  locations: [{ id: "home", name: "Cardloader (Portland 97201 US)" }],
};

/** The seller's setup with the policies of a site (`marketplace`, else the saved one): each site has its own. */
function setupOn(marketplace: unknown) {
  const site = EBAY_SITES.find((s) => s.id === (marketplace || settings.ebay.marketplace)) ?? EBAY_SITES[0];
  const setup = structuredClone(ebaySetup);
  if (site.id === "EBAY_US") return setup;
  const suffix = site.id.slice(5).toLowerCase();
  const own = (p: { id: string; name: string }) => ({ id: `${p.id}-${suffix}`, name: `${p.name} (${site.site})` });
  return {
    ...setup,
    fulfillmentPolicies: setup.fulfillmentPolicies.map(own),
    paymentPolicies: setup.paymentPolicies.map(own),
    returnPolicies: setup.returnPolicies.map(own),
  };
}

const sessions: Session[] = [];
const items = new Map<string, ItemDetail[]>();

/** The collections and the boxes: rows with ids that cards, sessions and saved views refer to, as in Rust. */
type Group = { id: number; name: string; color?: string };
const groups: Record<GroupKind, Group[]> = {
  collection: [
    { id: 1, name: "For sale", color: "green" },
    { id: 2, name: "Personal", color: "violet" },
  ],
  location: [
    { id: 1, name: "Box 1", color: "amber" },
    { id: 2, name: "Box 2, Row A" },
    { id: 3, name: "Box 10" },
  ],
};
const groupName = (kind: GroupKind, id?: number | null) => groups[kind].find((g) => g.id === id)?.name ?? "";
/** The row of that name, whatever its case; a new one for a new name. */
function groupNamed(kind: GroupKind, name: string): Group | null {
  const typed = name.trim();
  if (!typed) return null;
  let group = groups[kind].find((g) => g.name.toLowerCase() === typed.toLowerCase());
  if (!group) {
    group = { id: Math.max(0, ...groups[kind].map((g) => g.id)) + 1, name: typed };
    groups[kind].push(group);
  }
  return group;
}
/** Where a card, a session's options and a saved view keep the id of a kind of group. */
const idField = (kind: GroupKind) => (kind === "collection" ? "collectionId" : "locationId");
/** The card refers to the group, and is shown by its name (kept on the card, as Rust reads it with it). */
function setGroup(kind: GroupKind, item: ItemDetail, id: number | null) {
  item[idField(kind)] = id;
  item[kind] = groupName(kind, id);
}

function counts(id: string) {
  const list = items.get(id) ?? [];
  const n = (s: string) => list.filter((i) => i.status === s).length;
  return {
    total: list.length,
    done: n("done"),
    errors: n("error"),
    queued: n("queued"),
    inProgress: n("recognizing"),
    grading: n("grading"),
    synced: list.filter((i) => i.synced).length,
    totalPrice: list.reduce((a, i) => a + (i.priceCurrency === "USD" ? (i.price ?? 0) : 0), 0),
    values: addMoney(list.map((i) => (i.price ? [{ currency: i.priceCurrency, total: i.price }] : []))),
    ebayDrafts: list.filter((i) => i.ebay?.status === "draft").length,
    ebayScheduled: list.filter((i) => i.ebay?.status === "scheduled").length,
    ebayListed: list.filter((i) => i.ebay?.status === "listed").length,
    ebaySold: list.filter((i) => i.ebay?.status === "sold").length,
    toReview: list.filter(needsReview).length,
    calls: list.reduce((a, i) => a + i.calls, 0),
    inputTokens: list.reduce((a, i) => a + (i.inputTokens ?? 0), 0),
    outputTokens: list.reduce((a, i) => a + (i.outputTokens ?? 0), 0),
    pricing: 0,
    cropping: 0,
    gradeStage: list.filter((i) => i.status === "grading" && i.stage === "grade").length,
  };
}

/** A card's grading as the ratings of an AI agent or an LLM service make it (`local::grade::judge`): its sides, and
 * the note with them. */
const agentGrading = (final: number, note: string, engine = "agent") => ({
  endpoint: "grade",
  engine,
  scale: "tcgplayer",
  note,
  response: {
    records: [
      {
        _id: "card",
        grades: {
          corners: final,
          edges: final + 0.5,
          surface: final + 0.5,
          centering: final,
          final,
          condition: final >= 8 ? "Near Mint" : "Lightly Played",
        },
      },
    ],
  },
});

/** A copy, as the real IPC delivers: React must see a new object. */
/** A number no session has, even after one was deleted. */
function newSessionId(): string {
  return `demo-${Math.max(0, ...sessions.map((x) => Number(x.id.replace("demo-", "")) || 0)) + 1}`;
}

function session(id: string): Session {
  const s = sessions.find((x) => x.id === id);
  // As `Db::session`: the preview keeps nothing over a reload, so a session made before one isn't there any more.
  if (!s) throw `session ${id} not found`;
  s.counts = counts(id);
  return structuredClone(s);
}

function makeItem(sessionId: string, seq: number): ItemDetail {
  const locationId = seq <= 6 ? 1 : seq <= 12 ? 2 : seq <= 16 ? 3 : null;
  const collectionId = seq <= 10 ? 1 : seq <= 13 ? 2 : null;
  const [name, setName, setCode, cardNumber, year, subcategory, distance, price, grade, condition, color] =
    CARDS[(seq - 1) % CARDS.length];
  const img = cardSvg(name, color);
  // Every third card is in a graded slab.
  const slab =
    seq % 3 === 0
      ? {
          company: ["PSA", "BGS", "CGC"][(seq / 3 - 1) % 3],
          grade: ["10", "9.5", "9"][(seq / 3 - 1) % 3],
          certificate: String(81_204_310 + seq * 7),
        }
      : null;
  return {
    id: Number(`${sessions.findIndex((s) => s.id === sessionId) + 1}${String(seq).padStart(4, "0")}`),
    sessionId,
    seq,
    status: "done",
    frontPath: `/Users/demo/Cards/card_${String(seq).padStart(3, "0")}_front.jpg`,
    backPath: `/Users/demo/Cards/card_${String(seq).padStart(3, "0")}_back.jpg`,
    thumbPath: img,
    previewPath: img,
    backPreviewPath: cardSvg("Back", "#475569"),
    idType: subcategory === "Baseball" ? "sport" : "tcg",
    name,
    fullName: `${name} ${setName} (${setCode}) #${cardNumber}`,
    setName,
    setCode,
    cardNumber,
    series: "",
    year,
    subcategory,
    brand: subcategory === "Baseball" ? "Topps" : "",
    team: subcategory === "Baseball" ? "Los Angeles Angels" : "",
    serial: "",
    features: "",
    title: "",
    stage: null,
    confidence: distance <= 0.3 ? "high" : distance <= 0.4 ? "medium" : "low",
    distance,
    price,
    grade,
    condition,
    slab,
    error: null,
    synced: true,
    picked: false,
    edited: false,
    // A few cards an agent accepted over MCP.
    reviewed: seq % 5 === 2,
    agentReviewed: seq % 5 === 2,
    reviewNote: seq % 5 === 2 ? `Name and #${cardNumber} match the picture` : "",
    notes: "",
    location: groupName("location", locationId),
    collection: groupName("collection", collectionId),
    locationId,
    collectionId,
    // One sold at a show and handed over, two sold online and still in their boxes.
    sold:
      seq === 3
        ? { at: now(), price: price ?? null, currency: "USD", via: "Card show", picked: true }
        : seq === 5 || seq === 11
          ? { at: now(), price: price ?? null, currency: "USD", via: "Whatnot", picked: false }
          : null,
    updatedAt: now(),
    eventId: `demo${seq}`,
    remoteId: null,
    ebay: null,
    ebaySku: null,
    ebayOfferId: null,
    ebayImages: [],
    recognition: {
      endpoint: subcategory === "Baseball" ? "collectibles/v2/sport_id" : "collectibles/v2/tcg_id",
      id_type: subcategory === "Baseball" ? "sport" : "tcg",
      // A sports card read from both sides, with magic AI.
      ...(subcategory === "Baseball" ? { sides: ["front", "back"], magic_ai_used: true } : {}),
      response: {
        records: [
          {
            _objects: [
              {
                name: "Card",
                // Every fourth card was fed upside down.
                ...(seq % 4 === 0
                  ? { _tags: { Rotation: [{ id: "rot", name: "rotated_upside_down", prob: 0.99893 }] } }
                  : {}),
                _identification: {
                  best_match: {
                    name,
                    full_name: `${name} ${setName} (${setCode}) #${cardNumber}`,
                    set: setName,
                    set_code: setCode,
                    card_number: cardNumber,
                    year,
                    links: { "tcgplayer.com": "https://www.tcgplayer.com", "ebay.com": "https://www.ebay.com" },
                    price_stats: [
                      {
                        stats_type: "ungraded",
                        value: { median: price, min: price * 0.7, max: price * 1.6, latest: price * 1.1 },
                      },
                      {
                        stats_type: "graded",
                        value: { median: price * 2.4, min: price * 1.5, max: price * 4, latest: price * 2.2 },
                      },
                    ],
                  },
                  alternatives: [
                    {
                      name,
                      full_name: `${name} ${setName} (${setCode}) #${cardNumber}a`,
                      set: setName,
                      set_code: setCode,
                      card_number: `${cardNumber}a`,
                      year,
                      links: { "tcgplayer.com": "https://www.tcgplayer.com" },
                      price_stats: [{ stats_type: "ungraded", value: { median: price * 1.3 } }],
                    },
                    {
                      name,
                      full_name: `${name} Commander Masters (CMM) #517`,
                      set: "Commander Masters",
                      set_code: "CMM",
                      card_number: "517",
                      year: "2023",
                      links: { "tcgplayer.com": "https://www.tcgplayer.com" },
                      price_stats: [{ stats_type: "ungraded", value: { median: price * 0.4 } }],
                    },
                    {
                      name: "Port Town",
                      full_name: "Port Town Commander Masters (CMM) #1019",
                      set: "Commander Masters",
                      set_code: "CMM",
                      card_number: "1019",
                      year: "2023",
                    },
                    {
                      name: "The Great Henge",
                      full_name: "The Great Henge Commander Masters (CMM) #294",
                      set: "Commander Masters",
                      set_code: "CMM",
                      card_number: "294",
                      year: "2023",
                      price_stats: [{ stats_type: "ungraded", value: { median: 31.2 } }],
                    },
                  ],
                  distances: [distance, distance + 0.04, distance + 0.11, distance + 0.19, distance + 0.27],
                },
              },
              ...(slab
                ? [
                    {
                      name: "Slab Label",
                      _tags: { Company: [{ name: slab.company }] },
                      _identification: {
                        best_match: {
                          name: name.toUpperCase(),
                          grade: slab.grade,
                          certificate_number: slab.certificate,
                        },
                      },
                    },
                  ]
                : []),
            ],
          },
        ],
      },
    },
    grading:
      grade == null
        ? null
        : {
            endpoint: "grade",
            response: {
              records: [
                {
                  grades: {
                    corners: grade + 0.5,
                    edges: grade,
                    surface: grade - 1,
                    centering: Math.min(10, grade + 1),
                    final: grade,
                    condition,
                  },
                  card: [{ centering: { "left/right": "48/52", "top/bottom": "53/47" } }],
                },
                { grades: { final: grade - 0.5 } },
              ],
            },
          },
    gradingImages: [],
    crop: null,
    cropImages: [],
    market: null,
    marketRange: null,
    priceNote: null,
    priceCurrency: "USD",
    calls: grade == null ? 2 : 3,
    analyzedAt: now(),
  };
}

/** A crop session's card: no identification, its crops in the session's folder. */
function makeCrop(sessionId: string, seq: number): ItemDetail {
  const card = makeItem(sessionId, seq);
  const file = `scan_${String(seq).padStart(4, "0")}`;
  const back = cardSvg("Back", "#475569");
  return {
    ...card,
    frontPath: `/Users/demo/Cards/to-crop/${file}.jpg`,
    backPath: `/Users/demo/Cards/to-crop/${file}b.jpg`,
    idType: null,
    name: "",
    fullName: "",
    setName: "",
    setCode: "",
    cardNumber: "",
    year: "",
    subcategory: "",
    brand: "",
    team: "",
    confidence: null,
    distance: null,
    price: null,
    grade: null,
    condition: null,
    slab: null,
    synced: false,
    reviewed: false,
    agentReviewed: false,
    reviewNote: "",
    notes: "",
    location: "",
    collection: "",
    sold: null,
    recognition: null,
    grading: null,
    gradingImages: [],
    crop: {
      endpoint: "crop_level",
      response: {
        endpoint: "crop_level",
        records: [
          { _id: "front", _status: { code: 200, text: "OK" }, _img_url: "https://example.com/front.webp" },
          { _id: "back", _status: { code: 200, text: "OK" }, _img_url: "https://example.com/back.webp" },
        ],
      },
    },
    cropImages: [card.previewPath!, back],
    calls: 1,
  };
}

/** What `PriceRange::of` does in Rust: the range of the listings that count. */
function rangeOf(listings: MarketListing[]): PriceRange | null {
  const counted = listings
    .filter((l) => l.counted)
    .map((l) => l.price)
    .sort((x, y) => x - y);
  if (!counted.length) return null;
  const mid = Math.floor(counted.length / 2);
  return {
    min: counted[0],
    max: counted[counted.length - 1],
    average: Math.round((counted.reduce((x, y) => x + y, 0) / counted.length) * 100) / 100,
    median: counted.length % 2 ? counted[mid] : (counted[mid - 1] + counted[mid]) / 2,
    count: counted.length,
    currency: listings[0]?.currency ?? "USD",
  };
}

/** Active eBay listings of a card around its price, as `find_ebay_listings` keeps them; with a `note`, an agent kept
 * only the ones that are the card (the last two are a lot and a graded copy). */
function withMarket(
  item: ItemDetail,
  note: string,
  query?: string,
  site = "EBAY_US",
): Pick<ItemDetail, "market" | "marketRange"> {
  // Another site's listings are in its currency.
  const currency = EBAY_SITES.find((s) => s.id === site)?.currency ?? "USD";
  const base = item.price ?? 12;
  const title = `${item.name} ${item.setName} #${item.cardNumber}`;
  const prices = [0.82, 0.9, 0.97, 1.0, 1.04, 1.12, 1.25, 4.6, 7.9];
  const listings: MarketListing[] = prices.map((f, i) => ({
    id: `v1|11055${item.id}${i}|0`,
    title:
      i === 7
        ? `Lot of 20 cards incl. ${item.name}`
        : i === 8
          ? `${title} PSA 10`
          : `${title} ${["NM", "LP", "Near Mint"][i % 3]}`,
    price: Math.round(base * f * 100) / 100,
    currency,
    url: "https://www.ebay.com/",
    image: null,
    condition: "Ungraded",
    buying: ["FIXED_PRICE"],
    country: "US",
    counted: !note || i < 7,
  }));
  const range = rangeOf(listings);
  return {
    market: {
      query: query ?? title,
      marketplace: site,
      categoryId: "183454",
      searchedAt: now(),
      total: 43,
      listings,
      note,
      range,
    },
    marketRange: range,
  };
}

/** What `select_match` does in Rust: the candidate swaps places with the best match. */
function selectMatch(id: number, index: number): ItemDetail {
  const item = [...items.values()].flat().find((i) => i.id === id)!;
  const ident: Json = matchOf(item.recognition?.response).ident;
  const [picked] = ident.alternatives.splice(index, 1);
  ident.alternatives.unshift(ident.best_match);
  ident.best_match = picked;
  const d: number[] = ident.distances;
  const [dist] = d.splice(index + 1, 1);
  d.splice(1, 0, d[0]);
  d[0] = dist;
  Object.assign(item, {
    name: picked.name,
    fullName: picked.full_name,
    setName: picked.set,
    setCode: picked.set_code,
    cardNumber: picked.card_number,
    year: String(picked.year ?? ""),
    distance: dist ?? null,
    confidence: tier(dist),
    price: representativePrice(picked.price_stats),
    picked: true,
    edited: false,
    reviewed: true,
    agentReviewed: false,
    reviewNote: "",
    updatedAt: now(),
  });
  void emit("item-updated", summary(item));
  void emit("session-updated", session(item.sessionId));
  return item;
}

/** What `turn_item` does in Rust, without new pictures: the demo's cards are drawn upright. */
function turnItem(item: ItemDetail): ItemDetail {
  for (const record of item.recognition.response.records) {
    for (const o of record._objects ?? []) {
      const tag = o._tags?.Rotation?.[0];
      if (tag && tag.name !== "rotation_ok") Object.assign(tag, { found: tag.name, name: "rotation_ok" });
    }
  }
  void emit("item-updated", summary(item));
  return item;
}

/** Which cards a `CardQuery::stock` asks for (`db::stock`). */
function inStock(stock: string, i: ItemSummary): boolean {
  const listed = i.ebay?.status === "listed" || i.ebay?.status === "scheduled";
  if (stock === "in_stock") return !i.sold;
  if (stock === "listed") return !i.sold && listed;
  if (stock === "unlisted") return !i.sold && !listed;
  if (stock === "sold") return !!i.sold;
  if (stock === "to_pick") return !!i.sold && !i.sold.picked;
  return true;
}

/** Names as shelves are walked: "Box 2" before "Box 10" (`db::natural_order`). */
const byName = new Intl.Collator("en", { numeric: true, sensitivity: "base" });

/** What `get_inventory` does in Rust. */
function inventory(): Inventory {
  const cards = [...items.values()].flat().filter((i) => (i.status === "done" || i.status === "grading") && i.name);
  const listed = (kind: GroupKind): CardGroup[] =>
    groups[kind]
      .map((g) => {
        const mine = cards.filter((i) => !i.sold && i[idField(kind)] === g.id);
        const values: Money[] = [];
        for (const i of mine.filter((i) => i.price)) {
          const currency = i.priceCurrency || "USD";
          const sum = values.find((m) => m.currency === currency);
          if (sum) sum.total += i.price!;
          else values.push({ currency, total: i.price! });
        }
        return { ...g, cards: mine.length, values };
      })
      .sort((a, b) => byName.compare(a.name, b.name));
  return {
    collections: listed("collection"),
    locations: listed("location"),
    toPick: cards.filter((i) => i.sold && !i.sold.picked).length,
  };
}

/** A collection or box is gone: its cards, sessions and saved views refer to `to` (another one, or none). */
function moveGroup(kind: GroupKind, id: number, to: number | null): number {
  const field = idField(kind);
  groups[kind] = groups[kind].filter((g) => g.id !== id);
  for (const s of sessions) {
    if (s.options[field] === id) s.options[field] = to;
  }
  for (const v of settings.cardViews) {
    if (v[field] === id) v[field] = to;
  }
  return changeCards(
    [...items.values()].flat().map((i) => i.id),
    (i) => {
      if (i[field] !== id) return false;
      setGroup(kind, i, to);
    },
  );
}

function changeCards(ids: number[], change: (i: ItemDetail) => boolean | void): number {
  let n = 0;
  for (const i of [...items.values()].flat().filter((i) => ids.includes(i.id))) {
    if (change(i) === false) continue;
    n += 1;
    void emit("item-updated", summary(i));
  }
  return n;
}

/** What `search_cards` does in Rust. */
/** `db::on_ebay`: where a card is on eBay. */
function onEbay(where: string, c: ItemSummary): boolean {
  const status = c.ebay?.status ?? null;
  const listed = status === "draft" || status === "scheduled" || status === "listed";
  switch (where) {
    case "on_ebay":
      return listed;
    case "prepared":
      return status === "draft";
    case "scheduled":
      return status === "scheduled";
    case "live":
      return status === "listed";
    case "ended":
      return status === "ended";
    case "off_ebay":
      return !listed;
    case "refused":
      return !!c.ebay?.error;
    default:
      return true;
  }
}

function searchCards(query: CardQuery, limit: number, offset: number) {
  const filter = query.filter;
  const q = query.text.trim().toLowerCase();
  const all = [...items.values()].flat().filter((i) => (i.status === "done" || i.status === "grading") && i.name);
  const key = (i: ItemDetail) => `${i.name}|${i.setName}|${i.cardNumber}`.toLowerCase();
  const copies = new Map<string, number>();
  for (const i of all) copies.set(key(i), (copies.get(key(i)) ?? 0) + 1);
  const found = all
    .map((i) => ({
      ...summary(i),
      sessionName: sessions.find((s) => s.id === i.sessionId)?.name ?? "",
      copies: copies.get(key(i)) ?? 1,
    }))
    .filter((c) =>
      filter === "review"
        ? needsReview(c)
        : filter === "graded"
          ? c.grade != null || c.slab != null
          : filter === "duplicates"
            ? c.copies > 1
            : filter === "agent"
              ? c.reviewed && c.agentReviewed
              : true,
    )
    .filter((c) => inStock(query.stock, c))
    .filter((c) => onEbay(query.ebay, c))
    .filter((c) => query.collectionId == null || (c.collectionId ?? NO_GROUP) === query.collectionId)
    .filter((c) => query.locationId == null || (c.locationId ?? NO_GROUP) === query.locationId)
    .filter(
      (c) =>
        !q ||
        [c.name, c.fullName, c.setName, c.cardNumber, c.location, c.notes, c.collection].some((v) =>
          v.toLowerCase().includes(q),
        ),
    );
  return {
    cards: found.slice(offset, offset + limit),
    total: found.length,
    value: found.reduce((n, c) => n + (c.priceCurrency === "USD" ? (c.price ?? 0) : 0), 0),
    values: addMoney(found.map((c) => (c.price ? [{ currency: c.priceCurrency, total: c.price }] : []))),
  };
}

/** What `update_item` does in Rust (without the full name rebuilt). */
function updateItem(id: number, edit: ItemEdit): ItemDetail {
  const item = [...items.values()].flat().find((i) => i.id === id)!;
  const { notes, location, title, brand, team, serial, features, ...card } = edit;
  // A location typed is the box of that name, or a new one.
  setGroup("location", item, groupNamed("location", location)?.id ?? null);
  const changed = (Object.keys(card) as (keyof typeof card)[]).some((k) => (item[k] ?? "") !== (card[k] ?? ""));
  // Only a change to the card or its price is a review: notes, the location, the card's details and its listing
  // title alone leave it as it was.
  Object.assign(item, changed ? { ...card, edited: true, reviewed: true, agentReviewed: false, reviewNote: "" } : {}, {
    notes: notes.trim(),
    title: title.trim(),
    brand: brand.trim(),
    team: team.trim(),
    serial: serial.trim(),
    features: features.trim(),
    updatedAt: now(),
  });
  void emit("item-updated", summary(item));
  void emit("session-updated", session(item.sessionId));
  return item;
}

function changeItems(sessionId: string, ids: number[], change: (i: ItemDetail) => void): number {
  const list = (items.get(sessionId) ?? []).filter((i) => ids.includes(i.id));
  for (const i of list) {
    change(i);
    void emit("item-updated", summary(i));
  }
  void emit("session-updated", session(sessionId));
  return list.length;
}

const DETAIL_ONLY = [
  "eventId",
  "previewPath",
  "backPreviewPath",
  "recognition",
  "grading",
  "gradingImages",
  "calls",
  "analyzedAt",
  "remoteId",
  "ebaySku",
  "ebayOfferId",
  "ebayImages",
  "crop",
  "cropImages",
  "market",
];

function summary(i: ItemDetail): ItemSummary {
  return Object.fromEntries(Object.entries(i).filter(([k]) => !DETAIL_ONLY.includes(k))) as unknown as ItemSummary;
}

function seed() {
  const base = {
    error: null,
    finishedAt: null,
    remoteSessionId: null,
    syncError: null,
    ebayError: null,
    ebayCheckedAt: null,
    counts: counts(""),
  };
  const options = {
    task: "identify" as const,
    saveCrops: false,
    cropFolder: "",
    cropLevel: true,
    cropFormat: "jpg" as const,
    priceStats: true,
    slab: false,
    grading: "grade" as const,
    conditionMode: "ebay",
    pairing: "front_back" as const,
    bothSides: false,
    magicAi: false,
    customEndpoint: "",
    skipDetection: false,
    knownCategory: false,
    knownSide: false,
    knownRotation: false,
    alphabet: "",
    subcategory: "",
    scan: settings.scan,
    syncRemote: true,
    engine: "ximilar" as const,
    localModel: "lfm2.5-vl-3b",
  };
  sessions.push(
    {
      ...base,
      id: "demo-1",
      name: "Binder #3 — vintage Pokémon",
      sourceKind: "folder",
      sourceRef: "/Users/demo/Cards/binder3",
      idMode: "auto",
      options: { ...options, slab: true },
      status: "completed",
      createdAt: "2026-10-14T16:20:00Z",
      startedAt: "2026-10-14T16:20:00Z",
      remoteSessionId: "7c0e",
    },
    {
      ...base,
      id: "demo-3",
      name: "Shoebox — modern Magic",
      sourceKind: "folder",
      sourceRef: "/Users/demo/Cards/shoebox",
      idMode: "tcg",
      // Each task by its own engine: Ximilar identifies, the local model grades, eBay's listings price.
      options: {
        ...options,
        syncRemote: false,
        gradeEngine: "local" as const,
        prices: "ebay" as const,
        priceStats: false,
        conditionMode: "tcgplayer",
        subcategory: "Magic The Gathering",
      },
      status: "stopped",
      createdAt: "2026-10-12T09:05:00Z",
      startedAt: "2026-10-12T09:05:00Z",
      remoteSessionId: null,
    },
    {
      ...base,
      id: "demo-5",
      name: "Binder #7 — read by Claude",
      sourceKind: "folder",
      sourceRef: "/Users/demo/Cards/binder7",
      idMode: "auto",
      options: {
        ...options,
        engine: "agent" as const,
        grading: "grade" as const,
        gradeEngine: "agent" as const,
        conditionMode: "tcgplayer",
        syncRemote: false,
        prices: "agent" as const,
        priceStats: false,
      },
      status: "running",
      createdAt: "2026-10-16T18:00:00Z",
      startedAt: "2026-10-16T18:00:00Z",
      remoteSessionId: null,
    },
    {
      ...base,
      id: "demo-6",
      name: "Shop box — read by an LLM",
      sourceKind: "folder",
      sourceRef: "/Users/demo/Cards/shop-box",
      idMode: "auto",
      options: {
        ...options,
        engine: "llm" as const,
        gradeEngine: "llm" as const,
        llmService: "claude" as const,
        llmModel: "",
        bothSides: true,
        conditionMode: "tcgplayer",
        syncRemote: false,
        prices: "ebay" as const,
        priceStats: false,
      },
      status: "completed",
      createdAt: "2026-10-15T10:15:00Z",
      startedAt: "2026-10-15T10:15:00Z",
      remoteSessionId: null,
    },
    {
      ...base,
      id: "demo-4",
      name: "Listing photos — crops",
      sourceKind: "folder",
      sourceRef: "/Users/demo/Cards/to-crop",
      idMode: "auto",
      options: { ...options, task: "crop" as const, cropFolder: "/Users/demo/Cards/Cropped", syncRemote: false },
      status: "completed",
      createdAt: "2026-10-10T11:30:00Z",
      startedAt: "2026-10-10T11:30:00Z",
      remoteSessionId: null,
    },
    {
      ...base,
      id: "demo-2",
      name: "fi-8170 batch — sports",
      sourceKind: "scanner",
      sourceRef: "fujitsu:fi-8170:1234",
      idMode: "sport",
      options: { ...options, bothSides: true, magicAi: true },
      status: "draft",
      createdAt: now(),
      startedAt: null,
    },
  );
  items.set(
    "demo-1",
    Array.from({ length: 18 }, (_, i) => makeItem("demo-1", i + 1)),
  );
  // A few of the binder's cards are on eBay already.
  const binder = items.get("demo-1")!;
  const listing = (status: EbayListing["status"], price: number | null, error: string | null = null) => ({
    status,
    price,
    marketplace: "EBAY_US",
    currency: "USD",
    listingId: status === "listed" || status === "sold" ? `1105530${binder.length}${Math.round(price ?? 0)}` : null,
    startsAt: null,
    error,
  });
  binder[0].ebay = listing("listed", 27.5);
  binder[1].ebay = listing("draft", 18500);
  binder[3].ebay = listing("sold", 12);
  // As the app does when eBay says a listing sold: the card is sold there and waits to be pulled.
  binder[3].sold = { at: now(), price: 12, currency: "USD", via: "eBay", picked: false };
  binder[4].ebay = listing(null, null, "Invalid category. (25005)");
  // eBay has each under the label it was prepared with.
  for (const i of binder) if (i.ebay?.status) i.ebaySku = skuOf(i);
  items.set("demo-2", []);
  // Four cards the agent identified and priced from eBay's listings, the last of them waiting for its grade, and two
  // waiting to be identified.
  items.set(
    "demo-5",
    Array.from({ length: 6 }, (_, i) => {
      const card = makeItem("demo-5", i + 1);
      const final = [8.5, 9, 7][i] ?? null;
      const grading =
        final == null
          ? { status: "grading" as const, stage: "grade" as const, grade: null, condition: null, grading: null }
          : {
              grade: final,
              condition: final >= 8 ? "Near Mint" : "Lightly Played",
              grading: agentGrading(
                final,
                "A little whitening on the back's top left corner; the surface looks clean.",
              ),
            };
      if (i < 4)
        return {
          ...card,
          confidence: "agent",
          distance: null,
          price: [24, 8.5, 310, 12][i],
          priceNote: "Median of the 5 listings that are this card; left out a lot of 20.",
          slab: null,
          reviewed: false,
          agentReviewed: false,
          recognition: { endpoint: "agent", certainty: "high", note: "name and number are clear on the back" },
          ...grading,
          ...withMarket(card, "Left out a lot of 20 cards and a graded copy."),
        };
      return {
        ...card,
        status: "recognizing" as const,
        name: "",
        fullName: "",
        setName: "",
        cardNumber: "",
        idType: null,
        confidence: null,
        distance: null,
        price: null,
        grade: null,
        condition: null,
        slab: null,
        recognition: null,
        grading: null,
      };
    }),
  );
  // Read and graded by an LLM service: no match score, its tokens counted.
  items.set(
    "demo-6",
    Array.from({ length: 8 }, (_, i) => {
      const card = makeItem("demo-6", i + 1);
      const final = [9, 8.5, 7, 9.5, 8, 9, 6.5, 8.5][i];
      const usage = { input: 5210 + i * 37, output: 640 + i * 21 };
      return {
        ...card,
        confidence: "llm",
        distance: null,
        calls: 0,
        inputTokens: usage.input * 2,
        outputTokens: usage.output * 2,
        slab: null,
        reviewed: false,
        agentReviewed: false,
        recognition: {
          endpoint: "llm/claude",
          model: "claude-opus-5-5",
          usage,
          images: "front+back",
          certainty: i === 4 ? "medium" : "high",
          note: "The number and the set symbol are clear on the front.",
        },
        grade: final,
        condition: final >= 8 ? "Near Mint" : "Lightly Played",
        grading: {
          ...agentGrading(final, "Light whitening on the back's lower edge; the surface looks clean.", "llm/claude"),
          model: "claude-opus-5-5",
          usage,
        },
      };
    }),
  );
  items.set(
    "demo-4",
    Array.from({ length: 6 }, (_, i) => makeCrop("demo-4", i + 1)),
  );
  items.set(
    "demo-3",
    // Priced from ebay.de's listings: euros, kept apart from dollars.
    Array.from({ length: 7 }, (_, i) => ({ ...makeItem("demo-3", i + 1), priceCurrency: i < 4 ? "EUR" : "USD" })),
  );
}

/** Simulates a run: cards arrive, get recognised, then graded. */
function simulate(id: string) {
  const s = sessions.find((x) => x.id === id)!;
  s.status = "running";
  void emit("session-updated", session(id));
  const list = items.get(id)!;
  let seq = list.length;
  const timer = setInterval(() => {
    if (s.status !== "running") return clearInterval(timer);
    seq += 1;
    const item = {
      ...makeItem(id, seq),
      status: "recognizing" as const,
      name: "",
      fullName: "",
      setName: "",
      cardNumber: "",
      confidence: null,
      price: null,
      grade: null,
      condition: null,
      synced: false,
    };
    list.push(item);
    void emit("item-updated", summary(item));
    setTimeout(() => {
      const done = { ...makeItem(id, seq), status: "grading" as const, grade: null, condition: null, synced: false };
      list[list.indexOf(item)] = done;
      void emit("item-updated", summary(done));
      void emit("session-updated", session(id));
      setTimeout(() => {
        const graded = makeItem(id, done.seq);
        list[list.findIndex((x) => x.id === done.id)] = graded;
        void emit("item-updated", summary(graded));
        void emit("session-updated", session(id));
      }, 1800);
    }, 900);
    void emit("session-updated", session(id));
    if (seq >= 24) {
      clearInterval(timer);
      setTimeout(() => {
        s.status = "completed";
        void emit("session-updated", session(id));
      }, 3000);
    }
  }, 700);
}

/** Analyses the queued cards again, one after another, as `Runner::analyse_queued` does: no new cards. */
function analyseQueued(id: string) {
  const s = sessions.find((x) => x.id === id)!;
  const queue = (items.get(id) ?? []).filter((i) => i.status === "queued");
  s.status = "running";
  void emit("session-updated", session(id));
  const step = (i: ItemDetail, status: ItemDetail["status"]) => {
    i.status = status;
    void emit("item-updated", summary(i));
    void emit("session-updated", session(id));
  };
  queue.forEach((i, n) => {
    setTimeout(() => step(i, "recognizing"), n * 2500);
    setTimeout(() => step(i, "grading"), n * 2500 + 1200);
    setTimeout(() => step(i, "done"), n * 2500 + 2400);
  });
  setTimeout(
    () => {
      s.status = "completed";
      void emit("session-updated", session(id));
    },
    queue.length * 2500 + 200,
  );
}

const remote = {
  id: "7c0e",
  name: "Binder #3 — vintage Pokémon",
  status: "closed",
  platform: "other",
  started: "2026-10-14T16:20:00Z",
  identification_count: 18,
  total_price: 19100,
  client: { name: "cardloader" },
};

const lfm = {
  maker: "Liquid AI",
  licenseName: "LFM Open License v1.0",
  licenseUrl: "https://www.liquid.ai/lfm-license",
  commercialLimit: true,
  writesTitles: false,
  downloaded: 0,
  state: "missing" as const,
  error: null,
  supported: true,
};
const qwen = {
  maker: "Alibaba's Qwen team",
  licenseName: "Apache License 2.0",
  licenseUrl: "https://www.apache.org/licenses/LICENSE-2.0",
  commercialLimit: false,
  writesTitles: true,
};
const gemma = { ...qwen, maker: "Google" };
// The default first, as `local::catalog::MODELS`.
const models: ModelStatus[] = [
  {
    ...lfm,
    id: "lfm2.5-vl-3b",
    name: "LFM2.5-VL 3B",
    tier: "Accurate",
    params: "3B",
    memoryMb: 2500,
    size: 2_257_565_056,
    description:
      "Liquid AI's largest LFM2.5 vision model (Q4_K_M): the most reliable names and numbers, and the slowest.",
    homepage: "https://huggingface.co/LiquidAI/LFM2.5-VL-3B-GGUF",
  },
  {
    ...lfm,
    id: "lfm2.5-vl-450m",
    name: "LFM2.5-VL 450M",
    tier: "Fast",
    params: "450M",
    memoryMb: 600,
    size: 332_128_736,
    description:
      "Liquid AI's smallest vision language model (Q4_K_M). Quick and light; reads names well, collector numbers less reliably.",
    homepage: "https://huggingface.co/LiquidAI/LFM2.5-VL-450M-GGUF",
  },
  {
    ...lfm,
    id: "lfm2.5-vl-1.6b",
    name: "LFM2.5-VL 1.6B",
    tier: "Balanced",
    params: "1.6B",
    memoryMb: 1500,
    size: 1_314_006_144,
    description: "The 1.6B model (Q4_K_M): reads names and numbers clearly better than 450M, about 2–3 times slower.",
    homepage: "https://huggingface.co/LiquidAI/LFM2.5-VL-1.6B-GGUF",
  },
  {
    ...lfm,
    ...qwen,
    id: "qwen3.5-4b",
    name: "Qwen3.5 4B",
    tier: "Accurate",
    params: "4B",
    memoryMb: 3900,
    size: 3_413_361_504,
    description:
      "Alibaba's Qwen3.5 4B (Q4_K_M), under the Apache 2.0 license, which allows commercial use. Reads the whole card at once, names exactly, and a sports card's number from its back. About 7 s per card on an Apple M4, 16 s with the back: best on a GPU.",
    homepage: "https://huggingface.co/unsloth/Qwen3.5-4B-GGUF",
  },
  {
    ...lfm,
    ...gemma,
    id: "gemma-4-e4b",
    name: "Gemma 4 E4B",
    tier: "Accurate",
    params: "E4B",
    memoryMb: 7100,
    size: 5_967_544_256,
    description:
      "Google's Gemma 4 E4B (Q4_K_M), under the Apache 2.0 license, which allows commercial use. Reads the whole card at once (and the back with it when the session reads both sides), names exactly; it leaves out a number too small to read rather than guess one. About 7 s per card on an Apple M4: best on a GPU.",
    homepage: "https://huggingface.co/unsloth/gemma-4-E4B-it-GGUF",
  },
  {
    ...lfm,
    ...qwen,
    id: "qwen3.5-9b",
    name: "Qwen3.5 9B",
    tier: "Large",
    params: "9B",
    memoryMb: 7200,
    size: 6_598_688_544,
    description:
      "Alibaba's Qwen3.5 9B (Q4_K_M), under the Apache 2.0 license. Like 4B, and reads more sports card numbers off the back. The slowest: about 14 s per card on an Apple M4, 22 s with the back. Wants a GPU with 8 GB of memory or more, or a Mac with 16 GB.",
    homepage: "https://huggingface.co/unsloth/Qwen3.5-9B-GGUF",
  },
  {
    ...lfm,
    ...gemma,
    id: "gemma-4-12b",
    name: "Gemma 4 12B",
    tier: "Large",
    params: "12B",
    memoryMb: 8600,
    size: 7_296_977_280,
    description:
      "Google's Gemma 4 12B (Q4_K_M), the largest model here, under the Apache 2.0 license. Reads the whole card at once, and the back with it when the session reads both sides. Wants a GPU with 10 GB of memory or more, or a Mac with 16 GB. Not measured on test cards yet: compare it with your own cards first.",
    homepage: "https://huggingface.co/unsloth/gemma-4-12b-it-GGUF",
  },
];
models[0] = { ...models[0], state: "ready", downloaded: models[0].size };
const modelById = (id: string) => models.find((m) => m.id === id)!;

/** A download at ~40 MB/s. */
function downloadDemo(model: ModelStatus) {
  model.state = "downloading";
  const timer = setInterval(() => {
    if (model.state !== "downloading") return clearInterval(timer);
    model.downloaded = Math.min(model.size, model.downloaded + 10_000_000);
    if (model.downloaded >= model.size) {
      model.state = "ready";
      clearInterval(timer);
    }
    void emit("model-updated", { ...model });
  }, 250);
}

/** Whether a file dialog was opened for a backup. */
function zipAsked(a: Record<string, unknown>): boolean {
  const filters = (a.options as { filters?: { extensions?: string[] }[] } | undefined)?.filters ?? [];
  return filters.some((f) => f.extensions?.includes("zip"));
}

function backupInfo(originals: boolean) {
  const cards = [...items.values()].flat();
  return {
    path: "/Users/demo/Documents/cardloader-backup.zip",
    createdAt: new Date().toISOString(),
    appVersion: "0.3.0",
    sessions: items.size,
    cards: cards.length,
    files: cards.length * 3,
    originals: originals ? cards.length : 0,
    bytes: cards.length * (originals ? 2_400_000 : 310_000),
  };
}

async function backupDemo(originals: boolean) {
  const info = backupInfo(originals);
  const total = info.files + info.originals + 3;
  for (let done = 20; done < total; done += 20) {
    void emit("backup-progress", { done, total });
    await new Promise((r) => setTimeout(r, 120));
  }
  void emit("backup-progress", { done: total, total });
  return info;
}

/** The update downloads; a browser has nothing to install it into, so it then fails. */
async function updateDemo(): Promise<never> {
  const total = 18_000_000;
  for (let downloaded = 0; downloaded <= total; downloaded += 1_500_000) {
    void emit("update-progress", { downloaded, total });
    await new Promise((r) => setTimeout(r, 150));
  }
  throw "update: the browser preview can't install updates";
}

/** The local model reads each identified card; a few disagree. */
async function compareDemo(sessionId: string, runId: string, modelId: string) {
  const big = modelId !== "lfm2.5-vl-450m";
  const list = (items.get(sessionId) ?? []).filter((i) => i.status === "done");
  const rows = [];
  for (const [n, i] of list.entries()) {
    await new Promise((r) => setTimeout(r, 150));
    const nameMatches = big || n % 5 !== 3;
    const numberMatches = big ? n % 7 !== 2 : n % 3 !== 1;
    const row = {
      itemId: i.id,
      seq: i.seq,
      ximilar: i.fullName,
      local: `${nameMatches ? i.name : i.name.split(" ")[0]} #${numberMatches ? i.cardNumber : "330"}`,
      nameMatches,
      numberMatches,
      seconds: (big ? 2.6 : 0.8) + (n % 4) * 0.1,
      error: null,
    };
    rows.push(row);
    void emit("compare-progress", { runId, done: rows.length, total: list.length, row });
  }
  return {
    model: modelId,
    cards: rows.length,
    names: rows.filter((r) => r.nameMatches).length,
    numbers: rows.filter((r) => r.numberMatches).length,
    withNumber: rows.length,
    secondsPerCard: big ? 2.75 : 0.95,
    cancelled: false,
    rows,
  };
}

/** What a title that is too long does without, what it needs most first (`ebay/title.rs`). */
const TITLE_IMPORTANCE: TitleField[] = [
  "serial",
  "printRun",
  "features",
  "series",
  "set",
  "setCode",
  "brand",
  "year",
  "game",
  "team",
];
const TITLE_KEPT: TitleField[] = ["name", "number", "grade"];
const TITLE_BUILTIN = {
  tcg: "{year} {game} {set} {name} #{number} {grade}",
  sport: "{year} {set} {name} {series} {features} {serial} #{number} {grade}",
  comics: "{name} #{number} {year} {set} {grade}",
};

/** The card's kind as listings type it (`listing::Kind::of`), roughly. */
function kindOf(i: ItemSummary): "tcg" | "sport" | "comics" {
  return i.idType === "sport" || i.idType === "comics" ? i.idType : i.subcategory === "Comics" ? "comics" : "tcg";
}

/** Roughly the Rust title: the first template for the card, fitted into `room` by leaving out what matters least. */
function composeTitle(i: ItemSummary, templates: TitleTemplate[], room = MAX_TITLE) {
  const kind = kindOf(i);
  const series = kind !== "comics" && i.series.toLowerCase() !== i.brand.toLowerCase() ? i.series : "";
  const run = i.serial.split("/");
  const text: Record<TitleField, string> = {
    year: kind === "comics" ? (i.year.match(/\d{4}/)?.[0] ?? i.year) : i.year,
    game: kind === "comics" ? "" : i.subcategory,
    brand: i.brand,
    set: i.setName,
    setCode: i.setCode,
    name: i.name,
    series,
    features: i.features,
    serial: i.serial,
    printRun: run.length > 1 && run.at(-1) ? (run.at(-1) === "1" ? "1/1" : `/${run.at(-1)}`) : i.serial,
    number: i.cardNumber.replace(/^#/, ""),
    team: i.team,
    grade: slabbed(i) ? `${i.slab!.company} ${i.slab!.grade}` : "",
  };
  const auto = /(^|\W)auto/i.test(i.features);
  const parallel = !!i.serial || (kind === "sport" && !!series);
  const only: Record<TitleTemplate["only"], boolean> = {
    any: true,
    graded: slabbed(i),
    autograph: auto,
    parallel,
    regular: !slabbed(i) && !auto && !parallel,
  };
  const words = (t: string) =>
    t
      .toLowerCase()
      .split(/[^\p{L}\p{N}]+/u)
      .filter(Boolean);
  const says: TitleField[] = ["game", "brand", "set", "series", "name", "team", "features"];
  /** The pattern's words for this card, and the parts that show. */
  const read = (pattern: string) => {
    const seen = new Set<TitleField>();
    const out = wordsOf(pattern).map((word) => {
      const pieces = piecesOf(word);
      const fields = pieces.flatMap((p) => ("field" in p && p.field ? [p.field] : []));
      const hidden = pieces.some((p) => "field" in p && (!p.field || !text[p.field] || seen.has(p.field)));
      fields.forEach((f) => seen.add(f));
      const shown = pieces.map((p) => ("text" in p ? p.text : p.field ? text[p.field] : "")).join("");
      return { text: shown, fields, hidden };
    });
    let parts = [...new Set(out.filter((w) => !w.hidden).flatMap((w) => w.fields))];
    if (parts.includes("serial")) parts = parts.filter((f) => f !== "printRun");
    const own = out.filter((w) => !w.fields.length).flatMap((w) => words(w.text));
    // A part another one already says ("Topps" in "Topps Chrome") isn't repeated; the least important goes first.
    for (const f of [...TITLE_IMPORTANCE].reverse()) {
      if (f === "set" || f === "serial" || f === "printRun" || !parts.includes(f)) continue;
      const mine = words(text[f]);
      const said =
        mine.every((w) => own.includes(w)) ||
        parts.some((o) => o !== f && says.includes(o) && mine.every((w) => words(text[o]).includes(w)));
      if (said && mine.length) parts = parts.filter((p) => p !== f);
    }
    return { words: out.map((w) => ({ ...w, hidden: w.hidden || w.fields.some((f) => !parts.includes(f)) })), parts };
  };
  const own = templates
    .filter((t) => (t.kind === "any" || t.kind === kind) && only[t.only])
    .map((t) => ({ t, title: read(patternOf(t)) }))
    .find(({ title }) => title.words.some((w) => w.fields.length && !w.hidden));
  const { words: shown, parts } = own?.title ?? read(TITLE_BUILTIN[kind]);
  const separator = (w: { text: string; fields: TitleField[] }) => !w.fields.length && !/[\p{L}\p{N}]/u.test(w.text);
  const inside = new Set(parts.filter((f) => TITLE_KEPT.includes(f)));
  const join = () => {
    const out: typeof shown = [];
    for (const w of shown) {
      if (w.hidden || !w.text || !w.fields.every((f) => inside.has(f))) continue;
      if (separator(w) && (!out.length || separator(out[out.length - 1]))) continue;
      out.push(w);
    }
    while (out.length && separator(out[out.length - 1])) out.pop();
    return out.map((w) => w.text).join(" ");
  };
  for (const f of TITLE_IMPORTANCE) {
    if (!parts.includes(f)) continue;
    inside.add(f);
    if ([...join()].length > room) inside.delete(f);
  }
  return {
    text: [...join()].slice(0, room).join(""),
    template: own?.t.name ?? "",
    leftOut: parts.filter((f) => !inside.has(f)),
  };
}

/** The templates of the card's session, led by the one it chose (`title::for_session`). */
function titlesOf(i: ItemSummary, templates: TitleTemplate[] = settings.titles): TitleTemplate[] {
  const chosen = sessions.find((s) => s.id === i.sessionId)?.options.titleTemplate;
  if (chosen === USUAL_TITLE) return [];
  const own = templates.filter((t) => chosen && t.id === chosen);
  return [...own.map((t) => ({ ...t, kind: "any" as const, only: "any" as const })), ...templates];
}

function ebayTitle(i: ItemDetail): string {
  return i.title || composeTitle(i, titlesOf(i)).text;
}

/** A change to many cards, as `ebay/title.rs` applies it: undefined = nothing changes, a string = why not. */
function bulkEdited(i: ItemSummary, edit: BulkEdit, templates: TitleTemplate[]): ItemSummary | string | undefined {
  if (i.status !== "done" || !i.name) return "the card isn't identified";
  const added = edit.text.trim().replace(/\s+/g, " ");
  if (!added && edit.place !== "replace") return "no text to add";
  const says = (text: string) => ` ${text.toLowerCase()} `.includes(` ${added.toLowerCase()} `);
  const joined = (text: string) =>
    (edit.place === "replace" ? added : edit.place === "start" ? `${added} ${text}` : `${text} ${added}`).trim();
  if (edit.field !== "title") {
    if (edit.place !== "replace" && says(i[edit.field])) return undefined;
    const value = joined(i[edit.field]);
    return value === i[edit.field] ? undefined : { ...i, [edit.field]: value };
  }
  let title: string;
  if (edit.place === "replace") title = added;
  else if (i.title) {
    if (says(i.title)) return undefined;
    title = joined(i.title);
  } else {
    if (says(composeTitle(i, templates).text)) return undefined;
    const made = composeTitle(i, templates, MAX_TITLE - [...added].length - 1);
    if (!made.text.includes(i.name)) return "the text leaves no room for the card's name, number and grade";
    title = joined(made.text);
  }
  const length = [...title].length;
  if (length > MAX_TITLE) return `the title would be ${length} characters long; a listing takes ${MAX_TITLE}`;
  return title === i.title ? undefined : { ...i, title };
}

function titlePreview(i: ItemSummary, edit: BulkEdit | undefined, templates: TitleTemplate[]): TitlePreview {
  const before = i.title || composeTitle(i, templates).text;
  const edited = edit ? bulkEdited(i, edit, templates) : undefined;
  const after = typeof edited === "object" ? edited : i;
  const made = composeTitle(after, templates);
  return {
    itemId: i.id || null,
    seq: i.seq,
    thumbPath: i.thumbPath,
    before,
    title: after.title || made.text,
    custom: !!after.title,
    automatic: made.text,
    template: made.template,
    leftOut: after.title ? [] : made.leftOut,
    changed: typeof edited === "object",
    problem: typeof edited === "string" ? edited : null,
  };
}

function previewTitles(query: { itemIds?: number[]; edit?: BulkEdit; templates?: TitleTemplate[] }): TitlePreview[] {
  const all = [...items.values()].flat();
  const cards = query.itemIds
    ? query.itemIds.flatMap((id) => all.filter((i) => i.id === id))
    : all.filter((i) => i.status === "done" && i.name).slice(0, 6);
  return cards.map((i) => titlePreview(i, query.edit, titlesOf(i, query.templates)));
}

function editItems(ids: number[], edit: BulkEdit) {
  const all = [...items.values()].flat();
  let [changed, skipped] = [0, 0];
  const sessions = new Set<string>();
  for (const item of ids.flatMap((id) => all.filter((i) => i.id === id))) {
    const edited = bulkEdited(item, edit, titlesOf(item));
    if (typeof edited === "string") skipped++;
    if (typeof edited !== "object") continue;
    // The series tells the card from another: a correction, as typing it is.
    Object.assign(item, edited, edit.field === "series" ? { edited: true, reviewed: true } : {}, { updatedAt: now() });
    changed++;
    sessions.add(item.sessionId);
    void emit("item-updated", summary(item));
  }
  for (const id of sessions) void emit("session-updated", session(id));
  return { changed, skipped };
}

/** The site cards are listed on (Settings › Selling). */
function sellingSite() {
  return EBAY_SITES.find((s) => s.id === settings.ebay.marketplace) ?? EBAY_SITES[0];
}

/** The item specifics a listing gets, in English (Rust writes them in the site's language). */
function specificsOf(i: ItemDetail): { name: string; value: string }[] {
  const year = /\d{4}/.exec(i.year)?.[0] ?? "";
  const pairs: [string, string][] = {
    tcg: [
      ["Game", i.subcategory],
      ["Card Name", i.name],
      ["Set", i.setName],
      ["Card Number", i.cardNumber],
      ["Year Manufactured", year],
    ] as [string, string][],
    sport: [
      ["Sport", i.subcategory],
      ["Player/Athlete", i.name],
      ["Set", i.setName],
      ["Card Number", i.cardNumber],
      ["Year Manufactured", year],
      ["Season", /^\d{4}-\d{2}$/.test(i.year) ? i.year : ""],
    ] as [string, string][],
    comics: [
      ["Series Title", i.name],
      ["Issue Number", i.cardNumber],
      ["Publisher", i.setName],
      ["Publication Year", year],
    ] as [string, string][],
  }[kindOf(i)];
  // What a card's listing says of the card itself (`listing::about_the_card`); a comic's says none of it.
  if (kindOf(i) !== "comics") {
    const plan = i.listingPlan ?? {};
    const named = (list: [string, string][], code?: string) => list.find(([c]) => c === code)?.[1] ?? "";
    const yesNo = (value: boolean | null | undefined) => (value == null ? "" : value ? "Yes" : "No");
    const signed = plan.autographed ?? (/(^|\s)auto/i.test(i.features) ? true : null);
    pairs.push(
      ["Manufacturer", i.brand],
      ["Language", named(EBAY_LANGUAGES, plan.language)],
      ["Country of Origin", named(EBAY_COUNTRIES, plan.country)],
      ["Autographed", yesNo(signed)],
      ["Vintage", yesNo(plan.vintage)],
    );
  }
  return pairs.filter(([, value]) => value).map(([name, value]) => ({ name, value }));
}

/** The price asked for the card's listing in `currency`: the one set for it, else its offer's, else its own. */
function askingPrice(i: ItemDetail, currency: string): number | null {
  const plan = i.listingPlan;
  // Pikachu has no Ximilar price here, so the dialog asks for one; a price in another currency isn't one there.
  const own = i.name === "Pikachu" || i.priceCurrency !== currency ? null : i.price;
  const asked = plan?.price != null && plan.currency === currency ? plan.price : null;
  return asked ?? (i.ebay?.currency === currency ? i.ebay.price : null) ?? own;
}

/** What eBay was sent of a listing, roughly as `listing::fingerprint` says it. */
const ebaySent = new Map<number, string>();
function listingPrint(i: ItemDetail): string {
  const currency = i.ebay?.currency ?? sellingSite().currency;
  const options = { ...i.listingPlan, price: undefined, currency: undefined };
  return JSON.stringify([ebayTitle(i), specificsOf(i), askingPrice(i, currency), options]);
}

function ebayPreview(i: ItemDetail): EbayPreview {
  // An offer stays on its site: a card with one is shown as it is there.
  const site = (i.ebay?.status && EBAY_SITES.find((s) => s.id === i.ebay!.marketplace)) || sellingSite();
  const { currency } = site;
  const price = askingPrice(i, currency);
  const onEbay = !!i.ebay?.status && ["draft", "scheduled", "listed"].includes(i.ebay.status);
  // A listing the demo starts with: eBay has it as it reads when it is first looked at (`baseline_listings`).
  if (onEbay && !ebaySent.has(i.id)) ebaySent.set(i.id, listingPrint(i));
  return {
    itemId: i.id,
    seq: i.seq,
    thumbPath: i.thumbPath,
    title: ebayTitle(i),
    customTitle: !!i.title,
    leftOut: i.title ? [] : composeTitle(i, titlesOf(i)).leftOut,
    category: { sport: "Sports Trading Card Singles", tcg: "CCG Individual Cards", comics: "Comics & Graphic Novels" }[
      kindOf(i)
    ],
    condition: slabbed(i) ? `Graded · ${i.slab!.company} ${i.slab!.grade}` : "Ungraded",
    specifics: specificsOf(i),
    price,
    site: site.id,
    currency,
    sku: skuOf(i),
    ebay: i.ebay,
    changed: onEbay && ebaySent.has(i.id) && ebaySent.get(i.id) !== listingPrint(i),
    ungraded: slabbed(i) ? null : (i.listingPlan?.condition ?? ""),
    problem: null,
  };
}

/** A listing's description as text, roughly as `listing::described_text` writes it: Cardloader's own, or the
 * seller's wording with the card's parts, lines that would say nothing left out. */
function describeListing(i: ItemDetail, wording: string): string {
  const comic = kindOf(i) === "comics";
  const facts: [string, string][] = comic
    ? [
        ["Publisher", i.setName],
        ["Issue", i.cardNumber],
        ["Cover date", i.year],
      ]
    : [
        ["Set", i.setName],
        ["Number", i.cardNumber],
        ["Year", i.year],
      ];
  if (slabbed(i)) {
    const cert = i.slab!.certificate ? `, certificate ${i.slab!.certificate}` : "";
    facts.push(["Graded", `${i.slab!.company} ${i.slab!.grade}${cert}`]);
  }
  const details = [
    ebayTitle(i),
    ...facts.filter(([, fact]) => fact).map(([label, fact]) => `• ${label}: ${fact}`),
    `The pictures show the ${comic ? "comic" : "card"} you will receive.`,
  ].join("\n");
  const parts: Record<string, string> = {
    title: ebayTitle(i),
    name: i.name,
    set: i.setName,
    setcode: i.setCode,
    number: i.cardNumber,
    year: i.year,
    game: i.subcategory,
    brand: i.brand,
    series: i.series,
    team: i.team,
    serial: i.serial,
    features: i.features,
    grade: slabbed(i) ? `${i.slab!.company} ${i.slab!.grade}` : "",
    certificate: i.slab?.certificate ?? "",
  };
  const paragraphs = wording
    .replace(/\{\{/g, "{")
    .replace(/\}\}/g, "}")
    .split(/\n\s*\n/)
    .map((paragraph) =>
      paragraph
        .split("\n")
        .flatMap((line) => {
          let named = 0;
          let said = 0;
          const text = line.replace(/\{([A-Za-z]+)\}/g, (whole, key: string) => {
            if (key.toLowerCase() === "details") return whole;
            named += 1;
            const part = parts[key.toLowerCase()] ?? "";
            if (part) said += 1;
            return part;
          });
          return named === 0 || said > 0 ? [text.replace(/\s+/g, " ").trim()] : [];
        })
        .filter(Boolean)
        .join("\n")
        .replace(/\s*\{details\}\s*/gi, `\n\n${details}\n\n`)
        .trim(),
    )
    .filter(Boolean);
  return paragraphs.length ? paragraphs.join("\n\n") : details;
}

/** The label (SKU) a card's listing has on eBay or would get, as `listing::sku_of` says it. */
function skuOf(i: ItemDetail): string {
  const onEbay = !!i.ebay?.status && ["draft", "scheduled", "listed"].includes(i.ebay.status);
  if (onEbay && i.ebaySku) return i.ebaySku;
  const own = i.listingPlan?.sku?.trim();
  if (own) return own;
  const alnum = (s: string) => s.replace(/[^A-Za-z0-9]/g, "");
  const site = (i.ebay?.status && i.ebay.marketplace) || sellingSite().id;
  const on = site === "EBAY_US" ? "" : `${site.replace(/^EBAY_/, "").toLowerCase()}-`;
  return `cl-${alnum(i.sessionId).slice(0, 8)}-${on}${alnum(i.eventId)}`.slice(0, 50);
}

/** eBay has the card's listing at `price`: that is the price asked now, and what it was sent is kept. */
function offered(i: ItemDetail, price: number, condition?: string | null) {
  const plan: ListingPlan = { ...i.listingPlan, price: undefined, currency: undefined };
  if (!slabbed(i)) plan.condition = (condition ?? plan.condition ?? "near_mint") as CardCondition;
  i.listingPlan = plan;
  // An offer keeps the label it was made under.
  i.ebaySku = skuOf(i);
  i.ebay = { ...i.ebay!, price };
  ebaySent.set(i.id, listingPrint(i));
}

/** The cards of `ids`, by session: an eBay job is a session's (`AppState::ebay_start_each`). */
function bySession(sessionId: string | null, ids: number[] | null): [string, ItemDetail[]][] {
  if (sessionId) {
    const cards = items.get(sessionId) ?? [];
    return [[sessionId, ids ? cards.filter((i) => ids.includes(i.id)) : cards]];
  }
  const found = new Map<string, ItemDetail[]>();
  for (const i of [...items.values()].flat().filter((i) => ids?.includes(i.id))) {
    found.set(i.sessionId, [...(found.get(i.sessionId) ?? []), i]);
  }
  return [...found];
}

/** An eBay job: one card every 300 ms, announced as the real one is. */
function ebayDemo(
  sessionId: string,
  action: EbayProgress["action"],
  cards: ItemDetail[],
  apply: (i: ItemDetail) => void,
) {
  const progress: EbayProgress = { sessionId, action, done: 0, total: cards.length, running: true };
  ebayJobs.set(sessionId, progress);
  void emit("ebay-progress", { ...progress });
  const timer = setInterval(() => {
    const card = cards[progress.done];
    if (card) {
      apply(card);
      card.updatedAt = now();
      void emit("item-updated", summary(card));
      progress.done += 1;
    }
    const finished = progress.done >= cards.length;
    if (finished) {
      clearInterval(timer);
      progress.running = false;
      ebayJobs.delete(sessionId);
    }
    void emit("ebay-progress", { ...progress });
    void emit("session-updated", session(sessionId));
  }, 300);
}

const ebayJobs = new Map<string, EbayProgress>();

/** What the Rust previews say for each format, roughly. */
function exportPreview(i: ItemDetail, format: string): EbayPreview {
  const p = ebayPreview(i);
  const kind = kindOf(i);
  const sport = kind === "sport";
  if (format === "tcgplayer") {
    return {
      ...p,
      ebay: null,
      title: `${i.name} #${i.cardNumber}`,
      customTitle: false,
      leftOut: [],
      category: `${i.subcategory} · ${i.setName}`,
      condition:
        i.condition && tcgplayerCondition(i.condition)
          ? `${tcgplayerCondition(i.condition!)} (from grading)`
          : "Ungraded",
      problem: sport
        ? "TCGplayer doesn't sell sports cards"
        : kind === "comics"
          ? "TCGplayer doesn't sell comics"
          : slabbed(i)
            ? "graded cards are sold as Listings with Photos on TCGplayer, one by one"
            : null,
    };
  }
  if (format === "shopify") {
    const category = { sport: "Sports Trading Cards", tcg: "Gaming Cards", comics: "Comic Books" }[kind];
    // `shopify::condition_name`: a condition Ximilar graded, in the words of the card's kind.
    const step = !slabbed(i) && i.condition ? tcgplayerCondition(i.condition) : null;
    const sport: Record<string, string> = {
      "Near Mint": "Near Mint or Better",
      "Lightly Played": "Excellent",
      "Moderately Played": "Very Good",
      "Heavily Played": "Poor",
    };
    const condition = step ? `${kind === "sport" ? sport[step] : step} (from grading)` : p.condition;
    return { ...p, ebay: null, category, condition };
  }
  if (kind === "comics") {
    return {
      ...p,
      ebay: null,
      category: null,
      condition: null,
      problem: "Whatnot's comics categories aren't known yet",
    };
  }
  const sub = sport ? `Sports Cards › ${i.subcategory} Singles` : `Trading Card Games › ${i.subcategory} Cards`;
  return { ...p, ebay: null, category: sub, price: p.price == null ? null : Math.ceil(p.price) };
}

/** Cards analysed per day over the last `days` days: scanning on most weekdays, rarely at weekends. */
function activity(days: number) {
  const out = [];
  const today = new Date();
  for (let i = days - 1; i >= 0; i--) {
    const d = new Date(today.getFullYear(), today.getMonth(), today.getDate() - i);
    const roll = (Math.sin(i * 12.9898) * 43758.5453) % 1;
    const weekend = d.getDay() === 0 || d.getDay() === 6;
    if (Math.abs(roll) < (weekend ? 0.8 : 0.35)) continue;
    const pad = (n: number) => String(n).padStart(2, "0");
    const cards = Math.round(Math.abs(roll) * 180) + 5;
    out.push({
      date: `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`,
      cards,
      calls: Math.round(cards * 2.3),
    });
  }
  return out;
}

/** The cards analysed per day, as `Db::activity` counts them: what a snapshot's Home shows. */
function activityOfCards(days: number) {
  const pad = (n: number) => String(n).padStart(2, "0");
  const day = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
  const from = new Date();
  from.setDate(from.getDate() - days + 1);
  const byDay = new Map<string, { date: string; cards: number; calls: number }>();
  for (const list of items.values())
    for (const i of list) {
      if (!i.analyzedAt || new Date(i.analyzedAt) < new Date(day(from))) continue;
      const date = day(new Date(i.analyzedAt));
      const d = byDay.get(date) ?? { date, cards: 0, calls: 0 };
      d.cards += 1;
      d.calls += i.calls;
      byDay.set(date, d);
    }
  return [...byDay.values()].sort((a, b) => a.date.localeCompare(b.date));
}

let snapshotMode = false;

/** Sessions and their cards as the app's commands return them (`snapshot_for_the_browser_ui`), with the user's home
 * folder written as /Users/demo in every path; `home` is the real one. */
export interface Snapshot {
  home: string;
  sessions: Session[];
  items: Record<string, ItemDetail[]>;
  /** Each folder session's images, and each CSV session's file as the dialog previews it. */
  folders?: Record<string, number>;
  csv?: Record<string, unknown>;
}

let snapshotSources: Pick<Snapshot, "folders" | "csv"> = {};

export function installDemo(snapshot?: Snapshot) {
  if (snapshot) {
    snapshotMode = true;
    snapshotSources = { folders: snapshot.folders, csv: snapshot.csv };
    sessions.push(...snapshot.sessions);
    for (const s of snapshot.sessions) items.set(s.id, snapshot.items[s.id] ?? []);
  } else {
    seed();
  }
  mockConvertFileSrc("macos");
  if (snapshot) {
    // The snapshot's pictures are files on this computer, which Vite serves (`server.fs.allow` in vite.config.ts).
    (
      window as unknown as { __TAURI_INTERNALS__: { convertFileSrc: (p: string) => string } }
    ).__TAURI_INTERNALS__.convertFileSrc = (path) =>
      `/@fs${encodeURI(path.replace(/^\/Users\/demo(?=\/)/, snapshot.home))}`;
  }
  mockIPC(
    (cmd, args) => {
      const a = (args ?? {}) as Record<string, never>;
      switch (cmd) {
        case "get_settings":
        case "set_token":
          return structuredClone(settings);
        case "save_settings": {
          const username = settings.ebay.username;
          Object.assign(settings, a.settings, { ebay: { ...(a.settings as unknown as SettingsView).ebay, username } });
          return structuredClone(settings);
        }
        case "set_ebay_cert":
          settings.ebayCertSet = !!String(a.certId ?? "").trim();
          return structuredClone(settings);
        case "ebay_connect":
        case "ebay_connect_with":
          return new Promise((resolve) =>
            setTimeout(() => {
              Object.assign(settings, { ebayConnected: true, ebay: { ...settings.ebay, username: "demo-seller" } });
              resolve(structuredClone(settings));
            }, 1500),
          );
        case "ebay_disconnect":
          Object.assign(settings, { ebayConnected: false, ebay: { ...settings.ebay, username: null } });
          return structuredClone(settings);
        case "ebay_setup":
        case "ebay_opt_in":
          return setupOn(a.marketplace);
        case "ebay_create_location": {
          const key = `cardloader-${ebaySetup.locations.length + 1}`;
          ebaySetup.locations.push({ id: key, name: `Cardloader (${a.postalCode} ${a.country})` });
          settings.ebay.locationKey = key;
          return setupOn(a.marketplace);
        }
        case "ebay_preview":
          return (items.get(a.sessionId) ?? []).filter((i) => i.status === "done").map(ebayPreview);
        case "ebay_preview_cards": {
          const all = [...items.values()].flat();
          return (a.itemIds as unknown as number[]).flatMap((id) => all.filter((i) => i.id === id)).map(ebayPreview);
        }
        case "ebay_jobs":
          return [...ebayJobs.values()];
        case "ebay_create_drafts": {
          const prices = new Map(
            (a.items as unknown as { itemId: number; price: number }[]).map((d) => [d.itemId, d.price]),
          );
          const site = sellingSite();
          const prepare = (sessionId: string, cards: ItemDetail[]) =>
            ebayDemo(sessionId, "drafts", cards, (i) => {
              if (i.ebayOfferId && i.ebay && i.ebay.marketplace !== site.id) {
                const on = EBAY_SITES.find((s) => s.id === i.ebay!.marketplace)?.site ?? i.ebay.marketplace;
                i.ebay = {
                  ...i.ebay,
                  error: `this card is on ${on}: remove it there first to list it on ${site.site}`,
                };
                return;
              }
              // Published already, live or waiting for its start: it stays so.
              const was = i.ebay?.status;
              const published = was === "listed" || was === "scheduled";
              i.ebay = {
                status: published ? was : "draft",
                price: prices.get(i.id)!,
                marketplace: site.id,
                currency: site.currency,
                listingId: i.ebay?.listingId ?? null,
                startsAt: was === "scheduled" ? (i.ebay?.startsAt ?? null) : null,
                error: null,
              };
              i.ebayOfferId = `offer-${i.id}`;
              offered(i, prices.get(i.id)!, a.condition as string | null);
            });
          for (const [sessionId, cards] of bySession(a.sessionId ?? null, [...prices.keys()]))
            prepare(sessionId, cards);
          return null;
        }
        case "ebay_publish": {
          const ids = a.itemIds as unknown as number[] | null;
          // With a start the listings wait for it, and the cards named that wait already are moved to it.
          const start = a.start ? new Date(a.start).toISOString() : null;
          for (const [sessionId, all] of bySession(a.sessionId ?? null, ids)) {
            const cards = all.filter(
              (i) => i.ebay?.status === "draft" || (!!start && !!ids && i.ebay?.status === "scheduled"),
            );
            ebayDemo(sessionId, "publish", cards, (i) => {
              // A listing changed since it was prepared is sent first.
              if (i.ebay?.status === "draft") offered(i, askingPrice(i, i.ebay.currency) ?? i.ebay.price ?? 0);
              i.ebay = {
                ...i.ebay!,
                status: start ? "scheduled" : "listed",
                listingId: `1105${i.id}`,
                startsAt: start,
                error: null,
              };
            });
          }
          return null;
        }
        case "plan_listings": {
          const all = [...items.values()].flat();
          let changed = 0;
          for (const edit of a.edits as unknown as ListingEdit[]) {
            const i = all.find((x) => x.id === edit.itemId);
            if (!i) continue;
            const was = JSON.stringify(i.listingPlan ?? {});
            const { price, acceptPercent, declinePercent, autographed, vintage } = edit;
            const plan: ListingPlan = { ...i.listingPlan, ...edit, itemId: undefined } as ListingPlan;
            // The edit's own price, shares and yes-or-nos are read below: 0 or "" clears one.
            Object.assign(plan, {
              price: i.listingPlan?.price,
              acceptPercent: i.listingPlan?.acceptPercent,
              declinePercent: i.listingPlan?.declinePercent,
              autographed: i.listingPlan?.autographed,
              vintage: i.listingPlan?.vintage,
            });
            const yesNo = (said: string) => (said ? said === "yes" : undefined);
            if (autographed !== undefined) plan.autographed = yesNo(autographed);
            if (vintage !== undefined) plan.vintage = yesNo(vintage);
            if (plan.language === "") plan.language = undefined;
            if (plan.country === "") plan.country = undefined;
            plan.sku = plan.sku?.trim() || undefined;
            plan.description = plan.description?.trim() || undefined;
            if (plan.sku && plan.sku !== i.listingPlan?.sku) {
              if (!/^[A-Za-z0-9._-]{1,50}$/.test(plan.sku) || /^cl-/i.test(plan.sku))
                throw "a custom label (SKU) is made of letters, digits, - _ and .";
              if (i.ebay?.status)
                throw "this card's listing is on eBay under its label: remove the listing to give it another";
              const taken = all.some(
                (x) => x.id !== i.id && x.listingPlan?.sku?.toLowerCase() === plan.sku!.toLowerCase(),
              );
              if (taken) throw `another card has the label ${plan.sku}`;
            }
            const currency = i.ebay?.status ? i.ebay.currency : sellingSite().currency;
            if (price !== undefined) {
              const own = price > 0 && !(i.ebay?.currency === currency && i.ebay.price === price);
              plan.price = own ? price : undefined;
              plan.currency = own ? currency : undefined;
            }
            if (acceptPercent !== undefined) plan.acceptPercent = acceptPercent || undefined;
            if (declinePercent !== undefined) plan.declinePercent = declinePercent || undefined;
            if (plan.acceptPercent && plan.declinePercent && plan.declinePercent >= plan.acceptPercent)
              throw "offers are declined under a lower price than they are accepted at";
            if (JSON.stringify(plan) === was) continue;
            i.listingPlan = plan;
            changed += 1;
            void emit("item-updated", summary(i));
          }
          return changed;
        }
        case "ebay_update": {
          for (const [sessionId, all] of bySession(a.sessionId ?? null, a.itemIds as unknown as number[])) {
            const cards = all.filter((i) => i.ebay?.status && ["draft", "scheduled", "listed"].includes(i.ebay.status));
            ebayDemo(sessionId, "update", cards, (i) =>
              offered(i, askingPrice(i, i.ebay!.currency) ?? i.ebay!.price ?? 0),
            );
          }
          return null;
        }
        case "ebay_refresh": {
          const s = sessions.find((x) => x.id === a.sessionId);
          if (s) s.ebayCheckedAt = now();
          const all = items.get(a.sessionId) ?? [];
          const listed = all.filter((i) => i.ebay?.status === "listed");
          const waiting = all.filter((i) => i.ebay?.status === "scheduled");
          // A forced check finds the first listing sold; a scheduled one whose start has come is live.
          ebayDemo(a.sessionId, "refresh", [...listed, ...waiting], (i) => {
            if (i.ebay?.status === "scheduled") {
              if (new Date(i.ebay.startsAt ?? 0).getTime() <= Date.now()) {
                i.ebay = { ...i.ebay, status: "listed", startsAt: null };
              }
              return;
            }
            if (a.force && i === listed[0]) {
              i.sold = { at: now(), price: i.ebay!.price, currency: i.ebay!.currency, via: "eBay", picked: false };
              i.ebay = { ...i.ebay!, status: "sold" };
            }
          });
          return null;
        }
        case "ebay_remove": {
          for (const [sessionId, cards] of bySession(a.sessionId ?? null, a.itemIds as unknown as number[])) {
            ebayDemo(sessionId, "remove", cards, (i) => {
              if (i.ebay?.status === "sold") {
                i.ebay = { ...i.ebay, error: "a sold card stays on eBay" };
                return;
              }
              // The price it was offered at stays the one asked for it.
              if (i.ebay?.price != null && i.listingPlan?.price == null)
                i.listingPlan = { ...i.listingPlan, price: i.ebay.price, currency: i.ebay.currency };
              ebaySent.delete(i.id);
              Object.assign(i, { ebay: null, ebayOfferId: null, ebayImages: [] });
            });
          }
          return null;
        }
        case "ebay_cancel":
        case "cancel_export":
          return null;
        case "plugin:dialog|save":
          return zipAsked(a) ? "/Users/demo/Documents/cardloader-backup.zip" : "/Users/demo/Cards/export.csv";
        // Only a backup is ever "picked": the folder pickers of other dialogs stay cancelled, as before.
        case "plugin:dialog|open":
          return zipAsked(a) ? "/Users/demo/Documents/cardloader-backup.zip" : null;
        case "export_backup":
          return backupDemo(!!a.originals);
        case "inspect_backup":
          return backupInfo(true);
        case "import_backup":
          return backupDemo(true);
        case "restart_app":
          // The demo's data is made again on every load, which is what a restore of the demo's backup gives.
          setTimeout(() => window.location.reload(), 600);
          return null;
        case "delete_all_data": {
          const cards = [...items.values()].flat();
          const onEbay = cards.filter((i) => ["draft", "scheduled", "listed"].includes(i.ebay?.status ?? "")).length;
          if (onEbay && !a.leaveListings)
            throw `${onEbay} card(s) have a listing on eBay: remove them from eBay first, or say that their listings stay there`;
          const deleted = { sessions: sessions.length, cards: cards.length, chats: demoChatCount() };
          demoChat(cmd, a, chatData);
          items.clear();
          for (const s of sessions.splice(0)) void emit("session-deleted", s.id);
          if (a.groups) {
            groups.collection = [];
            groups.location = [];
            for (const v of settings.cardViews) {
              if (v.collectionId) v.collectionId = null;
              if (v.locationId) v.locationId = null;
            }
          }
          return deleted;
        }
        case "list_chats":
        case "get_chat":
        case "send_chat":
        case "answer_chat":
        case "stop_chat":
        case "delete_chat":
        case "set_chat_mode":
          return demoChat(cmd, a, chatData);
        case "set_llm_key": {
          const service = a.service as unknown as LlmService;
          const kept = settings.llmKeys.filter((s) => s !== service);
          settings.llmKeys = String(a.key ?? "").trim() ? [...kept, service] : kept;
          return structuredClone(settings);
        }
        case "llm_models": {
          const service = a.service as unknown as LlmService;
          if (service !== "openrouter" && !settings.llmKeys.includes(service))
            throw `no ${LLM_NAMES[service]} API key — add it in Settings → LLM services`;
          return new Promise((resolve) => setTimeout(() => resolve(structuredClone(llmModels[service])), 500));
        }
        case "set_imgbb_key":
          settings.imgbbKeySet = !!String(a.key ?? "").trim();
          return structuredClone(settings);
        case "export_preview":
          return (items.get(a.sessionId) ?? [])
            .filter((i) => i.status === "done")
            .map((i) => exportPreview(i, String(a.format)));
        case "export_tcgplayer": {
          const chosen = a.items as unknown as { itemId: number }[];
          const list = (items.get(a.sessionId) ?? []).filter((i) => chosen.some((c) => c.itemId === i.id));
          const out = list.filter((i) => i.idType !== "sport" && !slabbed(i));
          return {
            rows: out.length,
            skipped: list.filter((i) => !out.includes(i)).map((i) => ({ seq: i.seq, reason: "graded or sports" })),
          };
        }
        case "export_shopify": {
          const chosen = a.items as unknown as { itemId: number }[];
          const o = a.options as unknown as { uploadImages: boolean; file: string; grouping: string };
          return new Promise((resolve) => {
            let done = 0;
            const timer = setInterval(
              () => {
                done += 1;
                void emit("export-progress", { sessionId: a.sessionId, done, total: chosen.length });
                if (done >= chosen.length) {
                  clearInterval(timer);
                  const products = o.grouping === "by_card" ? Math.ceil(chosen.length / 2) : chosen.length;
                  resolve({
                    products,
                    variants: chosen.length - (o.grouping === "by_card" ? 2 : 0),
                    skipped: [],
                    withoutImages: o.uploadImages || o.file === "inventory" ? 0 : products,
                    imageError: null,
                  });
                }
              },
              o.uploadImages && o.file === "products" ? 150 : 10,
            );
          });
        }
        case "export_whatnot": {
          const chosen = a.items as unknown as { itemId: number }[];
          const upload = (a.options as unknown as { uploadImages: boolean }).uploadImages;
          return new Promise((resolve) => {
            let done = 0;
            const timer = setInterval(
              () => {
                done += 1;
                void emit("export-progress", { sessionId: a.sessionId, done, total: chosen.length });
                if (done >= chosen.length) {
                  clearInterval(timer);
                  resolve({
                    rows: chosen.length,
                    skipped: [],
                    withoutImages: upload ? 0 : chosen.length,
                    imageError: null,
                  });
                }
              },
              upload ? 150 : 10,
            );
          });
        }
        case "ebay_job":
          return ebayJobs.get(a.sessionId) ?? null;
        case "ebay_listing_url": {
          const site = EBAY_SITES.find((s) => s.id === a.marketplace) ?? EBAY_SITES[0];
          return `https://www.${site.site}/itm/${a.listingId}`;
        }
        case "preview_description": {
          const all = [...items.values()].flat();
          const card = all.find((x) => x.id === a.itemId) ?? all.find((x) => x.status === "done" && x.name);
          if (!card) throw "no card to describe";
          const wording = String(a.wording ?? settings.ebay.description ?? "");
          const own = String(a.own ?? card.listingPlan?.description ?? "");
          const text = describeListing(card, own.trim() || wording.trim());
          // The markup eBay is sent: roughly a tag pair per line.
          return { text, length: text.length + 9 * text.split("\n").length, limit: 4000 };
        }
        case "dashboard_activity":
          return snapshotMode ? activityOfCards(a.days) : activity(a.days);
        case "mcp_status":
          return mcpStatus();
        case "claude_desktop_status":
          return claudeDesktop;
        case "add_to_claude_desktop":
          claudeDesktop.configured = true;
          return { ...claudeDesktop };
        case "regenerate_mcp_token":
          mcpToken = `cl_demo${crypto.randomUUID().replaceAll("-", "")}`;
          return mcpStatus();
        case "test_connection":
          return { ok: true, account: "demo@example.com", error: null, cardsCloud: true, cardsCloudError: null };
        case "list_sessions":
          return sessions.map((s) => session(s.id));
        case "get_session":
          return session(a.id);
        case "create_session": {
          const n = a.session as unknown as Session;
          const s: Session = {
            ...n,
            id: newSessionId(),
            status: "draft",
            error: null,
            createdAt: now(),
            startedAt: null,
            finishedAt: null,
            remoteSessionId: a.remoteSession ? String(a.remoteSession) : null,
            syncError: null,
            ebayError: null,
            ebayCheckedAt: null,
            counts: counts(""),
          };
          sessions.unshift(s);
          items.set(s.id, []);
          void emit("session-updated", session(s.id));
          return s;
        }
        case "rename_session":
        case "update_session": {
          const s = sessions.find((x) => x.id === a.id)!;
          Object.assign(
            s,
            { name: String(a.name).trim() },
            cmd === "update_session" ? { idMode: a.idMode, options: a.options } : {},
          );
          void emit("session-updated", session(s.id));
          return session(s.id);
        }
        case "delete_session": {
          const i = sessions.findIndex((x) => x.id === a.id);
          if (i >= 0) sessions.splice(i, 1);
          items.delete(a.id);
          void emit("session-deleted", a.id);
          return null;
        }
        case "preview_csv":
          return (
            snapshotSources.csv?.[String(a.path ?? "")] ?? {
              rows: 26,
              cards: 20,
              cardsWithImages: 12,
              images: 5,
              skipped: 1,
              missingImages: 0,
              columns: ["Image → front image", "Card Name → name", "Set → set", "No. → number", "Price → price"],
            }
          );
        case "import_csv": {
          const n = a.session as unknown as Session;
          const s: Session = {
            ...n,
            id: newSessionId(),
            status: "completed",
            error: null,
            createdAt: now(),
            startedAt: null,
            finishedAt: now(),
            remoteSessionId: null,
            syncError: null,
            ebayError: null,
            ebayCheckedAt: null,
            counts: counts(""),
          };
          sessions.unshift(s);
          items.set(
            s.id,
            Array.from({ length: 20 }, (_, i) => ({
              ...makeItem(s.id, i + 1),
              grading: null,
              recognition: null,
              calls: 0,
              synced: false,
            })),
          );
          return session(s.id);
        }
        case "list_models":
          return models.map((m) => ({ ...m }));
        case "local_devices":
          return {
            supported: true,
            devices: [
              {
                name: "CPU",
                description: "AMD Ryzen 7 7700X",
                kind: "cpu",
                backend: "CPU",
                memoryTotal: 32e9,
                memoryFree: 20e9,
              },
              {
                name: "Vulkan0",
                description: "NVIDIA GeForce RTX 4070",
                kind: "gpu",
                backend: "Vulkan",
                memoryTotal: 12_878_610_432,
                memoryFree: 11_200_000_000,
              },
              {
                name: "Vulkan1",
                description: "AMD Radeon Graphics",
                kind: "igpu",
                backend: "Vulkan",
                memoryTotal: 2_147_483_648,
                memoryFree: 1_900_000_000,
              },
            ],
            active: {
              model: "lfm2.5-vl-3b",
              runsOn: "NVIDIA GeForce RTX 4070",
              gpuLayers: 30,
              layers: 30,
              fallback: null,
            },
          };
        case "download_model":
          downloadDemo(modelById(a.id));
          return { ...modelById(a.id) };
        case "cancel_model_download": {
          const m = modelById(a.id);
          m.state = "missing";
          void emit("model-updated", { ...m });
          return null;
        }
        case "delete_model": {
          const m = modelById(a.id);
          Object.assign(m, { state: "missing", downloaded: 0 });
          void emit("model-updated", { ...m });
          return { ...m };
        }
        case "compare_local":
          return compareDemo(a.sessionId, a.runId, a.model ?? settings.localModel);
        case "cancel_compare":
          return null;
        case "session_folder":
          return "/Users/demo/Cards";
        case "crops_folder":
          return "/Users/demo/Cards/Cropped";
        case "find_ebay_listings": {
          const item = [...items.values()].flat().find((i) => i.id === a.itemId)!;
          Object.assign(
            item,
            withMarket(item, "", a.query ?? undefined, a.marketplace ?? settings.ebay.searchMarketplace),
          );
          void emit("item-updated", summary(item));
          return { ...item };
        }
        case "keep_ebay_listings": {
          const item = [...items.values()].flat().find((i) => i.id === a.itemId)!;
          if (!item.market) throw "search the card's listings first (find_ebay_listings)";
          const kept = a.listingIds as string[];
          const listings = item.market.listings.map((l) => ({ ...l, counted: kept.includes(l.id) }));
          const range = rangeOf(listings);
          item.market = { ...item.market, listings, note: "", range };
          item.marketRange = range;
          void emit("item-updated", summary(item));
          return { ...item };
        }
        case "export_csv":
          // As in Rust: the columns and the folder are the next export's.
          settings.csvColumns = a.columns;
          settings.csvHeaders = a.headers ?? {};
          settings.csvFolder = String(a.path).replace(/[\\/][^\\/]*$/, "") || null;
          return (items.get(a.id) ?? []).length;
        case "rename_remote_session":
          return { ...remote, name: a.name };
        case "delete_remote_session":
          return null;
        case "get_remote_session":
          return { session: { ...remote, id: a.id }, summary: null };
        case "run_session":
          // As in Rust: `source: false` analyses only the queued cards again, nothing new from the source.
          return a.source === false ? analyseQueued(a.id) : simulate(a.id);
        case "retry_items": {
          // As `db::requeue`: the chosen finished or failed cards (else every failed one) go back to the queue.
          const wanted = a.itemIds as number[] | null | undefined;
          const again = (items.get(a.id) ?? []).filter((i) =>
            wanted ? wanted.includes(i.id) && (i.status === "done" || i.status === "error") : i.status === "error",
          );
          for (const i of again) {
            Object.assign(i, { status: "queued", error: null });
            void emit("item-updated", summary(i));
          }
          void emit("session-updated", session(a.id));
          return again.length;
        }
        case "add_to_cards": {
          // The finished identified cards get a price, a grade or a crop, as a run of only those stages would give.
          const add = a.add as {
            prices?: string | null;
            grading?: string | null;
            gradeEngine?: string | null;
            llmService?: string | null;
            crops?: boolean;
          };
          const wanted = a.itemIds as number[] | null;
          const list = (items.get(a.id) ?? []).filter(
            (i) => i.idType && (i.status === "done" || i.status === "error") && (!wanted || wanted.includes(i.id)),
          );
          for (const i of list) {
            if (add.prices) i.price = i.price ?? 19.99;
            // eBay's listings stay on the card; where the local model or an agent chose among them, with its note.
            if (add.prices?.startsWith("ebay")) {
              const note =
                add.prices === "ebay_local"
                  ? "The local model (qwen3.5-4b) kept 7 of 9 listings as this card."
                  : add.prices === "ebay_agent"
                    ? "Left out a lot of 20 cards and a graded copy."
                    : "";
              Object.assign(i, withMarket(i, note));
              i.price = i.marketRange?.median ?? i.price;
            }
            if (add.grading && add.grading !== "off") i.grade = i.grade ?? 8.5;
            if (add.grading === "grade" && (add.gradeEngine === "agent" || add.gradeEngine === "llm"))
              Object.assign(i, {
                grade: 8.5,
                condition: "Near Mint",
                grading: agentGrading(
                  8.5,
                  "Sharp corners, a light print line on the front.",
                  add.gradeEngine === "llm" ? `llm/${add.llmService}` : "agent",
                ),
                ...(add.gradeEngine === "llm"
                  ? { inputTokens: (i.inputTokens ?? 0) + 5200, outputTokens: (i.outputTokens ?? 0) + 640 }
                  : {}),
              });
            if (add.crops && i.previewPath) {
              // As a card cut here is kept: the corners someone found, no picture of Ximilar's.
              i.crop = {
                endpoint: "crop",
                engine: "agent",
                response: {
                  records: [
                    {
                      _id: "front",
                      corners: [
                        [0.04, 0.03],
                        [0.96, 0.03],
                        [0.96, 0.97],
                        [0.04, 0.97],
                      ],
                      turned: false,
                    },
                  ],
                },
              };
              i.cropImages = [i.previewPath];
            }
            void emit("item-updated", summary(i));
          }
          void emit("session-updated", session(a.id));
          return list.length;
        }
        case "pause_session":
        case "stop_session": {
          const s = sessions.find((x) => x.id === a.id)!;
          s.status = cmd === "pause_session" ? "paused" : "stopped";
          void emit("session-updated", session(a.id));
          return null;
        }
        case "list_items":
          return (items.get(a.sessionId) ?? []).map(summary);
        case "select_match":
          return selectMatch(a.id, a.index);
        case "get_item":
          return [...items.values()].flat().find((i) => i.id === a.id);
        case "search_cards":
          return searchCards(a.query, a.limit ?? 1000, a.offset ?? 0);
        case "get_inventory":
          return inventory();
        case "group_items": {
          const kind = a.kind as GroupKind;
          const id = (a.group as number | null) ?? null;
          return changeCards(a.itemIds, (i) => {
            if ((i[idField(kind)] ?? null) === id) return false;
            setGroup(kind, i, id);
          });
        }
        case "create_group": {
          const group = groupNamed(a.kind, String(a.name))!;
          if (a.color) group.color = String(a.color);
          return inventory()[a.kind === "collection" ? "collections" : "locations"].find((g) => g.id === group.id);
        }
        case "edit_group": {
          const kind = a.kind as GroupKind;
          const group = groups[kind].find((g) => g.id === a.id)!;
          const name = String(a.name).trim();
          const other = groups[kind].find((g) => g.id !== group.id && g.name.toLowerCase() === name.toLowerCase());
          if (!other) {
            Object.assign(group, { name, color: a.color || undefined });
            // The names shown with the cards follow, as Rust reads them with each card.
            for (const i of [...items.values()].flat()) {
              if (i[idField(kind)] === group.id) setGroup(kind, i, group.id);
            }
            return group.id;
          }
          // As in Rust: the name of another one joins the two, and that one stays.
          moveGroup(kind, group.id, other.id);
          return other.id;
        }
        case "delete_group":
          return moveGroup(a.kind, a.id, null);
        case "save_card_columns":
          if (a.listings) settings.listingColumns = a.columns ?? null;
          else settings.cardColumns = a.columns ?? null;
          return a.columns ?? null;
        case "save_column_widths": {
          const tables = { ...settings.columnWidths };
          if (Object.keys(a.widths).length) tables[a.table] = a.widths;
          else delete tables[a.table];
          settings.columnWidths = tables;
          return a.widths;
        }
        case "sell_items": {
          const sale = a.sale as SaleInput;
          const at = sale.at ? (sale.at.length === 10 ? `${sale.at}T12:00:00.000Z` : sale.at) : now();
          const sold = changeCards(a.itemIds, (i) => {
            if (i.sold) return false;
            i.sold = {
              at,
              price: sale.price ?? i.price,
              currency: sale.price == null ? i.priceCurrency : sale.currency || "USD",
              via: sale.via.trim(),
              picked: !sale.toPick,
            };
          });
          return { sold, ending: 0, stillListed: 0 };
        }
        case "restock_items":
          return changeCards(a.itemIds, (i) => {
            if (!i.sold) return false;
            i.sold = null;
          });
        case "pick_items":
          return changeCards(a.itemIds, (i) => {
            if (!i.sold || i.sold.picked === a.picked) return false;
            i.sold = { ...i.sold, picked: a.picked };
          });
        case "save_card_views":
          settings.cardViews = (a.views as SavedView[]).map((v, n) => ({
            ...v,
            id: v.id || `view-${Date.now()}-${n}`,
          }));
          return structuredClone(settings.cardViews);
        case "print_page":
          window.print();
          return null;
        case "turn_item":
          return turnItem([...items.values()].flat().find((i) => i.id === a.id)!);
        case "turn_items": {
          // As in Rust: only cards found upside down turn.
          const list = [...items.values()].flat().filter((i) => (a.itemIds as number[]).includes(i.id));
          const upsideDown = list.filter((i) => rotationOf(i.recognition?.response)?.tag === "rotated_upside_down");
          upsideDown.forEach(turnItem);
          return { turned: upsideDown.length, skipped: list.length - upsideDown.length };
        }
        case "update_item":
          return updateItem(a.id, a.edit);
        case "preview_titles":
          return previewTitles(a.query);
        case "edit_items":
          return editItems(a.itemIds, a.edit);
        case "review_items":
          // As in Rust: the user accepting a card an agent accepted makes it theirs.
          return changeItems(
            a.sessionId,
            (a.itemIds as number[]).filter((id) => {
              const i = items.get(a.sessionId)?.find((x) => x.id === id);
              return i && (a.reviewed ? !i.reviewed || i.agentReviewed : i.reviewed);
            }),
            (i) => Object.assign(i, { reviewed: a.reviewed, agentReviewed: false, reviewNote: "" }),
          );
        case "delete_items": {
          const list = items.get(a.sessionId) ?? [];
          const ids = new Set<number>(a.itemIds);
          items.set(
            a.sessionId,
            list.filter((i) => !ids.has(i.id)),
          );
          void emit("session-updated", session(a.sessionId));
          return list.length - (items.get(a.sessionId) ?? []).length;
        }
        case "count_images": {
          // A snapshot's folder has the images of the sessions made from it.
          const known = snapshotSources.folders?.[String(a.path ?? "")];
          if (known !== undefined) return known;
          const made = sessions.find((s) => s.sourceRef === String(a.path ?? ""));
          if (!made) return 42;
          return (items.get(made.id) ?? []).reduce((n, i) => n + 1 + (i.backPath ? 1 : 0), 0);
        }
        case "app_info":
          return {
            version: "0.3.0",
            dataDir: "/Users/demo/Library/Application Support/com.ximilar.cardloader",
            dataBytes: 734_003_200,
          };
        case "check_update":
          return { version: "0.5.0", currentVersion: "0.3.0" };
        case "install_update":
          return updateDemo();
        case "scanner_support":
          return { backend: "sane", available: true, hint: null };
        case "scanner_driver_settings":
          return true;
        case "list_scanners":
          return [{ id: "fujitsu:fi-8170:1234", name: "FUJITSU fi-8170", backend: "sane" }];
        case "list_remote_sessions": {
          const q = String(a.search ?? "").toLowerCase();
          const results = [remote].filter((r) => r.name.toLowerCase().includes(q));
          return { count: results.length, next: null, previous: null, results };
        }
        case "list_remote_items":
          // The Cards Cloud session's cards aren't in the preview: an empty list, so its page still opens.
          return { count: 0, next: null, previous: null, results: [] };
        default:
          return null;
      }
    },
    { shouldMockEvents: true },
  );
}
