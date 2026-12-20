import { describe, expect, it } from "vitest";
import {
  byAgent,
  candidates,
  cropLabelOf,
  filterRows,
  matchOf,
  needsReview,
  rotationOf,
  representativePrice,
  sortRows,
  tier,
  type Row,
  viewFromItem,
} from "./cardview";
import type { ItemDetail } from "./api";

describe("candidates", () => {
  it("normalizes alternatives with their distances", () => {
    const [a, b] = candidates(
      [
        {
          name: "Ob Nixilis of the Black Oath",
          full_name: "Ob Nixilis of the Black Oath Commander Masters (CMM) #517",
          set: "Commander Masters",
          set_code: "CMM",
          card_number: "517",
          year: 2023,
          links: { "tcgplayer.com": "https://example.com/517" },
          price_stats: [{ stats_type: "graded", value: { median: 9 } }],
        },
        { full_name: "Port Town Commander Masters (CMM) #1019" },
      ],
      [0.2, 0.31, 0.45],
    );
    expect(a).toMatchObject({
      name: "Ob Nixilis of the Black Oath",
      detail: "Commander Masters (CMM) · #517 · 2023",
      distance: 0.31,
      confidence: "medium",
      price: 9,
      index: 0,
    });
    expect(b).toMatchObject({
      index: 1,
      name: "Port Town Commander Masters (CMM) #1019",
      detail: "",
      confidence: "low",
      price: null,
    });
  });

  it("handles missing data", () => {
    expect(candidates(null)).toEqual([]);
    expect(candidates([{ name: "X" }])[0]).toMatchObject({ distance: null, confidence: null });
    // Indexes stay those of the response, so a pick addresses the right candidate.
    expect(candidates([null, { name: "Y" }]).map((c) => c.index)).toEqual([1]);
  });
});

describe("pricing and tiers", () => {
  it("prefers the ungraded median", () => {
    expect(
      representativePrice([
        { stats_type: "graded", value: { median: 50 } },
        { stats_type: "ungraded", value: { median: 5 } },
      ]),
    ).toBe(5);
    expect(representativePrice([{ stats_type: "overall", median: 3 }])).toBe(3);
    expect(representativePrice([])).toBeNull();
  });

  it("matches the Rust tiers", () => {
    expect([tier(0.3), tier(0.4), tier(0.41), tier(null)]).toEqual(["high", "medium", "low", null]);
  });
});

describe("matchOf", () => {
  const side = (name: string, distance: number | null, extra: object = {}) => ({
    _objects: [{ name: "Card", _identification: { best_match: { name }, distances: [distance], ...extra } }],
  });

  it("takes the closer side when the back was sent too (like the Rust side)", () => {
    expect(matchOf({ records: [side("Front", 0.4), side("Back", 0.2)] }).ident?.best_match.name).toBe("Back");
    expect(matchOf({ records: [side("Front", 0), side("Back", 0)] }).ident?.best_match.name).toBe("Front");
    const noBackMatch = { _objects: [{ name: "Card", _identification: { best_match: null } }] };
    expect(matchOf({ records: [side("Front", 0.4), noBackMatch] }).ident?.best_match.name).toBe("Front");
  });

  it("keeps the side the user picked a candidate on, whatever its distance", () => {
    const picked = (name: string, distance: number | null) => side(name, distance, { _picked: true });
    const card = (...records: object[]) => matchOf({ records }).ident?.best_match.name;
    // The pick's distance is larger than the other side's best match: the pick still is the card.
    expect(card(side("Front", 0.2), picked("Back", 0.5))).toBe("Back");
    expect(card(picked("Front", 0.5), side("Back", 0.2))).toBe("Front");
    // A pick without a distance (the Rust side writes null) too.
    expect(card(side("Front", 0.1), picked("Back", null))).toBe("Back");
    // Only `true` marks a pick.
    expect(card(side("Front", 0.2), side("Back", 0.5, { _picked: false }))).toBe("Front");
    expect(card(picked("Front", 0.5))).toBe("Front");
  });
});

describe("review", () => {
  const row = (seq: number, extra: Partial<Row>): Row => ({
    key: String(seq),
    seq,
    name: "",
    fullName: "",
    setName: "",
    cardNumber: "",
    idType: "tcg",
    confidence: null,
    price: null,
    priceCurrency: "USD",
    grade: null,
    condition: null,
    ...extra,
  });

  it("asks to review every identified card until it is accepted", () => {
    const idType = "tcg";
    expect(needsReview({ status: "done", reviewed: false, idType })).toBe(true);
    expect(needsReview({ status: "grading", reviewed: false, idType })).toBe(true);
    expect(needsReview({ status: "done", reviewed: true, idType })).toBe(false);
    expect(needsReview({ status: "error", reviewed: false, idType })).toBe(false);
    expect(needsReview({ status: "queued", reviewed: false, idType })).toBe(false);
    // Graded or cropped without identifying: no match to review.
    expect(needsReview({ status: "done", reviewed: false, idType: null })).toBe(false);
  });

  it("sorts with missing values last and filters by chip and text", () => {
    const rows = [
      row(1, { name: "Mew", price: 5, confidence: "low", toReview: true }),
      row(2, { name: "Abra", price: null, confidence: "high", location: "Box 2" }),
      row(3, { name: "Zubat", price: 20, confidence: "medium", status: "error" }),
    ];
    expect(sortRows(rows, { key: "price", desc: true }).map((r) => r.seq)).toEqual([3, 1, 2]);
    expect(sortRows(rows, { key: "price", desc: false }).map((r) => r.seq)).toEqual([1, 3, 2]);
    expect(sortRows(rows, { key: "name", desc: false }).map((r) => r.seq)).toEqual([2, 1, 3]);
    expect(sortRows(rows, { key: "confidence", desc: false }).map((r) => r.seq)).toEqual([2, 3, 1]);
    expect(filterRows(rows, "review").map((r) => r.seq)).toEqual([1]);
    expect(filterRows(rows, "failed").map((r) => r.seq)).toEqual([3]);
    expect(filterRows(rows, "all", "box 2").map((r) => r.seq)).toEqual([2]);
  });

  it("tells what an AI agent reviewed from what the user did", () => {
    expect(byAgent({ reviewed: true, agentReviewed: true })).toBe(true);
    expect(byAgent({ reviewed: true, agentReviewed: false })).toBe(false);
    expect(byAgent({ reviewed: false, agentReviewed: true })).toBe(false);
    const rows = [row(1, { reviewed: true, byAgent: true }), row(2, { reviewed: true }), row(3, { toReview: true })];
    expect(filterRows(rows, "agent").map((r) => r.seq)).toEqual([1]);
  });
});

describe("rotationOf", () => {
  const response = (rotation: string) => ({
    records: [
      {
        _objects: [
          { name: "Card", bound_box: [0, 0, 10, 10], _tags: { Rotation: [{ name: rotation, prob: 0.99893 }] } },
        ],
      },
    ],
  });

  it("reports a turned card, not an upright one", () => {
    expect(rotationOf(response("rotated_upside_down"))).toEqual({
      label: "Upside down",
      tag: "rotated_upside_down",
      prob: 0.99893,
    });
    expect(rotationOf(response("rotated_left"))?.label).toBe("Turned left");
    expect(rotationOf(response("rotation_ok"))).toBeNull();
    expect(rotationOf({ records: [{ _objects: [{ name: "Card" }] }] })).toBeNull();
    expect(rotationOf(null)).toBeNull();
  });
});

describe("crops", () => {
  it("names each saved crop by the side it is of", () => {
    // Ximilar's: a side it found no card on has no picture, so the only crop saved is the back's.
    const ximilar = {
      endpoint: "crop_level",
      response: {
        records: [
          { _id: "front", _status: { code: 404, text: "No card detected" } },
          { _id: "back", _status: { code: 200 }, _img_url: "https://example.com/back.webp" },
        ],
      },
    };
    expect(cropLabelOf(ximilar, 0)).toBe("Cropped back");
    // Cut here at corners the local model or an agent found: the sides that have corners.
    const corners = [
      [0.1, 0.1],
      [0.9, 0.1],
      [0.9, 0.9],
      [0.1, 0.9],
    ];
    const cut = {
      endpoint: "crop",
      engine: "agent",
      response: {
        records: [
          { _id: "front", corners },
          { _id: "back", corners },
        ],
      },
    };
    expect([cropLabelOf(cut, 0), cropLabelOf(cut, 1)]).toEqual(["Cropped front", "Cropped back"]);
    const backOnly = {
      endpoint: "crop",
      response: {
        records: [
          { _id: "front", _status: { text: "no card" } },
          { _id: "back", corners },
        ],
      },
    };
    expect(cropLabelOf(backOnly, 0)).toBe("Cropped back");
    expect(cropLabelOf(null, 0)).toBe("Cropped front");
  });
});

describe("slab", () => {
  it("shows the label an agent read, which its answer doesn't have", () => {
    const item = (slab: ItemDetail["slab"], response: unknown) =>
      ({
        frontPath: "/cards/a.jpg",
        fullName: "Demo Player #1",
        status: "done",
        idType: "sport",
        gradingImages: [],
        cropImages: [],
        slab,
        recognition: { endpoint: "agent", response },
      }) as unknown as ItemDetail;
    const slab = { company: "PSA", grade: "10", certificate: "12345678" };
    expect(viewFromItem(item(slab, { name: "Demo Player" })).slab).toEqual({
      company: "PSA",
      grade: "10",
      certificate_number: "12345678",
    });
    expect(viewFromItem(item(null, { name: "Demo Player" })).slab).toBeNull();
  });
});

describe("cards an LLM service read", () => {
  const item = (more: object) =>
    ({
      frontPath: "/cards/a.jpg",
      fullName: "Demo Card #1",
      status: "done",
      idType: "tcg",
      confidence: "llm",
      gradingImages: [],
      cropImages: [],
      slab: null,
      ...more,
    }) as unknown as ItemDetail;

  it("names the service, its model and what it said, and counts the card's tokens", () => {
    const view = viewFromItem(
      item({
        recognition: {
          endpoint: "llm/openai",
          model: "gpt-test",
          certainty: "medium",
          note: "the number is worn",
          response: { name: "Demo Card" },
        },
        grading: { endpoint: "grade", engine: "llm/claude", note: "one soft corner", response: { records: [] } },
        inputTokens: 1200,
        outputTokens: 90,
      }),
    );
    expect(view.llm).toEqual({
      service: "OpenAI",
      model: "gpt-test",
      certainty: "medium",
      note: "the number is worn",
    });
    expect(view.agent).toBeUndefined();
    expect([view.gradingBy, view.gradingNote]).toEqual(["Claude", "one soft corner"]);
    expect(view.tokens).toEqual({ input: 1200, output: 90 });
  });

  it("goes by the id of a service it doesn't know, and says nothing of other cards", () => {
    const later = viewFromItem(item({ recognition: { endpoint: "llm/later", model: "m" } }));
    expect(later.llm?.service).toBe("later");
    const agent = viewFromItem(
      item({ recognition: { endpoint: "agent", note: "read" }, grading: { engine: "agent", note: "graded" } }),
    );
    expect([agent.llm, agent.gradingBy, agent.tokens]).toEqual([undefined, undefined, undefined]);
    expect(agent.gradingNote).toBe("graded");
  });
});
