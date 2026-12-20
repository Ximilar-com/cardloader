// newSession: the new session / session settings dialog and its option lists

export default {
  title: {
    new: "New session",
    edit: "Session settings",
    duplicate: "Duplicate session",
  },
  copyName: "{name} (copy)",
  importing: "Importing…",
  import: "Import",
  create: "Create",
  importAndRun: "Import & run",
  importAndRunTitle: "Import, then analyse the images and upload as set below",
  createAndRun: "Create & run",
  needsToken: "Set your Ximilar API token in Settings before running a session.",
  needsModel: "Download a local model in Settings before running this session.",
  needsLlmKey: "Add your {service} API key in Settings before running this session.",
  editNote:
    "Changes apply to the cards analysed from now on. Cards already analysed keep their results; use <b>Duplicate</b> to analyse the same source again with other settings.",
  name: "Name",
  source: "Source",
  sources: {
    folder: "Analyse the images in a folder",
    watch_folder: "Analyse images as another app saves them",
    scanner: "Scan a stack of cards (e.g. fi-8170)",
    csv: "Import cards or image paths from a spreadsheet",
  },
  browse: "Browse",
  csv: {
    label: "CSV file",
    help: "One card per row. Rows with a card name (and set, number, price, grade…) are imported as identified cards; rows with only an image path are analysed. A cardloader CSV export imports back as it was.",
    reanalyze: "Analyse the images of the {count} identified rows again",
    summary: "<b>{rows}</b>: {cards} to import, {images} to analyse.",
    summarySkipped: "<b>{rows}</b>: {cards} to import, {images} to analyse, {skipped} empty skipped.",
    rows: { one: "{count} row", other: "{count} rows" },
    identifiedCards: { one: "{count} identified card", other: "{count} identified cards" },
    images: { one: "{count} image", other: "{count} images" },
    missingImages: { one: "{count} row points to missing images.", other: "{count} rows point to missing images." },
    columns: "Columns: {columns}",
  },
  folder: {
    label: "Folder",
    chooseWatch: "Choose the folder your scanning app saves images into.",
    choose: "Choose the folder with your card images.",
    noImages: "No images in this folder (JPEG, PNG, WebP, TIFF or BMP).",
    found: { one: "{count} image found", other: "{count} images found" },
    foundWatching: {
      one: "{count} image found — new images will be picked up while the session runs",
      other: "{count} images found — new images will be picked up while the session runs",
    },
  },
  cost: {
    local: "identified on this computer, no API calls",
    localGrade: "graded on this computer, no API calls",
    agentGrade: "graded by your AI agent, no API calls",
    none: "no API calls",
    calls: { one: "about {count} API call", other: "about {count} API calls" },
    callsCloud: { one: "about {count} API call for Cards Cloud", other: "about {count} API calls for Cards Cloud" },
    callsMagicAi: {
      one: "about {count} API call (Magic AI may add more)",
      other: "about {count} API calls (Magic AI may add more)",
    },
    agent: "identified by your AI agent, no API calls",
    llm: "no Ximilar API calls; {service} bills the tokens",
    callsLlm: {
      one: "about {count} Ximilar API call, plus {service}’s tokens",
      other: "about {count} Ximilar API calls, plus {service}’s tokens",
    },
  },
  scanner: {
    label: "Scanner",
    searching: "Searching…",
    noneFound: "No scanner found",
    resolution: "Resolution",
    dpiWhenNotGrading: "300 dpi when not grading.",
    sides: "Sides",
    duplex: "Front + back",
    frontOnly: "Front only",
    multifeed: "Multifeed detection",
    shared: "These are your Scanner settings: changing them here changes them for every scanner session.",
  },
  task: "Task",
  gradeWith: "Grade with",
  cropWith: "Crop with",
  crop: {
    also: "Also save cropped pictures",
    alsoHint: "Each card cut out of its image and straightened, as pictures in a folder. One more API call per card.",
    folder: "Save the crops to",
    choose: "Choose the folder the cropped cards are saved to.",
    hint: "Files named after the card's images; a name that is taken gets _2, _3…",
    level: "Even out the colours and sharpen",
    levelHint: "Off: the card as scanned, only cut out and straightened.",
    format: "File type",
    formats: {
      jpg: "Small, opens everywhere",
      png: "Lossless, larger files",
      webp: "As Ximilar sends it: the smallest",
      webpCut: "Lossless: sharp, larger files",
    },
  },
  identifyWith: "Identify with",
  model: "Model",
  noModel: "No model downloaded",
  notDownloaded: "not downloaded",
  localNote:
    "Runs on this computer: reads the name, collector number and year printed on each card, and estimates grades and condition. No prices or other candidates.",
  localBack: {
    label: "Use front and back for identification",
    hint: "Pairs each card’s front and back and shows the model both: sports cards print the card number, year and set on the back. On by default for sport cards. About twice as long per card.",
  },
  writeTitles: {
    label: "Generate optimized listing titles (80 characters at most)",
    agentHint:
      "Your AI agent also writes each card’s listing title, with what buyers search for: the parallel and its colour, an autograph, the serial number, RC. It is saved on the card, and eBay, Whatnot, Shopify and the CSV export use it.",
    localHint:
      "The model looks at each card once more and writes its listing title, with the parallel, an autograph, the serial number or RC if it sees them. It is saved on the card, and eBay, Whatnot, Shopify and the CSV export use it. About twice as long per card.",
    needsModel:
      "The small LFM models can’t: they make up serial numbers and grades. Choose a Qwen3.5 or Gemma 4 model above.",
    templateMakes:
      "The title template chosen below makes the titles exactly, from what your agent reads. Choose Default to have the agent write them.",
    llmHint:
      "{service} also writes each card’s listing title, with what buyers search for: the parallel and its colour, an autograph, the serial number, RC. It is saved on the card, and eBay, Whatnot, Shopify and the CSV export use it.",
    llmTemplateMakes:
      "The title template chosen below makes the titles exactly, from what {service} reads. Choose Default to have {service} write them.",
  },
  titleTemplate: {
    label: "Title template",
    default: "Default",
    defaultHint: "the first that fits each card",
    usual: "Usual title",
    usualHint: "no template",
    agentNote: "Your agent keeps this order and your own words, and adds what is missing.",
    localNote: "The model writes the titles itself. The template makes those it can’t write.",
    exactNote: "The template is followed exactly, with the details the model sees on the card.",
    llmNote: "{service} keeps this order and your own words, and adds what is missing.",
  },
  identifyAs: "Identify as",
  grading: "Grading",
  imagesPerCard: "Images per card",
  /** Under "Images per card": what the choice does, and what goes wrong when it doesn't fit the images. */
  pairingWarning: {
    single: {
      title: "Every image becomes its own card.",
      text: "If the images also include the cards’ backs, each back is analysed as another card, with its own API calls and price. Choose “Front + back pairs” then.",
    },
    frontBack: {
      title: "Every two images become one card.",
      text: "Fronts and backs are paired by name (card_front / card_back, card_F / card_B), otherwise two at a time in order: front, back, front, back. With fronts only, every second card would be taken for the back of the one before it and left out.",
    },
    odd: "This folder has an odd number of images ({count}): one card would be without its back, or the pairs are shifted. Check that no side is missing.",
  },
  conditionScale: "Condition scale",
  priceStats: "Price statistics",
  readSlabs: "Read graded slab labels",
  syncRemote: "Sync to Ximilar Cards Cloud",
  known: {
    title: "Faster and more accurate",
    intro:
      "Tell Ximilar what you already know about the cards, so it skips working it out. Check only what is true of every image: a wrong value makes matches worse.",
    skipDetection: "Skip detection",
    skipDetectionHint:
      "For images already cropped to the card: each image is sent as the card itself, so Ximilar doesn’t look for it in the picture.",
    skipDetectionSlab: "Slab labels are found by detection, so they may not be read.",
    everyCard: {
      tcg: "Every card is a trading card",
      sport: "Every card is a sports card",
      comics: "Every card is a comic",
      slab: "Every card is a graded slab",
    },
    cardType: "Card type",
    sendsCategory: "Sends Category “{category}”.",
    chooseTypeFirst: "Choose a type in “Identify as” first; Auto-detect leaves it to Ximilar.",
    frontSide: "Front side",
    frontSideHint: "The images show the front (backs sent with “front and the back” are marked as the back).",
    upright: "Upright",
    uprightHint: "No card is rotated or upside down. Otherwise Ximilar turns each card upright before identifying it.",
    game: "Game",
    alphabet: "Alphabet",
    gameNote:
      "The game narrows the search to its cards; the alphabet (e.g. Japanese for Japanese prints) keeps cards from matching another language’s version.",
    gameNoAlphabet:
      "With a game set, Ximilar no longer reads the alphabet and assumes Latin: choose it for prints in other scripts.",
    sport: "Sport",
    sportNote: "Narrows the search to that sport’s cards.",
  },
  subcategory: {
    anyGame: "Any game",
    anySport: "Any sport",
    readFromCard: "Ximilar reads it from the card",
  },
  alphabets: {
    detect: "Detect",
    latin: "Latin",
    latinHint: "English, European languages",
    japanese: "Japanese",
    chinese: "Chinese",
    korean: "Korean",
    russian: "Russian",
    thai: "Thai",
  },
  more: {
    label: "More options",
    summary: "— what you know about the cards, front and back, Magic AI, custom endpoint",
  },
  bothSides: {
    label: "Identify from the front and the back",
    csv: "Uses the back image column of the CSV.",
    paired:
      "Images named <code>card_F.jpg</code> and <code>card_B.jpg</code> (or front/back) are paired by name, otherwise consecutive images.",
    why: "The back goes to recognition with its front — this helps sports cards, whose backs carry the player, year and number.",
    frontOnly: "{type} identification reads the front only: their backs all look alike.",
    magicAi: "Magic AI for sports cards",
    magicAiHint:
      "When a sports card isn’t in Ximilar’s database, an AI model identifies it from its images instead. Extra API credits are used only when it runs.",
    magicAiSportOnly: "Applies to sports cards only.",
    autoNote:
      "Auto-detect identifies a card in one call; a sports card is then sent to Sports ID as well for these options (one more call).",
    customEndpoint: "Custom endpoint (optional)",
    customEndpointHint:
      "A recognition endpoint Ximilar set up for you. It gets the same request as the standard one (front and back when chosen above), and its answers are read as “{type}”.",
    customEndpointHintAuto:
      "A recognition endpoint Ximilar set up for you. It gets the same request as the standard one (front and back when chosen above), and its answers are read as the detected card type.",
  },
  options: {
    dpiIdentification: "identification",
    dpiGrading: "grading",
    tradingCards: "trading cards",
    sportsCards: "sports cards",
    apiOnly: "API only",
    multifeedOffHint: "recommended for cards",
    multifeedDefault: "Driver default",
    single: "One image per card",
    frontBack: "Front + back pairs",
  },
  openSettings: "Open Settings",
  remote: {
    label: "Continue a Cards Cloud session (optional)",
    placeholder: "Session ID or link",
    untitled: "Untitled",
    found: { one: "“{name}” · {count} card", other: "“{name}” · {count} cards" },
    paste: "Paste the session’s ID or its link from the Ximilar App.",
    added: "{found}. New cards are added to it.",
    addedSkips: "{found}. New cards are added to it; images it has already (matched by file name) are skipped.",
    lookingUp: "Looking it up…",
    hint: "Adds the cards to a session started earlier, e.g. on another computer.",
    hintSkips:
      "Adds the cards to a session started earlier, e.g. on another computer; images it has already (matched by file name) are skipped.",
  },
  needsAgents: "Turn on AI agents, with “Run and review”, in Settings so your agent can identify the cards.",
  agentNote:
    "Your AI agent reads each card from its pictures: ask it, e.g. in Claude, to identify the cards of this session in Cardloader.",
  agentInstructions: {
    label: "Instructions for the AI agent",
    hint: "Given to your agent with this session’s cards, after those in Settings › AI agents.",
    placeholder: "e.g. 2024 Topps Chrome: tell Wave, Lava and Shimmer refractors apart by their background.",
  },
  agentHint: "Claude or another agent connected over MCP",
  llm: {
    hint: "OpenAI, Claude or OpenRouter, with your API key",
    service: "Service",
    noKey: "no API key",
    fromSettings: "{model} (from Settings)",
    showModels: "Show the service’s models",
    note: "{service} gets each card’s pictures over its API, with your key, and reads the name, set, number and year. It bills you per token. No prices or other candidates.",
    backHint:
      "Pairs each card’s front and back and sends both: sports cards print the card number, year and set on the back. On by default for sport cards. More tokens per card.",
    gradeNote:
      "{service} rates each side of a card, and Cardloader works out the card’s grade. It is an estimate from pictures, not a grading company’s grade.",
    shared: "This session’s LLM tasks share one service and model.",
  },
  whatToDo: "What to do",
  tasks: {
    identify: "Identify",
    prices: "Prices",
    grade: "Grade",
    crop: "Crop",
  },
  taskHints: {
    identify: "Name, set and number",
    prices: "What each card sells for",
    grade: "A grade or the condition",
    crop: "Cut out and straightened",
  },
  needsIdentify: "Needs Identify",
  keepOne: "A session does at least one of these.",
  identifyLocked: "This session has cards: it keeps identifying them, or keeps not.",
  priceWith: "Price with",
  priceEngines: {
    ximilar: "Ximilar price statistics",
    ebay: "eBay listings",
    agent: "AI agent (MCP)",
    ebay_local: "eBay listings + local model",
    ebay_agent: "eBay listings + AI agent (MCP)",
  },
  priceHints: {
    ximilar: "Comes with Ximilar’s identification",
    ebay: "The median of the card’s active listings",
    agent: "Claude or another agent connected over MCP",
    ebay_local: "The local model keeps the listings that are the card",
    ebay_agent: "Your agent checks the listings and their pictures",
  },
  priceNotes: {
    ximilar: "Ximilar’s market prices come with each identification, at no extra cost.",
    ebay: "Once a card is identified, Cardloader searches its active fixed-price eBay listings with your eBay keyset and takes their median as its price. The listings stay on the card.",
    agent:
      "Your AI agent prices each card once it is identified: ask it, e.g. in Claude, to price the cards of this session in Cardloader.",
    ebay_local:
      "Once a card is identified, Cardloader searches its active fixed-price eBay listings with your eBay keyset. The local model reads their titles and keeps the ones that are this card (the same card, variant and grade; no lots), and their median becomes its price. The listings stay on the card, with the ones left out greyed.",
    ebay_agent:
      "Once a card is identified, Cardloader searches its active fixed-price eBay listings with your eBay keyset and hands them to your AI agent with their pictures and the card’s. The agent keeps the listings that are this card and their median becomes its price: ask it, e.g. in Claude, to price the cards of this session in Cardloader.",
  },
  needsEbay: "Add your eBay keyset in Settings so Cardloader can search eBay’s listings for prices.",
  needsAgentsPrices: "Turn on AI agents, with “Run and review”, in Settings so your agent can price the cards.",
  needsAgentsGrade: "Turn on AI agents, with “Run and review”, in Settings so your agent can grade the cards.",
  needsAgentsCrop: "Turn on AI agents, with “Run and review”, in Settings so your agent can crop the cards.",
  agentGradeNote:
    "Your AI agent rates each side of a card, and Cardloader works out the card’s grade: ask it, e.g. in Claude, to grade the cards of this session in Cardloader. It is an estimate from pictures, not a grading company’s grade.",
  gradeWhat: "What to grade",
  sameModel: "The same model identifies the cards.",
  cropNotes: {
    ximilar: "Ximilar cuts each card out of its scan and straightens it: one more API call per card.",
    local:
      "The model on this computer finds each card’s corners, and Cardloader cuts the card out and straightens it. No API calls; how well the cut fits depends on the model.",
    agent:
      "Your AI agent finds each card’s corners, and Cardloader cuts the card out and straightens it: ask it, e.g. in Claude, to crop the cards of this session in Cardloader.",
    llm: "{service} finds each card’s corners, and Cardloader cuts the card out and straightens it. How well the cut fits depends on the model.",
  },
  missing: {
    csv: "Choose the CSV file to import.",
    csvUnreadable: "The CSV file can’t be read.",
  },
};
