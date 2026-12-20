# CLAUDE.md

Guidance for AI coding agents working on the Cardloader desktop app. All paths and commands below are
relative to the repository root. Product overview and user docs: [README.md](README.md).

**This is a public open-source repository.** Never commit API tokens, credentials, customer data, real card scans
that aren't yours to publish, personal file paths or internal URLs/hostnames. Test data and examples use made-up
values (`demo@example.com`, `/Users/demo/...`).

## Stack

- Tauri 2 desktop app: Rust backend in `src-tauri/` (crate `cardloader`, lib `cardloader_lib`), React 19 + TypeScript
  + Vite + Tailwind v4 frontend in `src/`.
- Cargo workspace (`Cargo.toml` here) with `src-tauri` and `crates/cardloader-twain` (Windows TWAIN sidecar, built
  32-bit). Rust toolchain is pinned in `rust-toolchain.toml`.
- npm (not pnpm/yarn). Node 22+.
- The default cargo feature `local-model` compiles llama.cpp (`llama-cpp-2`, pinned, with `mtmd` vision support):
  it needs cmake + clang. `--no-default-features` builds without it (local models then report "unsupported").
  `vulkan` (releases and CI on Windows/Linux; needs the Vulkan SDK, see `.github/actions/vulkan-sdk`) and `cuda`
  (source builds) add a GPU backend through `gpu-backends`: llama.cpp as shared libraries whose backends load at
  runtime. macOS always builds Metal in statically and never uses these features.

## Commands

```sh
just setup   # npm ci + cargo fetch
just dev     # run the app (tauri dev)
just lint    # eslint + prettier --check + tsc, cargo fmt --check, clippy -D warnings — must pass
just test    # vitest + cargo test --workspace — must pass
just fmt     # cargo fmt + prettier --write
just update-version 0.2.0   # release: bump, lint + test, commit, tag, push (--dry-run to preview)
npm run dev  # UI only, in a browser, with demo data (src/lib/demo.ts) — use it to check UI changes
VITE_DEMO_SNAPSHOT=<file> npm run dev  # the same with real sessions instead (db::tests::snapshot_for_the_browser_ui)
```

Single Rust test: `cargo test -p cardloader <name>`. A `Makefile` mirrors the Justfile targets. CI
(`.github/workflows/ci.yml`) runs lint + test on Linux, macOS and Windows.

## Architecture

```
src-tauri/src/
  lib.rs          setup (db, settings, runner) + the command list in generate_handler!
  commands.rs     every #[tauri::command] the UI calls
  runner.rs       session runner: source → ingest (thumbnails) → recognise → grade (async jobs) → events;
                  pick_match, CSV import; end-to-end tests against wiremock at the bottom
  sync.rs         mirroring a session to Ximilar Cards Cloud (batches, images, PATCHed match corrections)
  db.rs           SQLite (rusqlite, one Mutex<Connection>); migrations/NNN_*.sql applied by PRAGMA user_version
  model.rs        serde types shared with the UI (camelCase on the wire)
  settings.rs     settings.json + secrets (API token, eBay Cert ID and login, LLM services' keys) in the OS keychain
                  (keyring)
  imaging.rs      decode, EXIF orientation, thumbnails/previews, JPEG/base64 for upload
  crop.rs         a card cut out of its picture at four corners someone found (`Quad`, `cut`, `turned`), or a
                  part of it (`part`)
  export.rs       CSV export: `CsvColumn`s chosen, ordered and renamed (`Headers`) in the export dialog
                  (`CsvExportDialog.tsx`; `settings.csv_columns`/`csv_headers`/`csv_folder` remember the last choice,
                  `AppState::export_csv`); the list is
                  mirrored in `src/lib/csvColumns.ts`, which `the_dialogs_columns_are_these` checks
  backup.rs       everything in one zip and back (Settings › Backup): `export`, `inspect`, `stage` (reads a backup
                  into `<data>/restore`) and `finish` (puts it in place at the next start, before `Db::open`)
  update.rs       in-app updates from GitHub releases (tauri-plugin-updater: check, download + install, restart)
  source/         folder, watch folder (notify), csv_file.rs (import parser), scanner/{sane.rs, twain.rs}
  ximilar/        http.rs (client, retry, error classes), recognition.rs, grading.rs, cards_cloud.rs
  ebay/           selling on eBay with the user's keyset: mod.rs (OAuth: consent window, tokens, account setup),
                  client.rs (REST calls, errors[]), listing.rs (card → category, condition descriptors, title,
                  item specifics, description, SKU, inventory item + offer), title.rs (listing titles: the user's templates, fitting
                  into 80 characters, one text for many cards), sync.rs (jobs: drafts, publish, refresh, remove),
                  sites.rs (the 16 sites: currency, language, item specifics in that language), lists.rs (eBay's
                  card languages and countries of origin by ISO code, in each site's words)
  market/         files for other marketplaces: tcgplayer.rs (list of ungraded cards), whatnot.rs (bulk listing
                  CSV), shopify.rs (product CSV with condition variants, inventory CSV), imgbb.rs (public picture
                  hosting, `Hosting`); shares eBay's card typing and titles
  mcp/            MCP server for AI agents: mod.rs (axum on 127.0.0.1, bearer token, start/stop from Settings,
                  <config>/mcp.json), tools.rs (tools by permission group, compact JSON, card pictures), prompts.rs,
                  bridge.rs (`cardloader mcp`: stdio ↔ the running app's HTTP server), claude_desktop.rs (adds
                  that command to Claude Desktop's claude_desktop_config.json, keeping the rest; never rewrites a
                  file it can't parse)
  local/          on-device identification: catalog.rs (pinned model files + SHA-256, each model's `Profile`), download.rs
                  (resumable), llama.rs (llama.cpp engine, feature-gated: devices, GPU choice, fitting),
                  identify.rs (prompts, GBNF grammars, parsing), crop.rs (the corners question), compare.rs
                  (agreement with Ximilar), mod.rs
                  (LocalModels: status, downloads, the loaded model and the device it runs on)
  llm/            LLM services over their APIs with the user's key (OpenAI, Claude, OpenRouter): mod.rs (`LlmClient`:
                  requests, replies, tokens, errors, the services' models), schema.rs (the JSON an answer must be in,
                  fields in order), tasks.rs (what is asked to identify, grade and crop, and reading the answers),
                  talk.rs (`converse`: a conversation in which the model asks for tools, for the Chat page)
  chat/           the Chat page's assistant: mod.rs (`Chats`: conversations, the loop of requests and tool calls,
                  the user's yes before a change), tests.rs (scripted replies against wiremock)
src/
  lib/api.ts      TypeScript types + wrappers for every command and event
  lib/cardview.ts one Row/CardView shape for local items and Cards Cloud rows
  lib/llm.ts      the LLM services' models, asked once per service and filtered as one is typed
  lib/demo.ts     mockIPC answers for `npm run dev` outside Tauri
  lib/demoChat.ts a scripted assistant for the Chat page there
  lib/markdown.ts the assistant's Markdown as blocks (`components/Markdown` renders them): no HTML, no pictures,
                  links only to http(s) addresses
  lib/setup.ts    first-run setup answers ↔ the default settings they become (only the settings are stored): one
                  kind of collectible (TCG, sport, comics) is the default "Identify as", several are Auto
  i18n/           the app's languages: index.ts (`t`, `useT`, `rich`, plurals, `locale()`), languages.ts (codes,
                  native names, flags), en/<area>.ts (the English source) and one folder per language mirroring it
  pages/          DashboardPage (home: totals, needs attention, 7-day bars, activity heatmap, last sessions,
                  defaults), ChatPage (the assistant: a new conversation's input over the table of conversations,
                  or one conversation), SessionsPage (local + Cards Cloud tabs), SessionPage, RemoteSessionPage, CardsPage
                  (identified cards of all sessions: `search_cards`; its `CardsView` is also MarketplacesPage,
                  each card as its eBay listing), CollectionsPage ("Collections & Boxes":
                  two tables to make, name and delete collections, coloured, and locations), PickListPage (sold cards to pull, by location), SettingsPage
  components/     SetupWizard (shown while `setupDone` is false; rerun from Home or Settings), SessionTable
                  (virtualized), DetailPanel, NewSessionDialog, SessionActions, Menu, …
```

Events from Rust: `session-updated` (Session), `session-deleted` (id), `item-updated` (ItemSummary), `model-updated`
(ModelStatus, download progress), `compare-progress` and `ebay-progress` (EbayProgress), `update-progress` (UpdateProgress), `backup-progress`
(files done of total), `chat-updated` (a conversation as the list shows it, `ChatSummary`; the open conversation
is read again); pages patch their state from them.

## Rules for changes

- **A new or changed command touches four places:** the function in `commands.rs`, `generate_handler!` in `lib.rs`,
  the wrapper and types in `src/lib/api.ts`, and a mock in `src/lib/demo.ts`. Types are written by hand; keep
  Rust (`#[serde(rename_all = "camelCase")]`) and TypeScript in sync.
- **Schema changes** go in a new `src-tauri/migrations/NNN_name.sql` appended to `MIGRATIONS` in `db.rs`. Never edit a
  released migration. A column every row needs goes into `db::ITEM_SUMMARY` and is read by name (`col!("…")`,
  found when compiling), never by its place.
- **What a session's options mean** (`SessionOptions::grading_mode`, `uses_api`, `agent`, `crops`, `grade_engine`,
  `crop_engine`, `prices`, `stages` and their mirrors `gradingOf`, `usesApi`, `agentOf`, `cropsOf`, `gradeEngineOf`,
  `cropEngineOf`, `pricesOf`, `stagesOf` in `format.ts`) is checked on both sides against `src/lib/session-options.cases.json`: a changed rule
  changes the cases.
- **Pipeline changes** (runner, sync, sources, Ximilar clients) need a test; extend the wiremock end-to-end tests in
  `runner.rs` (`folder_session_end_to_end`, `csv_import_end_to_end`) rather than calling real APIs.
- **Operations with logic beyond one `Db`/`Runner` call** (create/delete/import a session, exports, eBay jobs,
  Cards Cloud) are `AppState` methods in `commands.rs`, so the Tauri command and the MCP tool do the same thing; keep
  the `#[tauri::command]` fns thin. A new capability agents should have is a tool in `mcp/tools.rs` (`specs()` +
  `call()`) in the right `Group`; extend `mcp::tests::agent_runs_and_reviews_a_folder`. The Chat page's assistant
  gets every such tool too (all but `AGENT_ONLY`), and the group decides whether the user is asked there: one that
  reaches outside Cardloader or can't be undone must be in a group that always asks (`chat::group_here` moves a
  tool whose agents' group doesn't fit).
- New Tauri plugin APIs need a permission in `src-tauri/capabilities/default.json`. A permission that only enables a
  command isn't enough where the plugin checks a scope: the opener refuses every URL and path without one
  (`opener:allow-default-urls`, and the `allow-open-path` scope: `$HOME`, the app's folders, external drives). Open
  links, files and folders through `src/lib/open.ts`, so a refusal shows as an error instead of a dead click.
- Match the surrounding style: Rust via `cargo fmt`, frontend via Prettier (`.prettierrc.json`, width 120). Comments
  explain why, not what. User-facing text is plain and short.
- **Colours pass WCAG AA in light and dark mode.** Text is never lighter than `text-faint` (`--faint` in
  `src/index.css`: slate-500 in light mode, slate-400 in dark, 4.5:1 or more); red, green and amber text takes
  `dark:text-*-400`, and green and amber use the `-700` shade in light mode. Icons use `text-icon` (`--color-icon` in
  `src/index.css`: 3:1 or more on every background the app uses) or a status colour, never a lighter grey
  (`text-slate-300`/`-400`). `text-accent` always comes with `dark:text-blue-400`: the accent blue is too dark on dark
  backgrounds. A chosen or ticked row (tinted with `bg-accent/*`) takes the `tinted` class, which darkens its faint
  text in light mode.
- **Text sizes:** body text 14px, `text-xs` 13px and `text-2xs` 12px (both set in `src/index.css`); nothing smaller
  and no `text-[Npx]` sizes.
- **UI text is translated** (en, ja, es, ko, fr, pt, de, it; `settings.language`). Never write English into
  components: add the key to `src/i18n/en/<area>.ts` and the same key to every other language's `<area>.ts`
  (`Messages<typeof en>` makes `tsc` fail on a missing one; `i18n.test.ts` checks placeholders and tags). Components
  call `const t = useT()`; never call `t` at module level (labels and options are functions, e.g.
  `idModeLabels()`), since the language is read at render. Whole sentences with `{placeholders}`, plurals as
  `{ one, other }` objects, links inside a sentence as `<link>…</link>` with `rich`. Stay English: Rust errors,
  export files and their values, marketplace condition names, MCP texts, card data, brand and game names. The OS
  notification is the backend's only translated text (`src-tauri/src/i18n.rs`).
- Use `components/Select` (icons, hints, badges; fixed-positioned so dialogs don't clip it), not a native `<select>`.
- **Tips** are `components/Tip`, all with one look (`BUBBLE`, which the dashboard's chart readouts use too). What
  explains itself on hover (a mark, a chip, an abbreviation, a count) is a `<Tip text={…}>` in place of a span with
  a native `title`; a native `title` stays for a button's name and for the whole of a text that is cut short. A
  field whose name doesn't say what it is or where its value comes from (the eBay keys) gets `InfoTip` beside its
  label: an (i) that shows its text on hover, focus or click. The bubble is rendered into `<body>`: a virtualized
  table's rows are positioned with a transform, which a fixed-positioned child would be laid out against.
- A Settings field is saved by the page's Save, secrets too (the eBay Cert ID is typed like the other keys and
  `save` stores it first; it once had a Save of its own under the keys, which read as theirs).
- ESLint runs `react-hooks` v7: no synchronous `setState` in effects (derive state, use keyed remounts, or set it in
  async callbacks).

## Domain notes and gotchas

- Recognition endpoints (`collectibles/v2/{tcg_id,sport_id,comics_id,slab_id}`) are synchronous; **Auto** is one
  `/analyze` call, read as the type its tags say (`route_from_tags`). `/analyze` takes neither `magic_ai` nor a back
  record, so only a sports card wanting those is then sent to sport_id too (two calls). The main card is the largest identified object that isn't a slab label — Rust
  (`recognition::ident_pointer`) and TS (`cardview::matchOf`) must choose the same way.
- **Front and back** (`both_sides`): the back preview is a second record (`_id: "back"`) in the same request, for
  sport_id and custom endpoints only (`Endpoint::reads_backs`). The card is the side whose best match is closest
  (front on a tie, `ident_pointer` / `matchOf`), except that a side the user picked a candidate on stays the card:
  `select_alternative` marks that identification `_picked`, since the pick's distance is larger and the other side
  would win again. A back with an error status doesn't fail the card. `magic_ai` is a
  sport_id root flag (≤ 2 records); a response with `magic_ai_used` counts one more call. A custom endpoint path
  replaces the standard path and is read as the session's type, so stored recognitions carry `id_type`
  (`Endpoint::of_raw`).
- **Event ids** of folder, watch-folder and CSV cards are `source::file_key(front)`, a hash of the front image's file
  name (scans keep random ids: every scanner session names them `scan_0001…`; a name already used in the session gets
  a random id). A session linked to Cards Cloud lists the remote rows' `event_id`s before a run and skips the files
  with those keys (`source::files_with_keys`), which is how `create_session(remoteSession)` continues a session.
- The API token lives in the OS keychain, except in macOS debug builds (`settings::USE_KEYCHAIN`): each rebuild is a
  new unsigned binary, so the keychain would ask for the password on every launch. They keep it in `settings.json`.
- **Skip detection** (`skip_detection`): each record carries `_objects: [{"name": "Card", "prob": 1.0, "bound_box":
  [0, 0, w, h]}]` sized to the image actually sent (the preview), as the Cardstream client sends pre-cropped cards; the
  endpoint then identifies that box instead of detecting one.
- **Known attributes** ("Faster and more accurate" in the dialog: `known_category`, `known_side`, `known_rotation`,
  `alphabet` for TCG, `subcategory` = game or sport as the taxonomy spells it, e.g. `Pokemon`, `YuGiOh!`; lists in
  `recognition::TCG_GAMES` / `SPORTS`, mirrored in `NewSessionDialog.tsx`) go on the record, as Ximilar's docs show, or on that card object when detection is skipped. The
  category is the session type's (`Endpoint::category_attrs`), never in Auto (`detects_type`). Unless the
  images are known to be upright, the request has root `"rotate": true`: without it the endpoints tag a turned card
  (`Rotation: rotated_upside_down`) but identify it as it lies.
- Confidence tiers on the best-match distance: ≤ 0.30 high, ≤ 0.40 medium, else low (duplicated in `cardview.ts`).
- Grading (`account/v2/request/`, type `card-grader`) is asynchronous: submit, poll status, fetch the result; result
  image URLs are temporary, so overlays are downloaded into the session folder.
- **Tasks** (`options.task`, `model::Task`): `identify` (everything above), or `grade` / `condition` / `crop`, which
  never identify: the runner sends the claimed card straight to the card-grader (`SessionOptions::grading_mode`,
  mirrored by `gradingOf` in `format.ts`: grade-only is `grade` or `centering`, condition-only `condition`; locally
  through `grade_locally`). Their items keep `id_type` NULL, which is what keeps them out of review (`TO_REVIEW`,
  `needsReview`) and the Cards page; they never sync to Cards Cloud, and the session page drops review, sell and
  turn actions for them. `settings.default_task` is where the setup wizard's first question lands. A session with
  cards can't change between identifying and not (`commands::keeps_its_kind`; the dialog disables those tasks).
- **Crops**: a crop-only session, or any other with `options.save_crops` (`SessionOptions::crops`, `cropsOf`), by
  `options.crop_engine` (`None` = Ximilar whatever `engine` is: older sessions, and a local session's crops were
  always Ximilar's). Ximilar's (`crop_level`, `grading::build_crop_request`: both sides as records with `level`) is
  the card's second async job, submitted after its identification/grading (`Runner::submit_crop`);
  `Runner::store_crop` downloads each side's WebP. Whoever cut it, `Runner::save_crops` writes `<file stem>.<ext>` into
  `options.crop_folder` in `options.crop_format` (`Cropped::file`: Ximilar's WebP as it came, else JPEG q95, PNG or lossless WebP; empty folder =
  `<session>/crops`, deleted with the session, so the dialog asks for a folder; `settings.default_crop_folder` and
  `default_crop_format` remember the last); a taken name gets `_2`, `_3`… but a card cropped again
  overwrites its own (`crop_path`). Paths are `items.crop_images` (apart from grading overlays; deleting a card
  leaves them). The crop folder may not be the folder read or watched (`valid_crop_folder`), and an agent's must be
  outside the app's folders (`tools::crop_folder`). The webview is served only the app's own folder
  (`assetProtocol.scope`), so `get_item` allows the folders of a card's crops (`commands::show_crops`); the folder
  picker allows a picked one too, but only until the app quits.
- **Crops cut here** (`crop_engine` local, llm or agent; `crate::crop`): someone else finds the card's four corners and
  Cardloader cuts, inside the card's pass (no job, no poller, no token: `crops_by_ximilar` is what `uses_api` and the
  poller ask). A `Quad` is the corners as fractions of the picture, clockwise from the corner that becomes the
  cut's top-left, so corners found on a preview cut the full scan (`Runner::cut_and_save` → `cut_side` →
  `crop::cut`: Heckbert's square-to-quad mapping, bilinear, sized by the shape's sides, capped at
  `GRADING_LONG_EDGE`). `Quad::new` refuses what would cut wrongly: counter-clockwise (mirrored), folded, tiny,
  outside the picture (2% over is the edge). **Turned cards**: "Turn upright" turns the preview but never a scan
  in the user's folder, and nothing records which was turned (`mark_upright`'s `found` is lost on the next
  recognition), so `crop::turned` compares small grey copies of scan and preview and the corners are turned to the
  scan (`Quad::turned`). The stored record is `{"endpoint": "crop"` (`CUT_ENDPOINT`)`, "engine": "agent" |
  "local/<id>" | "llm/<service>", note | answers + seconds, "response": {"records": [{"_id", "corners", "turned"} | {"_id",
  "_status": {"text"}}]}}`; `cardview::cropLabelOf` counts a side with `_img_url` or `corners` as saved.
  `crop_level` is Ximilar's only (the dialogs hide it). **Local** (`local::crop`, `LocalModels::crop`,
  `Runner::crop_locally`): one question per picture for its corners in thousandths of the picture (the frame is
  the prompt's, since Rust can't see how a model resizes or tiles), a GBNF of four `[n, n]` points named
  `top_left`… (not `corners`: `FakeVision` gives every question one JSON, and grading reads `corners`); the names
  aren't trusted, the points are ordered as the card lies (`Quad::in_picture_order`), so the cut isn't turned
  upright. Every model gets the same question and none is gated or measured (the user's decision). **Agent**
  (`AgentTask::Crop`, `Runner::crop_by_agent`): see the AI agent engine below. `SessionCounts.cropping` counts
  cards owing the crop stage (and, where the crop is the first stage, those being worked on): the session page's
  banner.
- **Each task by its own engine**: the New session dialog's "What to do" tiles (Identify, Prices, Grade, Crop:
  `tasksOf` / `withTasks` in `format.ts`) map onto `task`, `grading` and `save_crops` as before (Condition is a
  grading mode in the Grade tab; without Identify it is `task: condition`), and each chosen task gets a tab with its
  engine: `engine` identifies (Ximilar, local, LLM service, agent), `grade_engine` grades (the same four; `None` in older
  sessions = `engine`, but Ximilar where an agent identifies: agents didn't grade then, and the dialog and
  `create_session` still start there with Ximilar), `prices` (`Prices`: Ximilar's price statistics, which come only with
  Ximilar's identification, eBay listings, or an agent; `None` = `price_stats`), `crop_engine` crops (the same
  four; `None` = Ximilar). One `local_model` serves every local task, one `llm_service` and `llm_model` every LLM task. Run checks: `uses_local` needs the model downloaded, `uses_ebay` the eBay
  keyset. How many cards run at once is by engine, not by session (`Lanes`, see "A card's pass").
- **A card's pass** (`Runner::recognize_item`): the stages its session has (`SessionOptions::stages`: identify,
  price, grade, crop; `run_stage` picks what does each by the options), in the order of `SessionOptions::pass`:
  identification first (a price needs the card known; grading and crops don't, but it is what the user waits
  for), then by how long a stage may hold the card up (`wait`): what answers at once (Ximilar, a plain eBay
  search), then an LLM service (seconds), then the local model's work, then what waits for an AI agent. So a grade is never held up behind an
  agent's price. `stages()` stays the listed order (the shared cases, the UI); only the runner uses `pass()`, and
  `resume` / `add_to_cards` (`in_pass_order`) follow it. **Cards overlap** (`Lanes` in `runner.rs`): a card
  takes a place in the lane of what a stage needs only for that stage — `api` (Settings' parallel requests),
  `local` (1), `ebay` (`EBAY_AT_ONCE`), `llm` (`LLM_AT_ONCE`), none for an agent's wait — and the start the dispatcher gave it
  (`starts_at_once`: what the first stage's engine takes, `AGENT_BATCH` for an agent's) is given back when its
  first stage is done, at once for a card going on with a pass cut short. The next card is identified while this
  one is priced; identification runs ahead of slower stages without a bound, the cards parked between stages.
  A paused session starts nothing new, also not a card's next stage (`Lanes::take`). The price stage is
  `price_on_ebay` (`Runner::find_ebay_listings`, the same search the Tauri command and the MCP tool run; the median of
  the listings becomes `items.price` via `Db::save_price`, no listings = no price) or `price_by_agent`; a failed price
  is `JobKind::Price` ("price: …"), a row with no job id that is never polled. `prices: ebay_local` /
  `ebay_agent` (see "Listings that are the card") search the same way and have someone keep the card's own
  listings before the median is taken. The first stage failing is the card
  failing (`process`: offline pauses, a refused token stops the run). A later stage that can't pass fails only that
  part (`Db::fail_job`, "grading: …" / "crop: …") and ends the pass; one stopped, offline or refused for the token
  (`comes_back`) leaves the card in the queue owing that stage (`items.stage`), and the next run goes on there
  (`Stage::resume`: at the next stage left, if the options dropped that one since) without identifying it again.
  `Db::requeue` (retry, Analyse again) is a pass from the start.
- **Adding to finished cards** (`AppState::add_to_cards`, Tauri command and MCP tool `add_to_cards`; the dialog
  `AddToCards.tsx` from the session's ⋯ menu or the selection bar): prices (eBay or an agent; Ximilar's come only
  with its identification, so they're refused), grading or crops (each by Ximilar, local, an LLM service or an agent:
  `save_crops` with the crop engine, folder and file type given) for a session's identified, finished cards. The session takes the task on with that engine (its later cards get it too), `Db::add_stages` queues the
  cards owing the first stage with `items.only_stages` (migration 012) limiting the pass to those stages, and the
  queue is run (`analyse_queued`): no identification again, review and everything else kept. `Runner::can_run`
  (model, eBay keyset) and the token are checked before a card is touched.
- **Async jobs** (`item_jobs`, migration 010: one row per card and `JobKind`, grading or crop): `Db::set_job` when
  submitted (one call), gone when stored (`save_grading`, `save_crop`), kept with why when failed (`fail_job`, or a
  result with an error). The card's status and error follow from its jobs (`SETTLED`: `grading` while one is out,
  else `error` with what the failed ones say, else `done`), so a failed crop never hides a grading still to come.
  A result changes the status only of a card the dispatcher has let go (`settle`); one queued, just claimed or
  owing a stage is settled when its pass ends (`Db::finish_pass`). `Db::jobs` is what the poller asks about.
- Cards Cloud (`cards-cloud/v2`, formerly `cardstream/v2`) is shared with Ximilar's Cardstream live-stream app;
  a remote session's `client.name` / `platform` tells which app made it (Cardloader sends `client.name: "cardloader"`).
- Cards Cloud rows are keyed by `event_id`. Re-uploading a known row never changes its card fields, so a user's
  "Select" of another candidate is sent as `PATCH identification/{id}/` (`sync::push_picks`), tracked by
  `picks`/`picks_synced`.
- Items: `rev` counts result changes, `synced_rev` what Cards Cloud has. Imported CSV cards start at `rev = 1`.
- **Review**: every identified card (`done`/`grading`) is "to review" until `reviewed`, whatever its confidence
  (`db::TO_REVIEW` and `cardview::needsReview` must agree). Imported CSV cards start reviewed. Accepting, picking
  or editing the card's fields or price sets `reviewed` (an edit of only `notes` or `location` leaves the review as
  it was); a new recognition clears it. A typed edit of card fields or price bumps `picks` (so it is PATCHed like a pick) and sets
  `edited`; `notes` and `location` stay local (CSV only). Deleted cards' files go into `removed_files`, which
  `known_paths` includes, so running the folder again doesn't bring them back.
- **AI agents (MCP)**: the server runs inside the app, never in a second process: a second `Db::open` would pause
  running sessions (`recover_interrupted`). `McpServer::apply` starts/stops it on `save_settings` (`settings.mcp`);
  what agents may do (`allow_run`, `allow_delete`, `allow_market`, `allow_settings`; reading always; `allow_web`,
  off by default, is no tool group but what `next_cards_to_identify` / `next_cards_to_price` tell the agent with every
  batch, `webSearch` and its `next`: pictures and Cardloader's tools only, or the web too; nothing can enforce it) is read on each
  call; so are the user's own instructions for agents, `mcp.instructions` for every session and a session's
  `options.agent_instructions`, which every `next_cards_to_*` batch carries as `userInstructions` (`everySession`,
  `sessions` by id) with a `next` that puts them before Cardloader's guidance, and tools of a disabled group are left out of `tools/list` and refused. Requests need `Authorization: Bearer`
  with `Secret::McpToken`; hosts are loopback, browser origins only localhost. It answers stateless JSON (no MCP
  sessions). `cardloader mcp` (checked in `main.rs` before Tauri starts) reads `<config>/mcp.json` (port, pid) and
  the token, relays stdin lines concurrently, and opens the app only from a macOS bundle (`open`), since starting a
  second exe would share the database. A client keeps one bridge for days and asks for the tools once, so the
  bridge says when they change: `mcp.json` also carries `tools` (`tools_stamp`: version + allowed groups, rewritten
  by `McpServer::apply`), the bridge reads it every 2 s and sends `notifications/tools/list_changed` when the pid
  or the stamp isn't the one the client's list came from (`Bridge::tools_changed`; it adds `listChanged` to the
  `initialize` answer, since the stateless server can't notify). Claude Desktop had gone on offering an older
  app's 31 tools. A session is the argument `session`; `session_id` is still read (serde alias) but no longer
  advertised: through Claude Desktop's relay to the computer that one argument never arrived (its own tools have a
  `session_id` too; why it is dropped isn't known). `wait_for_session` long-polls ≤ 120 s. Agents' reviews go through
  `Reviewer::Agent { note }`: `items.agent_reviewed` + `review_note`; the user accepting such a card makes it theirs,
  an agent never takes over a user's accept (it can't unaccept one either; `Db::set_reviewed`), a new recognition
  clears both (`byAgent` in `cardview.ts`). What an agent names is checked where it is used: an export path must be a
  `.csv` outside the app's data and config folders and not a link (`tools::writable`), and an id put into a Cards
  Cloud path is one path segment (`cards_cloud::path_id`), or `..` would send the user's token to another endpoint.
- **Claude Desktop's configuration** (`mcp/claude_desktop.rs`): one folder on macOS and Linux; on Windows, where it
  is an MSIX package, `candidates` lists where its versions have kept it (`%LOCALAPPDATA%\Claude-Data\<package>`
  now, the package's `LocalCache\Roaming\Claude` before, `%APPDATA%\Claude` after the old installer, `Claude-3p`
  last: it exists empty on every install). Which one Claude reads can't be told from outside (its own "Edit
  Config" opens `%APPDATA%\Claude` regardless), so `targets` is the likeliest folder that exists plus every other
  that already has a configuration, and `add` writes them all. The places come from users' reports
  (anthropics/claude-code#26073), not from documentation.
- **AI agent engine** (`Engine::Agent`, `SessionOptions::agent()`: identify task only; prices, grading and crops are
  an agent's by `prices`, `grade_engine` and `crop_engine`): the
  worker that claimed a card registers a oneshot waiter (`Runner::agent_waits`, `identify_by_agent`) and waits; the
  MCP tools `next_cards_to_identify` (long-polls `Runner::agent_waiting`, returns the cards with their pictures,
  `pictures()` in `tools.rs`) and `identify_cards` (`Runner::answer_agent`) answer it. One card per call unless the
  agent asks for more (`max`), and a result's pictures are kept under `PICTURES_BUDGET` (750 kB of base64: Claude
  Desktop refuses a tool result over 1 MB, "Tool result is too large", which three cards' six 1024 px pictures
  passed): `tools::fit` leaves cards for the next call while each picture would get less than `PICTURE_MIN_SHARE`,
  then makes the pictures over their share again (`imaging::encode_within`: quality 85 → 75 → 65, then smaller,
  never under 512 px); the sizes said with the pictures are the ones sent. `get_card` fits its two the same way. Then it is
  `save_recognition` with confidence `agent` (`AGENT_CONFIDENCE`; raw `{"endpoint": "agent", certainty, note,
  response}`), and the session's other stages as after any identification. `unidentified` fails the card with the note.
  Stop cancels the waits (cards back to `queued`); up to `AGENT_BATCH` cards wait at once. `SessionOptions::uses_api`
  (mirrored by `usesApi` in `format.ts`) says whether a session needs the token: an agent or local session that only
  identifies doesn't. Prompt `identify_session` in `mcp/prompts.rs`. Pricing by an agent (`prices: agent`) is the
  same waiter with `AgentTask::Price` (a card waits for one thing at a time; `answer_agent` refuses an answer of the
  other kind): `next_cards_to_price` / `price_cards` (USD, a note kept in `items.price_note`, migration 011, cleared
  with `OTHER_CARD`; `unpriced` fails only the price), prompt `price_session`; `counts.pricing` is the session page's
  banner. Cropping by an agent (`crop_engine: agent`, `AgentTask::Crop`): `next_cards_to_crop` gives each picture
  with its size (`pictures()` returns the sizes; the server is stateless, so `crop_cards` gets the `size` its
  corners are in echoed back and `Quad::from_pixels` divides: any frame works, also a picture the client
  enlarged), `preview_crop` shows the cut from the preview and saves nothing, and `crop_cards` is checked in the
  tool (`Handler::crop_answer`: the quad, the size's shape against the picture's, a card with a back needs `back`
  or `no_back` with why), because an answer handed over ends the wait; `uncropped` fails the crop with the note.
  The corners start at the card's own top-left, so the cut is upright however the card lies. `turn_item` refuses a
  card waiting for its corners; prompt `crop_session`. Grading by an agent (`grade_engine: agent`,
  `AgentTask::Grade`, `Runner::grade_by_agent`): `next_cards_to_grade` says per card what is asked (`grading`; the
  scale's `conditions`) and once how to rate it (`gradingRules`), with pictures of 1536 px; `card_closeups` cuts
  boxes, given in those pictures' pixels with their `size` as for crops, out of the full scan (`runner::open_scan`,
  `crop::part`, enlarged by `imaging::enlarged_within`), since wear on a corner doesn't show at that size, and says
  how many `scanPixels` each had; `grade_cards` takes ratings **by side** and never a grade: `local::grade::judge`,
  which reads the local model's answers too, makes the card's from them (and an LLM service's), so the engines' grades mean the same.
  It is checked in the tool (`Handler::grade_answer`: every rating the mode asks for, 1 to 10 rounded to half
  points, a condition of the scale, `back` or `no_back` with why unless only centering is asked). Any picture of a card is
  graded (the user's decision, after an agent refused a digital render as no physical card): there is no "can't be
  judged" answer, `JUDGING_RULES` puts what the picture is in the note, and an answer without ratings is sent back;
  `no_card`, for a picture without one, fails only the grading. The stored record is
  `{"endpoint": <mode>, "engine": "agent", note, scale, response}` (`cardview.gradingNote` shows the note);
  prompt `grade_session`; `counts.grade_stage` (cards in their grade stage, not
  those waiting for Ximilar's result) is the session page's banner. **Several tasks for one agent**: a card goes
  from the agent's identification to its price to its grade to its crop, each a wait of its own, so the agent must
  move between the four loops. A tool with nothing of its own waiting says at once where cards do wait (`Handler::elsewhere`: "no
  card waits here now, but 1 card(s) wait for your price: call next_cards_to_price") instead of long-polling for
  cards that only come once those are answered, and every answer's `next` says the same (`after`). The session
  page's banners copy one prompt for all of the session's agent tasks (`agentTasksOf` in `format.ts` →
  `session.agentPrompt.identifyPrice`, …, each ending "keep going until no card waits for you"): asked only to
  identify, Claude stopped with the cards waiting for its prices.
- **Listing titles** (`ebay/title.rs`; eBay, Whatnot and Shopify share the title through `listing::plan(item,
  titles)`): `settings.titles` are the user's templates (`TitleTemplate`: a `pattern` of `{part}`s and the user's
  own words, `{name} {year} {set} Auto {printRun} #{number}`, for a `kind` of card (Any, Tcg, Sport, Comics) and
  `only` graded ones, autographs (Features with a word starting "auto"), parallels (a serial, or a sports card
  whose series isn't only its brand: `title::parallel`) or regular cards (none of those)), top-level because
  `settings.ebay` belongs to the connection. The pattern is the template; `fields` (its known parts, in order) is
  still written for older versions, and a template without a pattern is its `fields` (`title::pattern`, `Number` as
  `#{number}`). Placeholders are `TitleField`'s serde names (`TitleField::key`), `{{x}}` reads as `{x}`; the editor
  edits the same string as chips or as text (`src/lib/titlePattern.ts`, which `demo.ts` uses too). `compose` works
  on the pattern's words (`Title`): a word with parts shows only while every part in it has text and is inside; one
  with an unknown part never does; a part used twice shows once; the user's own words always stay, a word of them
  without letters or digits (`|`, `-`) goes at the ends and next to another; `{printRun}` (`/99`, `1/1` stays) goes
  when `{serial}` is in. The first template that is for a card and has a part to show makes its title, else the
  built-in pattern of its `Kind` (`TCG`, `SPORT` with series, features and serial, `COMIC`). `compose` never cuts a
  title that is too long: name, number, grade and the user's words stay, the rest is taken while it fits by
  `BY_IMPORTANCE`, rendered in the pattern's order (`clip_words` only when those alone pass `MAX_TITLE`); a part
  another part or the user's words say isn't repeated (`CAN_REPEAT`, never the set or a number). A template's enums
  have `#[serde(other)] Unknown`: `SettingsStore::load` reads a file that doesn't parse as no settings at all, so a
  value of a newer version must parse. **A card's own title** is `items.title` (migration 014, NULL = automatic; `Listing::custom`), written by
  the edit form, `edit_card` or a bulk change, at most 80 characters, dropped with `OTHER_CARD` by a new
  recognition or a pick but kept by a typed field; Shopify's grouped product takes `Listing::automatic`.
  **Details**: `brand`, `team`, `serial`, `features` are `CardFields` (same migration) that `Db::save_edit`
  writes like notes: no review, `edited`, `picks` or eBay ranges change, and Cards Cloud gets none of them
  (`cards_cloud`'s eight fields stay). `recognition::parse` reads `company`, `team`, `serial_number`;
  `features` is only ever typed (the user decided against a guessed "Auto" in a title). `Db::fill_details` gave
  older cards theirs from the stored answer when the migration ran, best-effort. **One text for many cards**
  (`BulkEdit`, `title::apply`, `AppState::edit_items`, MCP `edit_cards`; `BulkEditDialog.tsx`): to a field, or to
  the start/end of the title, where an automatic title is composed again in the room the text leaves and becomes
  the card's own; a card that can't take it is skipped, one that says the text already is unchanged.
  `Runner::edit_items` saves all, then tells each session and sends corrections once. `AppState::preview_titles`
  (`preview_titles`) is every preview: a card's title in the panel, the dialog's before → after, and the Settings
  editor's unsaved templates on the newest cards (`title::samples` when there are none). `demo.ts` composes
  titles roughly the same way for the browser demo; nothing checks the two against each other.
- **A session's title template** (`options.title_template`: a template's id, `title::USUAL` for none of them, empty =
  the first that is for each card): `title::for_session` turns the user's list into the session's (the chosen one
  first and for every card, so one with nothing to say falls through to the rest; an unknown id changes nothing), and
  everything that titles a card reads it through `Runner::titles(session_id)`, or `AppState::titles_of` for cards
  of several sessions; never `settings.titles` directly. `titlesOf` in `demo.ts` does the same. The dialog shows the
  choice only when there are templates. **A chosen template is followed exactly** (`title_chosen` / `titleChosen`):
  an agent isn't asked for titles (`writes_titles` is false) and one it sends isn't used (`template_makes_title`
  says so), since the template makes them from the fields; the local model is still asked, for the details, and
  `written(…, exact)` composes the template from them without adding anything. An agent used to get the template
  with "add what it leaves out", which filled a short one up to 80 characters. A chosen template deleted since
  makes default titles, but an agent isn't asked for any until the session's settings are saved again.
- **A slab an agent read**: `identify_cards` takes `slab` (company, grade, certificate), checked as eBay would read it
  (`listing::read_slab`; one that can't be read is refused, as it would keep the card from being listed) and stored
  in the slab columns like Ximilar's, so prices, titles and listings take the card as graded. The raw answer has
  none: `viewFromItem` shows the card's own.
- **LLM services** (`Engine::Llm`, `crate::llm`; the user's wish, for identification, grading and crops):
  `options.llm_service` (`LlmService`: openai, claude, openrouter) and `llm_model` ("" = `settings.llm`'s for that
  service, so a default changed in Settings goes for sessions that named none) do all of a session's LLM tasks;
  `uses_llm` / `usesLlm` says whether it has any. Keys are `Secret::LlmKey(service)`, set by `set_llm_key`, never in
  settings.json or what agents read; `SettingsView.llm_keys` only says which are there. **One client for three**:
  Claude's Messages API, and the Responses API for OpenAI and OpenRouter, both with the answer held to a JSON schema
  (`llm::Schema` keeps the fields in the order given, which a `serde_json::Value` would sort; every field is required,
  "" = can't tell). Claude's own SDK wasn't taken: it would be a second way of doing the same. A new model needs no
  code but for `FALLBACK_MODELS` (Claude models whose requests may name `fallbacks`: a request the model declines is
  answered by another, both billed and both counted) and `usable_models` (OpenAI's list doesn't say which models read
  pictures, so they are picked by name; Claude's and OpenRouter's do). How hard a model thinks is left to its own
  default. `failure_of` sorts refusals: no key, no credit, no such model stop the run (`Failure::Auth`), busy ones are
  asked again after `Retry-After` and then pause the session as offline does, the rest fails the card; an answer that
  takes over `TIMEOUT` isn't asked again, since both would be paid for. The key follows no redirects. **What is sent**:
  the previews (`llm_pictures`, `tasks::*_EDGE`), never the scans, with no file names; README › "LLM services" tells
  users what goes where, so a change to a question that sends something else changes that. A session's
  `agent_instructions` aren't sent: they are the agent's. **Reading answers** (`tasks::identified`, `graded`,
  `corners`): what can't be used is left out (a slab without a grade, a title too long), what is needed fails the card
  with the model's note. Grades are made of the ratings by `local::grade::judge` as for the other two, corners are
  pixels of the picture sent (`Quad::from_pixels`). Records: recognition `{"endpoint": "llm/<service>", model, usage,
  images, certainty, note, answer, response}` with confidence `llm` (`LLM_CONFIDENCE`) and `calls` 0; grading and crop
  `{"endpoint": <mode> | "crop", "engine": "llm/<service>", model, usage, answer, note, …}`. **Tokens**:
  `items.input_tokens` / `output_tokens` (migration 025, `Db::add_tokens`) add up every answer, also a useless one and
  one of an analysis since replaced, as the service bills them; `SessionCounts` sums them, and the session page and the
  card's panel show them (`Tokens` in `StatusChip.tsx`). Money isn't shown: prices differ by model and change.
  An LLM gives no prices; a session's come from eBay or an agent. In the UI: `LlmFields.tsx` (service and model, in the
  New session and Add dialogs), its `LlmModelInput` (any id may be typed; `lib/llm.ts` reads the service's list once,
  which is also Settings' "Test key"), and `Select`'s `useList`, the floating list both use. Keys typed in Settings wait
  in `useUnsavedSettings.llmKeys` for the page's Save, like its other secrets.
- **Chat** (`crate::chat`, `pages/ChatPage.tsx`; the user's wish: a page in the left bar to ask about and manage
  everything Cardloader keeps, with an LLM service first and a local model later). The assistant is a model of an
  LLM service (`llm/talk.rs`, `LlmClient::converse`) with the agents' tools called in-process
  (`mcp::tools::Handler::for_chat` + `Handler::run`): every tool but `AGENT_ONLY` (those of an agent that is a
  session's engine), whatever `settings.mcp` allows (`Handler::may`) and whether or not the MCP server runs. So a
  new MCP tool is the assistant's too. `Chats` is managed state beside `AppState` (`lib.rs`), its commands
  `list_chats`, `get_chat`, `send_chat`, `answer_chat`, `stop_chat`, `delete_chat`, `set_chat_mode`. **An answer
  is a loop** (`Chats::answer`, one background task per conversation, `Chats::live`): the stored conversation goes
  to the service, the calls of its reply are run in order, their results go back, until a reply has none or
  `MAX_STEPS` (30) requests were made ("go on" continues). **Asking first** (`asks_first`, read at each call):
  `Group::Read` runs at once; `Run` waits for the user's yes (`Chats::decide` → the call's oneshot) unless
  `settings.chat.mode` is `run`; `Delete`, `Market` and `Settings` always wait. `chat::group_here` moves three
  tools: `ebay_preview` and `ebay_status` only read, `mark_sold` is `Market` (it ends an eBay listing). The two
  modes are the user's ("ask before every change" and "run and review"); that the second is exactly the Run group
  is this code's reading. `set_chat_mode` is a command only: no tool changes the mode, and none restores a backup,
  deletes all data or reads a secret. The yes is what protects against instructions in card names, CSV rows and
  eBay titles, which the model reads (`INSTRUCTIONS` tells it they are data; nothing enforces that). **Stop**
  (the conversation's `CancellationToken`) gives up a request, a wait for the user's yes, a `Read` tool and
  `wait_for_session`; another tool that has begun is finished. Every call of a reply gets a result, also one never
  run (`not_run`: `STOPPED`, `DECLINED`, or a tool's error; `state_of` tells them apart for the page by those
  texts, so a changed text must still be known there), because the next request needs them all; `close_calls`
  does the same before the next message for an answer the app quit in. **Nothing is rewritten** (`chat_messages`,
  migration 026: `user` `{text, at}`, `model` `{raw, text, calls}`, `results` `{results}`, the one row that grows,
  while a reply's calls run, and `note` `{code, text}`, the app's own word, never sent): a reply goes back as it
  came (`raw`: Claude's thinking blocks and OpenAI's reasoning items are only good unchanged, and Claude's newer
  models refuse a history edited behind them), the instructions and the tool list are the ones the conversation
  began with (`chats.setup`; a tool removed since answers "no tool named …"), and a user's message carries its own
  time (`stamped`), so every request begins as the one before it did and the services' caches hold. A reply that
  can't be used (declined, cut off, empty) isn't kept: a note says why, and its tokens count (`chats.input_tokens`
  / `output_tokens`, every request's). There is no compaction: a conversation too long for its model is refused by
  the service and that is the note. A conversation keeps its service and model; `settings.chat.service` / `model`
  remember the last choice ("" = Settings › LLM services'). **What is sent** is more than a session's LLM tasks
  send (README › "Chat" tells users: names, prices, notes, paths, eBay data, a card's pictures through `get_card`;
  a tool that returns something else changes that), and results are stored with their pictures (base64 in
  `chat_messages.body`), so a conversation that looked at many cards is large in the database and in a backup. A
  tool's text over `RESULT_MAX` is cut for the model with a line saying so; the page gets `RESULT_SHOWN` of it and
  the number of pictures. **`talk.rs`**: Claude's Messages API (`tools`, `tool_use` / `tool_result` with the
  pictures inside, top-level `cache_control`, `fallbacks: "default"` for `FALLBACK_MODELS`, where only the text of
  what the declining model wrote before the `fallback` block goes back: `claude_echo`) and the Responses API
  (`function_call` / `function_call_output`; a result is text there, so a step's pictures follow as a user message;
  OpenAI gets `store: false` and, for a model that thinks, `include: ["reasoning.encrypted_content"]`, which
  `reasons` reads off the model's id and a 400 turns around once; OpenRouter gets `provider.require_parameters`).
  How hard a model thinks is its own default, and nothing is streamed: a step shows when its reply is whole.
  **The page**: `Start` (input, service, model, mode, the conversations table) and `Conversation` (`/chat/:id`).
  A step shows its tool's MCP title, which stays English like every MCP text, and its arguments and result on a
  click. The assistant's Markdown is parsed by `lib/markdown.ts` (no lookbehind: older WKWebViews) and rendered
  by `components/Markdown`: no HTML, no pictures, links only to `http(s)` addresses, opened through `open.ts` with
  the address as their `title`, since an answer may repeat what a listing's title planted. `demoChat.ts` scripts an
  assistant for the browser demo (keywords → a tool and an answer); nothing checks it against the real one.
  Deleting a conversation stops its answer; `delete_all_data` stops all and deletes them (`DeletedData.chats`),
  quitting stops all (`before_exit`), and conversations are in a backup as part of the database.
- **Titles written by who identifies** (`options.write_titles`; `SessionOptions::writes_titles` / `writesTitlesOf`:
  agent, LLM or local identification only): the title becomes the card's own (`items.title`, `Db::save_title` right
  after `save_recognition`, which clears it) without touching review, `edited` or `picks`. **Agent**: a card in
  `next_cards_to_identify` says `writeTitle`, the result's `listingTitles` has the rules (`TITLE_RULES`) and the
  card its `titleTemplates` (`title_templates`, all of the user's), and `identify_cards` takes `listing_title`, checked in the tool (missing or over `MAX_TITLE`
  is refused and the card keeps waiting, since an answer handed over ends the wait). A session that doesn't ask
  still takes one, so a user can ask for titles in the prompt. The copied prompt says so
  (`session.agentPrompt.withTitles`). **LLM service**: the same rules (`title::WRITING_RULES`, shared) in the
  question and `listing_title` in the answer; one over `MAX_TITLE` is dropped, as nobody can be asked again. **Local** (`local::title`, `LocalModels::write_title`): one more question
  with the pictures, inside the identification's place in the lane and before the card is saved; what it answered
  is `recognition.title`, a failure leaves the automatic title. The grammar asks for the details before the
  title and lets the title run to 120 characters, so one that is too long shows instead of being cut. `written`
  uses the title only if it has every word of the name, fits, and every serial and slab grade in it was read
  (`claims_what_was_read`; a year the fields don't have is only taken out, `without_unread_years`), and adds the number, serial and slab it left out; otherwise `compose` makes it from the
  fields and those details (which are never written to the card's fields). Only `whole_card` models are asked
  (`Profile::writes_titles`, mirrored to the UI as `ModelStatus.writesTitles`): measured with
  `real_model_writes_titles`, LFM 3B (30 cards) and 450M (15) made up serials, RC and even "Pure Gem 10". Qwen3.5
  4B and 9B (read by eye beside the automatic titles, about 25 cards) add brand, insert, RC, Auto and serials to
  sports titles and little to trading cards', name few parallels by colour, take over what the identification
  misread (year, set, number), and can still say RC of a card that isn't one.
- **Price currencies**: `items.price_currency` (migration 013; NULL = USD, every older price) read as
  `ItemSummary.price_currency`. Ximilar's, picks and edits keep/write USD; the eBay price stage writes the range's
  currency, an agent's `price_cards` its `currency`, a CSV its currency column (or €/£ in the price). Totals are by
  currency (`SessionCounts.values`, `CardSearch.values`, `Money`; `total_price`/`value` are the USD part); the UI
  formats with `price(value, currency)` / `amounts(values)`. What expects dollars (TCGplayer, Whatnot, Shopify, eBay
  US drafts, Cards Cloud, agents' default export prices) reads `ItemSummary::usd_price()`, so another currency is
  left for the user to set there. The CSV export has `price` and `currency` columns.
- **eBay prices** (`ebay/browse.rs`): the Browse API's `item_summary/search` with an application token
  (client credentials: the Settings keyset's App ID + Cert ID, or `EBAY_APP_ID` = base64 `client_id:secret`, which
  tests ignore unless `CARDLOADER_REAL_EBAY=1`, and never with a mock `api_base`). `search_for` builds the query and
  category from the card (TCG 183454, sports singles 261328, comics 63; condition 2750 graded / 4000 ungraded),
  fixed price unless asked for auctions. Searches go to one of 16 sites (`sites::SITES`, mirrored by
  `src/lib/ebaySites.ts`): a site the card panel or the MCP tool's `marketplace` names, else the session's
  `options.ebay_site` (New session's Prices tab, Add prices; the price stage), else `settings.ebay.search_marketplace`
  (Settings › Selling). `EbayClient::on` sets the marketplace header. Searches elsewhere than EBAY_US take
  the Taxonomy API's first suggestion for the query as their category (tree ids cached per site), though every
  site has the listing categories (see "Selling on other sites"), and a search the condition leaves empty is asked again without it. The card is typed as for listing it (`listing::Collectible::of`: its
  `id_type`, else its game or sport, which is what a slab has). `AppState::find_ebay_listings` /
  `keep_ebay_listings` (Tauri commands and MCP tools; the panel's ticks are the user's `keep`, which drops the
  agent's note) store `items.market` (all listings, `counted` flags, the agent's note) and `items.market_range`
  (`PriceRange`, read with every row for the session table's eBay column), migration 009. **No seller is kept**
  with a listing (`MarketListing`): the keyset is the user's, and eBay's Marketplace Account Deletion notices ask
  its owner to delete what the application holds about a user, so nothing here is stored by eBay user but the
  connected account's own username. Until 0.9.7 each listing had its seller's username, unread; migration 024
  (`db::forget_sellers`) took them out of the stored searches and wrote the file anew (`VACUUM`, then the WAL
  truncated: a changed row's old pages keep what they held). README › "What Cardloader keeps from eBay" is what
  users are told when they ask what their keyset stores: a change that keeps something else from eBay changes
  that list. Both columns are dropped when the card becomes another one (`db::OTHER_CARD`: a new recognition, a pick, typed card fields; typed fields leave
  listings someone's own query found, `browse::searched_from`, as an agent that found a card misread searches for
  what it sees and corrects the fields after, which had left a price with no listings in the panel). `real_ebay_search` is
  the opt-in check against eBay.
- **Listings that are the card** (`Prices::EbayLocal`, `EbayAgent`; the user's decisions: the median, raw cards
  from ungraded listings and slabs from their own grader and grade, ticks in the panel don't move the price). Both
  are `uses_ebay` (keyset), one `Stage::Price`, and end in `Runner::keep_ebay_listings` (`browse::keep`: `counted`
  flags, a note saying who chose) + `price_from` (the kept listings' median; none kept = the card keeps the price
  it had, not an error). **Local** (`prices_locally`, so `uses_local`: the model is asked for, one card at a
  time; `Runner::price_by_listings_locally`, `local::price`, `LocalModels::pick_listings`): `LOCAL_LISTINGS` (30)
  searched, `price::BATCH` (10) per question, **no picture** (`llama.rs` writes no marker for none), a GBNF of one
  `true`/`false` per listing under its number; the price is left out of the question on purpose (a filter that
  saw prices would choose the median). Titles are untrusted text in a prompt whose special tokens are parsed:
  `price::clean` strips `<`, `>`, `|` and control characters. An answer naming no listing fails the price.
  `real_model_picks_listings` (opt-in, needs only `CARDLOADER_MODELS`) prints a model's verdicts on twelve made-up
  listings: Qwen3.5 9B 12/12 twice, 4B 11/12 and 12/12, LFM 450M 7/12 and 9/12; no model is gated on it.
  **Agent** (`agent_picks_listings`, also `prices_by_agent`: waiter, banner; `Runner::price_by_agent`): the search
  runs before the card waits and again on every run (never a market the user's search or ticks changed), then
  `next_cards_to_price` hands the card over alone with `listings` and thumbnails (`thumbnails`: `LISTING_THUMBS`
  24, `THUMB_EDGE` 225, `THUMBS_BUDGET` 250 kB taken off `fit`'s budget, so the scans stay readable),
  `listing_pictures` gives up to 8 larger ones, and `price_cards` takes `listing_ids` (`AgentAnswer::Kept`;
  checked in the tool against the stored search, `known_listings`, since an answer handed over ends the wait). A
  plain `price` is refused there; a plain `agent` session takes either. Pictures come from `ebay::pictures::fetch`:
  https on `*.ebayimg.com` only, no redirects, 8 s, 3 MB (loopback too under `cfg!(test)`), the size asked by
  rewriting `s-l225` in the address (`sized`), else the address as stored.
- **Analysing again** (retry, "Analyse again"): `run_session(source: false)` → `Runner::analyse_queued` runs only
  the queued cards and never reads the source, so a scanner session doesn't start a scan. A card whose picture
  couldn't be read when it came in has no preview; its pass reads its files again first
  (`Runner::read_pictures_again`), so a retry works once the file is fixed.
- **Turn upright** (`turn_item`): for a card whose front `Rotation` tag is `rotated_upside_down`, new thumbnail
  and preview files (new names: the webview caches by path) from the preview turned 180°, the scan turned in place
  when it is cardloader's (under the session dir; never the user's folders), the tag rewritten to `rotation_ok`
  with `found` keeping Ximilar's value (`recognition::mark_upright`), and `hosted_images` and `ebay_images` cleared
  so exports and the next eBay draft job upload the upright picture. The back (preview and scan) turns with it, as a card fed upside down has both sides
  so, unless Ximilar read the back and tagged it upright (`recognition::back_rotation`). `turn_items` (ticked
  rows, the agents' `turn_cards_upright`) turns only the cards tagged upside down: rows don't carry the tag. Cards
  Cloud's image keeps the old picture, as does a live eBay listing until a draft job updates it.
- **Offline**: a card whose API call still fails after the retries with a network error, 429 or 5xx goes back to
  the queue (owing the stage that failed, see "A card's pass") and the session pauses with the reason in
  `sessions.error` (`Runner::pause_with`); Resume clears it.
  The dispatcher waits for cards in flight before a run ends, so a card put back is never stranded.
- **TWAIN driver settings**: `scanner_driver_settings` opens the driver's own dialog through the sidecar's
  `configure` (automatic crop, deskew, …) and keeps them in `<config>/twain/<device>.bin`; every scan replays
  them (`settings_path`) before Cardloader sets resolution, colour and page size.
- **Cards page** (`Db::search_cards(&CardQuery, limit, offset)`): identified cards of every session, newest first,
  1000 at a time ("Show more" asks for the next ones by `offset`; a call gives at most `CARDS_AT_ONCE`) with the
  totals of all matches; `copies` counts identified cards with the same name, set and number (case-insensitive).
  A `CardQuery` is the text, the filter, the stock (`db::stock`: `in_stock`, the page's start, `listed`,
  `unlisted`, `sold`, `to_pick`, anything else = all), a collection and a location by id (`None` = any, `NO_GROUP` = cards
  with none). `stock` is a plain string, not a `str_enum!`: queries are stored in settings (`settings.card_views`,
  `SavedView`, the page's Views menu; `save_card_views` replaces the list and gives ids), and a value of a newer
  version must parse. **The table's columns** are the user's choice there (`lib/cardColumns.ts`: `CARD_COLUMNS`,
  `USUAL_CARD_COLUMNS`; `settings.card_columns`, plain names for the same reason, `None` = the usual ones, kept by
  `save_card_columns`): `SessionTable` takes them as `columns`, and without that prop shows a session's own (the
  slab column by `showSlab`, the eBay range once a card has one). What has no column (session, collection,
  location) is said under the card's name. Export dialogs can set the chosen cards' prices from the market price
  (`PricedCards::adjustPrice`); nothing about pricing is stored. **Column widths** (a user's wish):
  `settings.column_widths` is a map per table (`cards`, `listings`, `session`; `RemoteSessionPage` keeps none)
  of column name → pixels, plain names again, kept by `save_column_widths` (one table's, clamped).
  `SessionTable` takes them as `widths` with `onResize`: a heading's right edge is a `Resizer` (drag, double
  click = the usual width, arrow keys), `gridOf` gives a dragged column its pixels and the others
  `minmax(min, flex)` (`tracksOf`), and the sum is the table's `minWidth`, under which it scrolls sideways
  instead of squeezing. So the heading and the rows are in one scroller: the heading is `sticky top-0` in it, and
  the virtualizer gets `scrollMargin` and `scrollPaddingStart` of `HEAD_HEIGHT` (rows sit at
  `start - HEAD_HEIGHT`), or following and the arrow keys would leave a row under the heading.
- **Inventory** (migrations 015 to 020; `components/Inventory.tsx`, `i18n/<lang>/inventory.ts`; the user chose locations,
  collections, sales, the pick list and the filters above, and left cost and profit out). **Collections and
  locations are rows a card refers to by id** (the user's decision, after renames by name had to rewrite every
  card): tables `collections` and `locations` (`id`, `name` unique without case, `color`; "boxes" in the UI's
  page, "location" on a card), `items.collection_id` / `location_id`, a session's `options.collection_id` /
  `location_id` and a saved view's `CardQuery`; `model::GroupKind` names the table, the column and the option for
  the code both share. Migration 020 made the rows from the names that 006 to 019 kept on the cards and dropped
  `items.location` and `items.collection`, so an older version can't read a migrated database. A card's
  `location` and `collection` are still in `ItemSummary`, as the names read with it (`item_columns` selects them
  by id), beside `location_id` and `collection_id`. A new name or colour is one row changed (`Db::edit_group`);
  the name of another one joins the two (cards and sessions go to that one, which keeps its colour) and deleting
  one (`delete_group`) leaves its cards with none, both in one transaction (`Db::transaction`), with the saved
  views following in `AppState::views_follow`. What knows only a name finds the row of that name or makes one
  (`db::group_id`, `Db::create_group`): a location typed in a card's edit form, a CSV's location column, an
  agent's tools (which stay by name: `AppState::group_named`, `Handler::group_called`), and the UI's dialogs
  where a name is typed (`groupNamed` / `groupByName` in `Inventory.tsx`: New session, "Set location…",
  "Collection…"). So a mistyped location stays a box, empty, until it is deleted. Commands: `create_group`,
  `edit_group`, `delete_group`, `group_items` (`None` = out of any), each with a `kind`. The colour is the
  badge's (`COLLECTION_COLORS` in `model.rs` and `Inventory.tsx`, NULL or one this version doesn't know = the
  plain one; one editor for both, `CollectionEditor`); a row of the table looks it up by id (`colorsOf`), and a
  location without a colour stays plain text there. A session gives both to its cards (the INSERTs read its
  options, `db::FROM_SESSION`, so every source and the CSV import get them; a CSV's own location column wins),
  and changing them later is for cards still to come. `Db::inventory` lists both with their cards in stock and
  what those are worth by currency (`CardGroup.values`), in shelf order (`db::natural_order`, "Box 2" before
  "Box 10"; `byShelf` in `format.ts` is the same order for the pick list). None of this touches review,
  `edited`, `picks` or Cards Cloud.
  **A sale** is `items.sold_at`, `sold_price`, `sold_currency`, `sold_via`, `picked_at` (`ItemSummary.sold`,
  `Sale`): `AppState::sell_items` (Tauri `sell_items`, MCP `mark_sold`) records it for cards not sold yet (no
  price given = each card's own price and currency; a date is RFC 3339 or `YYYY-MM-DD`), starts `Job::Remove` for
  those with an eBay draft or listing when eBay is connected, and otherwise counts them as `still_listed`.
  `set_ebay_status` records the sale itself when eBay says `sold` (via "eBay", the listing's price), and the
  migration did so for cards sold before. `restock` forgets the sale. A sold card is out of eBay previews and
  drafts (`sync::prepare` refuses it), marketplace export previews and agents' default export choice; session
  totals and CSV exports keep it (columns `collection`, `sold_at`, …). **The pick list** is sold cards with
  `picked_at` NULL (`stock: to_pick`; `to_pick: false` when marking sold means the card was handed over):
  `set_picked` ticks one off or back. UI words: cards are "pulled", since "picked" already means the user chose a
  match. Printing is `print_page` (`WebviewWindow::print`; the demo calls `window.print()`), with `print:` classes
  hiding the sidebar and letting the page run over sheets. Agents: `get_inventory` (read), `create_collection`, `create_location`,
  `edit_collection`, `edit_location`, `set_collection`, `set_location`, `mark_sold`, `mark_picked` (run),
  `delete_collection`, `delete_location` (delete), `search_cards` with `stock`, `collection`, `location`
  (names; an unknown one is an error), `offset`.
- **Backup** (`backup.rs`, `components/Backup.tsx`, commands `export_backup`, `inspect_backup`, `import_backup`,
  `restart_app`; `AppState::export_backup` / `import_backup` refuse while `Runner::busy`). A backup is a zip of
  `cardloader.db` (`Db::snapshot`: `VACUUM INTO`, so the WAL is in it), `settings.json`, `data/sessions/…` (every
  file under the data folder's `sessions/`, pictures stored and not deflated), optionally `originals/NNNNNN_<name>`
  (the cards' `front_path` / `back_path` outside the data folder that still exist; the manifest maps each old path
  to its entry) and `manifest.json`, written last, so a file cut short has none and is refused. Written as
  `<file>.part` and renamed; never into the data folder. **Secrets never leave**: the keychain isn't read, and
  `fallback_token` / `fallback_secrets` (the macOS debug build's token is there) are taken out of the exported
  settings; the restored settings get this computer's. **Restoring replaces everything, in two steps**, because
  the open database, the runner and the settings store can't be swapped under the app: `stage` checks the backup
  (`quick_check`, its tables, `user_version` ≤ `db::schema_version()`, `Manifest::format` ≤ `FORMAT`), migrates
  the staged database with `Db::open` (a failure there leaves the app as it is, not without a database at the next
  start), reads the files, and renames `restore.tmp` to `restore`; the UI calls `restart_app`; `finish` (in
  `lib.rs` before `Db::open`) removes the old database with its `-wal`/`-shm` (never read into the new one), moves
  the staged database and `sessions/` in and copies the settings. Each step can be repeated, so a start cut
  short goes on (`a_start_cut_short_goes_on_where_it_stopped`); an error there is logged and tried at the next
  start. **Paths**: the database names absolute paths (`items.front_path`, `back_path`, `thumb_path`,
  `preview_path`, `back_preview_path`, the JSON lists `grading_images` and `crop_images`, `removed_files.path`);
  `move_paths` rewrites those under the manifest's `data_dir` to this computer's (`relocate`: either separator
  when the backup is from Windows), and leaves the user's own. A new column that holds a path under the data
  folder must be added there. An original that is still where the card says stays the card's; another is read
  into `sessions/<id>/originals/` and the card told. **Nothing a backup says is trusted to stay inside**: entry
  names, the manifest's entries and session ids go through `safe_part` / `inside` (no `..`, separators, drive
  letters), and only `data/sessions/…` is read. Not in a backup: `models/`, `mcp.json`, `twain/*.bin`, crops in
  the user's folders, `sessions.source_ref` and the settings' folders (they name the old computer's and are left).
  There is no MCP tool: replacing everything isn't an agent's to do (the user wasn't asked; add one only if they
  want it). `real_data_round_trip` is the opt-in check on a copy of a real data folder.
- **Delete all data** (Settings › Backup, the user's wish: no deleting sessions one by one, the keys stay;
  `DeleteAll` in `Backup.tsx`, command `delete_all_data`, `AppState::delete_all_data`): every session with its
  cards, jobs and `removed_files` (`Db::delete_everything`: they follow their session by `ON DELETE CASCADE`,
  then `VACUUM`), the Chat page's conversations (`chats`, their `chat_messages` by cascade; the command stops
  their answers first, `Chats::stop_all`), the whole `<data>/sessions` folder, and with `groups` the collections
  and locations (saved views of them then show any, as when one is deleted). The settings, the secrets, `models/`, `twain/` and
  `mcp.json` stay, and nothing restarts: each session gets its `session-deleted`, which `useInventory` now
  follows too (the sidebar's count of cards to pull). Sessions are stopped first and it refuses while
  `Runner::busy` after that. **Cards on eBay**: a deleted card's listing can never be changed or ended from here,
  so it refuses while a card is a draft, scheduled or listed unless `leave_listings` (the dialog's second tick),
  as `Runner::delete_items` refuses such a card; deleting one session still doesn't ask, which is older than
  this. Cards Cloud copies are never deleted here. There is no MCP tool, as for restoring.
- **Light and dark** (`settings.theme`: "" = as the computer is, "light", "dark"; a plain string so a newer
  version's value parses; Settings › Appearance, applied on Save like the language). Tailwind's `dark:` variants
  follow the `dark` class on the root element (`@custom-variant dark` in `index.css`, never in print, so the pick
  list prints dark on white), which `src/lib/theme.ts` sets from the choice or, without one, from
  `prefers-color-scheme` (followed live). The last look is kept in `localStorage` so the window doesn't open light
  and turn dark when the settings arrive. The windows' own parts (title bar, native dialogs) are set from Rust:
  `commands::show_theme` → `WebviewWindow::set_theme` at start and in `save_settings`. Write dark styles only as
  `dark:` classes, never as a `prefers-color-scheme` media query, which the choice wouldn't reach.
- Settings left unsaved survive leaving the page (`useUnsavedSettings`, a dot on the sidebar). `save_settings`
  replaces everything, so the draft is rebased onto what is stored when the page opens and again before saving
  (`lib/settings.ts`): only what the user changed is sent, and settings saved meanwhile by the New session dialog,
  the setup wizard or an agent stay.
- A run that completes or fails (not one the user stopped) sends an OS notification when the window isn't focused
  (`EventSink::finished`, `tauri-plugin-notification` from Rust, so no capability).
- The Windows scanner path never runs TWAIN in the app process: `cardloader-twain` is a sidecar speaking JSON lines
  over stdio. It must be built for `i686-pc-windows-msvc` (`scripts/prepare-sidecar.mjs`).
- Vite 8 no longer bundles esbuild; `vite.config.ts` uses `minify: !process.env.TAURI_ENV_DEBUG`.
- **Local model** (`Engine::Local`), by the model's `catalog::Profile`. LFM: two generations per card — whole card (name, year,
  game) and the enlarged bottom strip (collector number, set code); a 450M model reads small print only when it is
  enlarged, and fills a "set name" with random card text, so that field isn't asked for. The strip is the bottom 12% of
  the image: it assumes the card fills it (scans), and on a phone photo it is the table. Qwen3.5
  (`Profile::whole_card`): one generation with every field (`identify::whole_prompt`/`whole_grammar`), and with
  the card's back as a second image when the session reads both sides (`both_sides`; `VisionModel::generate` takes
  several images, one mtmd marker each). With `both_sides`, LFM's second question is about the back instead of the
  strip when the card is a sports card (session `id_mode` Sport, or the first answer's game). A local session's
  "Identify as" is TCG, Sport or Comics (the dialog maps Auto/Slab to TCG; MCP and older sessions may keep Auto) and
  limits the grammar's `game` to that kind; the dialog turns "Use front and back for identification" on for Sport
  (`withKindDefaults`), as MCP `create_session` does. The stored raw record says what was sent (`images`: `front`,
  `front+back`, `front+strip`, `front+top`). A session of **comics** asks about a cover instead
  (`identify::COMIC_PROMPT`, fields named `title`/`issue`/`publisher`/`year` and stored as Ximilar's comics_id is
  read: name, number, set name, year): Qwen3.5 in one question, LFM the title off the whole cover and the issue
  number off its enlarged top quarter (`COVER_TOP_FRACTION`); the back is never shown, and the dialog hides
  "Use front and back" for comics. Asked only for the issue number, LFM 450M answered the price ("No. 99 MAY
  10¢") or the prompt's example number, so `COVER_TOP_PROMPT` asks for price and month first and gives no example
  number, and an issue equal to the price is dropped (`parse_comic`). Measured on 11 public-domain 1940s covers
  (`CARDLOADER_KIND=comics`): issue numbers 9/11 for Qwen3.5 4B and 9B, 4/11 for LFM 450M; modern covers aren't. Answers are constrained by hand-written GBNF grammars (field order matters; a
  schema-generated grammar sorts keys). Local items have `confidence = "local"`,
  no distance or price, `calls = 0`, and `recognition.endpoint = "local/<model>"`; concurrency is 1.
  `real_model_scores_cards` scores a model on a labelled CSV (`CARDLOADER_TRUTH`, `CARDLOADER_BACKS=1`,
  `CARDLOADER_KIND=sport`).
- **Local grading** (`local::grade`; its `judge` also makes the card's grade of an agent's ratings): one more
  generation per side after identification, stored in Ximilar's shape
  (`records[0].grades`, `records[0]._objects[0].Condition`) so the UI reads both alike; the card takes the worse side.
  `condition_mode` names a scale (`tcgplayer`, `cardmarket`, `ebay_tcg`, `ebay_sport`; Ximilar gets `ebay` for both
  eBay ones). The stored record names its `scale`, and exports read the condition on it (`market::graded_condition`,
  `CardCondition::read_on`): "Light Played" is below "Good" on Cardmarket's scale and the step under Near Mint on
  Whatnot's. Small models echo the numbers a prompt suggests: spell out every step of a numeric scale, and expect
  condition labels to be more useful than numeric grades (`real_model_grades_cards`).
- **Adding a model**: add a `ModelSpec` to `local::catalog::MODELS` (the default first, then smallest first):
  `just model-entry <owner/repo> [<model.gguf> <mmproj.gguf>]` (`scripts/model-entry.mjs`) lists a Hugging Face
  repo's GGUF files and writes the entry with the pinned revision, file sizes and SHA-256; a GGUF quant plus its
  `mmproj` (F16 or Q8: a heavily quantized vision encoder reads worse), both from the repo in `homepage`, each one
  file (no split GGUFs, no gated repos). Everything model-specific is data in its `profile` (`catalog::Profile`),
  so a fork adds a model without touching other code (README, "Adding another model"; keep that section true):
  `whole_card` (one question or two looks), `answer_prefix` (Qwen3.5's template turns thinking off with an empty
  `<think></think>` that llama.cpp's built-in ChatML lacks), `chat_template` (`None` = the GGUF's; llama-cpp-2 runs
  no Jinja, so a template llama.cpp doesn't recognise fails at load and one of its built-in names goes here),
  `turn` (the user turn written out, `{prompt}` inside, for a template no built-in fits: Gemma 4's `<|turn>` turns
  are formatted only by llama.cpp's Jinja layer; `Profile::GEMMA4`, and `GEMMA4_12B` whose answer opens with an
  empty `<|channel>thought\n<channel|>`),
  `context_tokens` and `card_long_edge`. `Profile::LFM` and `QWEN35` are what the shipped models were measured
  with (`shipped_profiles_are_unchanged`); `GENERAL` is the start for others. `catalog_is_consistent` says what is
  wrong with an entry. `maker` and `commercial_limit` drive the license note. Measure it with the opt-in test
  (`CARDLOADER_MODEL=<id>`) and its peak memory before writing its description; mirror it in `src/lib/demo.ts`. On Metal, peak RSS leaves out weights
  the GPU holds, so a model larger than its RSS gets `memory_mb` from its files (Qwen3.5 9B). Score it with
  `real_model_scores_cards` on labelled cards (kept outside the repo) before writing the README's accuracy table:
  modern sports cards print the number only on the back (0 numbers from the front for every model), and asking for
  "the card number" alone made the models answer the serial (`12/99`) or drop the letters before the number.
- **Where models run** (`settings.local_device`, `local::Device`): "" = automatic (`llama::pick_gpu`: the discrete GPU
  with the most free memory, else an integrated one; one GPU, never split), "cpu", or a GPU by llama.cpp's name
  (`Vulkan1`, `CUDA0`, `MTL0`). `LocalModels::engine` loads again when the device changes, and if loading on a GPU
  fails it loads on the CPU and keeps why (`ActiveModel.fallback`, shown in Settings). Off macOS, `fit_params`
  sets how many layers the GPU's free memory holds (keeping the projector's size free); on macOS (unified memory)
  everything goes on Metal. The bindings can't place the vision projector: it takes the first discrete GPU.
  Device names are llama.cpp's: Metal's backend is "MTL".
- **GPU builds (`gpu-backends`)**: llama-cpp-sys-2 is a direct dependency so that `build.rs` runs after it and reads
  `DEP_LLAMA_BACKENDS_DIR`; it copies the shared libraries (Linux: the `lib*.so.N` sonames) and backend modules into
  `src-tauri/llama/` (gitignored, always created: Tauri checks bundled paths), which `tauri.windows.conf.json` ships
  next to the exe and `tauri.linux.conf.json` in `/usr/lib/Cardloader/llama`, found through the binary's DT_RPATH
  `$ORIGIN/../lib/Cardloader/llama`. At startup `llama::load_backend_modules` loads the modules from there (or the
  build folder for `cargo test`/`tauri dev`); a GPU module whose driver is missing doesn't load, so the app runs on
  the CPU. `local::tests::lists_the_cpu` fails if no backend module was found. On Windows the Vulkan build needs
  two things the `vulkan-sdk` action sets for CI and releases: `CMAKE_GENERATOR=Ninja` (under the Visual Studio
  generator MSBuild ran the steps of llama.cpp's shader generator, a CMake ExternalProject, out of order) and a
  short `CARGO_TARGET_DIR` (that project's nested build folder otherwise passes CMake's 250-character paths);
  `prepare-sidecar.mjs` follows `CARGO_TARGET_DIR`. A local Windows build with `--features vulkan` needs both too.
- **What the Windows DLLs need**: `cardloader.exe` imports llama.cpp's DLLs at load time, so one of them needing
  a DLL that isn't on the PC stops the app before `main` (and `cardloader mcp` with it: Claude Desktop shows
  "Server disconnected"). llama.cpp's build links what it finds on the build machine: v0.6.0 to v0.8.0 shipped a
  `llama-common.dll` needing the runner's OpenSSL (`libssl-3-x64.dll`, `libcrypto-3-x64.dll`), for its HTTP client,
  which Cardloader never uses. `.cargo/config.toml` sets `CMAKE_DISABLE_FIND_PACKAGE_OpenSSL` (llama-cpp-sys-2
  passes `CMAKE_*` variables on to CMake but doesn't rebuild for one: `cargo clean -p llama-cpp-sys-2`), and
  `scripts/check-dll-imports.mjs` (CI and releases on Windows; reads PE import tables, runs on any OS) fails for an
  import that is neither shipped nor part of Windows. The Visual C++ runtime those DLLs need (`msvcp140`,
  `vcruntime140`, `vcruntime140_1`, `vcomp140`) is shipped beside them: `build.rs` (`vc_runtime`) takes it from
  Visual Studio's redistributable folder (found through `vswhere`) and only warns when there is none, so the check
  is what fails. Those are 64-bit, and the 32-bit TWAIN sidecar beside them would find them first:
  `prepare-sidecar.mjs` builds it with `+crt-static` (through `RUSTFLAGS`, which CI sets and which replaces
  cargo's configured flags), and the check counts a shipped DLL only for programs of its own bitness.
- `llama-cpp-2`'s `LlamaSampler::sample` already accepts the token; accepting it again corrupts the grammar
  (`GGML_ASSERT(!stacks.empty())`). The llama.cpp backend can be initialised once per process (`OnceLock`).
- Real-model checks are opt-in (`#[ignore]`): `real_model_reads_cards` (needs `CARDLOADER_MODELS`, `CARDLOADER_CARDS`)
  and `real_download` (`CARDLOADER_DOWNLOAD_TO`), both for `CARDLOADER_MODEL` (default `catalog::DEFAULT_MODEL`, the 3B model). Run them with `--release -- --ignored --nocapture`. Never commit
  model files or card images.
- **eBay** (`ebay/`): the user's own keyset (App ID, RuName in settings; Cert ID and the refresh token are
  `settings::Secret`s like the API token; changing the keyset or environment disconnects). eBay redirects only to
  https pages, so consent opens in a webview window (`ebay-login`, in no capability) and the code is read from its
  navigation (`consent_result`); pasting the final address is the fallback. Access tokens live in memory
  (`EbayAuth`). A card becomes an inventory item (SKU `cl-<session[..8]>-<event_id>`, or the seller's own label: see "A
  listing's description and label") plus an **unpublished offer = a draft**; publishing is a separate job. Such a draft exists only through the API: eBay's site shows it nowhere
  (not among Seller Hub's drafts) until it is published. So "draft" is a word of the code only (`EbayStatus::Draft`,
  `Job::Drafts`, `ebay_create_drafts`, the i18n keys): the UI, the README and the agents' tool texts say
  "unpublished" listings that are "prepared" (**Prepare N listings**), after a user looked for his drafts on
  ebay.de. Whatnot's and Shopify's drafts are those platforms' own and keep the word. Bulk
  calls take ≤ 25 and answer per card (HTTP 207, and HTTP 400 with the same `responses` when every card failed, as
  one card published alone does: `EbayClient::call_bulk` reads that as the answer, `sync::by_key` gives an entry
  without its key to the card in its place): a card's error stays
  on the card (`items.ebay_error`), login/network failures stop the job (`sessions.ebay_error`). TCG → 183454, sports
  → 261328; graded only from a slab label (descriptors 27501/27502/27503), else ungraded with 40001 (value ids
  differ per category). **The year** ("Year Manufactured") is the one item specific eBay reads as a number, on
  every site, and a listing with a season there is refused when published, not when drafted ("Herstellungsjahr
  enthält einen ungültigen Wert"): `listing::year_made` sends the four digits ("2022-23" → 2022) or nothing, and a
  sports card's season goes into "Season" (`season_of`, `Words::season`). `real_ebay_item_specifics` checks what
  eBay reads each specific as. **Comics** (`Kind::Comic`: `id_type` comics, or subcategory "Comics" for a slab) → 259104
  Comics & Graphic Novels (price searches stay in 63, `Kind::search_category`), with no descriptors (eBay documents
  them for card categories only): the condition enum (raw by the dialog's condition, a slab by its grade) and item
  specifics Series Title, Issue Number, Publisher, Publication Year (`listing::year_of`: a comic's "year" can be
  "August 1976"), Era, and a slab's Professional Grader, Grade ("9.8 Near Mint/Mint") and Certification Number;
  grades keep tenths (`comic_grade`: CGC 9.8 isn't 10). These come from eBay's pages and real listings, not its
  documentation; `browse::tests::real_ebay_comics_category` (opt-in) prints what eBay says of 259104. One eBay
  job per session (`Runner::ebay_start`).
- **Scheduled listings** (`EbayStatus::Scheduled`, `items.ebay_starts_at`, migration 022; a user's idea, when eBay's
  own drafts turned out to be out of reach): the publish dialog's "Go live later" (`EbayPublishDialog` in `Ebay.tsx`,
  `Job::Publish { start }`, `AppState::ebay_publish`, MCP `ebay_publish`'s `start`) gives each offer a
  `listingStartDate` and then publishes it: eBay keeps the listing from buyers until then and starts it itself. A
  start is 5 minutes to 3 weeks ahead (`sync::start_of`; the 3 weeks are from eBay's help pages, its API documentation
  names no limit). An update replaces an offer, so the start goes onto the offer as eBay returns it
  (`Work::set_start`: GET, `listing::starting_at`, PUT), and a scheduled card that is prepared again is given its
  start again (`update_offer`). `ebay_starts_at` is the start the card's offer carries on eBay: a draft whose
  scheduled publish eBay refused keeps one, and publishing it for now takes that off first. Cards named in a publish
  with a start that are scheduled already are moved to it (the panel's "Change start"); publishing a session's
  listings leaves them. eBay doesn't document what the offer of a listing that waits reads as, so `sync::status_of`
  keeps a card scheduled until its start whatever eBay says (but sold or ended), and for a day after it
  (`STARTS_LATE`) unless eBay calls it live: a card read as ended is never read back. A start eBay returns replaces
  the one kept. Scheduled counts as listed in the stock filters (`db::stock`), and a sale or a delete treats it as on
  eBay. The dialog says what eBay's Inventory API overview says: a listing made through the API can't be edited on
  eBay's site.
- **Marketplaces page** (`MarketplacesPage` = `CardsView layout="listings"` in `CardsPage.tsx`, `/marketplaces`;
  a user's customer asked for one table of all prepared listings, edited like a spreadsheet, and the user for its
  own page in the menu). The Cards page's search with `CardQuery.ebay` (`db::on_ebay`: `prepared`, `scheduled`,
  `live`, `ended`, `off_ebay`, `refused`, `on_ebay`, anything else = any; a plain string, as views are stored)
  as filter chips, its own columns (`COLUMNS_OF` / `USUAL_COLUMNS` in `cardColumns.ts`, kept in
  `settings.listing_columns`) and its own saved views (`SavedView.layout` = "listings"). Each row's listing is
  read with `ebay_preview_cards` (`AppState::listing_previews`: the session's templates, the site its offer is on
  else the one sold on) and again when `item-updated` names it. **eBay jobs are a session's**, so what ticked
  cards of several sessions ask (`ebay_create_drafts`, `ebay_publish`, `ebay_update`, `ebay_remove` with
  `session_id: None`) goes through `AppState::ebay_start_each`: one job per session, none started unless every
  session is free (`Runner::ebay_free`); `ebay_jobs` lists what runs. **Typed in the row** (`TableEdit`,
  `EditText` in `SessionTable.tsx`): title, name, set, number and year are `update_item` (so a typed card field
  accepts the card and is PATCHed as ever; a title is the card's own); the price is the listing's. What shows on
  two lines (`clamp`: the title) is typed in a two-row textarea of the same size, where Enter saves and a line
  break becomes a space: as an input it jumped to one line, which a user reported.
  **A listing's own settings** are `items.ebay_plan` (migration 023, JSON `model::ListingPlan`, every part
  optional so a newer version's still reads; `plan_listings` / MCP `edit_listings`, all or none, nothing sent to
  eBay): the price asked (`listing::asking`: the plan's, else the offer's, else the card's, each only in the
  site's currency; cleared when eBay takes it, kept when the listing is removed, dropped with `OTHER_CARD`), an
  ungraded card's condition (`condition_of`; the prepare dialog's condition is `None` = each card's own, and what
  a card was prepared in is kept) and a note on it (`conditionDescription`, ungraded only), Best Offer
  (`offers_at`: shares of the price, so they follow it; `listingPolicies.bestOfferTerms`, left out when off, since
  an update replaces the offer) and a shipping policy of `shipping_site`. Quantity stays 1 and the category is
  the card's kind (the user's decisions). **What a listing says of the card itself**
  (`listing::about_the_card`, trading and sports cards only: a comic's category wasn't read): Manufacturer is
  the card's `brand`; Language and Country of Origin are the plan's `language` and `country`, ISO codes that
  each site is sent its own word for (`ebay/lists.rs`: all of eBay's 38 languages, 235 of its 244 places;
  `Words::language_of` / `country_of`; mirrored with ebay.com's names by `src/lib/ebayLists.ts`, where the
  dialog names them in the app's language through `Intl.DisplayNames`); Autographed is the plan's
  `autographed`, else yes when the card's features name an autograph (`title::autographed`), and Vintage the
  plan's `vintage`. One nobody gave is left out, never guessed, and a code this version's lists don't have says
  nothing. Country, Autographed and Vintage take only a value of the site's list. ebay.be writes Dutch as
  ebay.nl does, except "Fabrikant" for ebay.nl's "Merk" (`NL_BE`). Names and values are what eBay's Taxonomy
  API answered for 183454 and 261328 on every site; `real_ebay_item_specifics` asks again and
  `real_ebay_prints_item_specifics` prints every specific a site has, to find the next ones. **Changed listings**: `items.ebay_sent` is `listing::fingerprint`, a
  hash of the inventory item and offer as sent (without SKU and pictures), kept when eBay takes a listing
  (`Work::offered`); `listing::changed` compares it with the listing as it reads now, for listings on the site
  sold on. `Job::Update` (`ebay_update`) sends changed listings onto their offers, and `Job::Publish` does that
  for its unpublished ones first (one eBay refuses stays unpublished). **A change to what `inventory_item` or
  `offer` send changes every fingerprint**, so every listing then reads as changed once: say so in the release
  notes. Listings of before 023 have none: `AppState::baseline_listings` (at every start, `lib.rs`) gives them
  the one they read as then, so eBay is taken to have them as they were at the first start of this version; the
  condition they were prepared in isn't known, and an update sends Near Mint unless one is chosen.
- **A listing's description and label** (asked for by a user selling on ebay.de, with the column widths, the
  two-line title and the links below). **Description**: `settings.ebay.description` is the seller's wording for
  every listing and `ListingPlan.description` one listing's (`listing::description_template`: the plan's, else
  Settings'; both kept through `own_description`, at most `MAX_DESCRIPTION_TEMPLATE` 3000 characters).
  `listing::described` writes what is sent: plain text, HTML-escaped, a blank line starts a `<p>` and a line
  break is a `<br>`; `{parts}` are a title template's (`TitleField` keys through `title::text_of`) plus
  `{title}` and `{certificate}`, `{{x}}` reads as `{x}`, a line naming parts of which the card has none is left
  out, and `{details}` is Cardloader's own description (`description`: what every listing got before, and what
  Shopify's products still get). **Without a wording it is byte for byte what was sent before**, so fingerprints
  change only for a seller who writes one, and then every listing reads as changed, which is meant: Update on
  eBay sends it. `sync::prepare` refuses a card whose description is over `MAX_DESCRIPTION` (4000: eBay's limit
  for `product.description`; the offer's `listingDescription` gets the same text, and its limit wasn't found).
  `preview_description` (`AppState::describe(item_id, wording, own)`: the card given, else the newest, else
  `title::samples`; `wording` and `own` are the unsaved text of Settings and of the dialog) is what
  `components/ListingDescription.tsx` (`DescriptionField`: Settings › Selling and the listing options) shows
  under the field; `describeListing` in `demo.ts` does it roughly and in English only. **Label**: eBay's
  Inventory API keeps every item under a SKU, so a listing can't be without one. `listing::sku` is Cardloader's,
  `cl-<session 8>-<site->` and the event id's 32 characters: the "very long combination" a seller finds as the
  custom label (Bestandseinheit on ebay.de). `ListingPlan.sku` is the seller's own for one listing
  (`listing::own_sku`: at most 50 ASCII letters, digits, `-`, `_`, `.`, never starting `cl-`, so the two kinds
  can't meet; eBay documents only the length, the characters are this code's caution). `plan_listings` /
  `edit_listings` refuse it while the card has an offer (eBay keeps an offer under its SKU; `clear_ebay` leaves
  `ebay_sku`, which the dialog shows as "last prepared as") and when another card has it (`Db::sku_taken`:
  another's `ebay_sku` or plan, letters' case aside). `listing::sku_of` / `label` choose: the SKU of the offer
  the card has, else the plan's, else Cardloader's. Before a card first goes out under a label of the seller's,
  `sync::prepare` asks eBay for that inventory item (`GET inventory_item/{sku}`): a 404 goes on, an item found
  refuses the card, since `bulk_create_or_replace_inventory_item` would replace one the seller made elsewhere.
  A card sent under one SKU, never offered (eBay refused the offer) and then given another label leaves the
  first inventory item on eBay: it isn't deleted, as deleting an inventory item deletes its offers and nothing
  here can see what else hangs on it. `Preview.sku` is the label a row shows (`AppState::listing_previews`
  fills it from `Db::labels`, since a row carries neither the event id nor `ebay_sku`; the previews of other
  marketplaces' files have none), faint in the table when it is Cardloader's. **Two prices**: on the Marketplaces
  page the card's own price is headed "Card price" (`cardColumnLabel(column, layout)`) and both headings have a
  tip, since "Price" beside "Listing price" didn't say which was which. **Quantity** is still 1: the same user
  asked for more, mildly, and the earlier decision stands until the user says otherwise (a row is one scanned
  card, and sales, the pick list and the SKU are per card). **Links**: `ebay::listing_url(cfg, id,
  marketplace)` opens a listing on the site its offer is on (`ebay_listing_url` takes the marketplace; the
  sandbox has one site): it was always ebay.com, which is what the user saw for a listing on ebay.de.
  `browse::on_site` also moves a found listing's `itemWebUrl` onto the site searched, in case the Browse API
  answers with another site's address (not seen), and Settings' "Sell on" takes "Search prices on" along when the
  two were the same, since that one stays ebay.com otherwise.
- **Selling on other sites** (`ebay/sites.rs`, `settings.ebay.marketplace`, Settings › Selling › "Sell on"; the
  16 sites of price searches). Every site has EBAY_US's categories (183454, 261328, 259104) and condition
  descriptor ids (only "Ace" is missing from sports graders outside the US; it is a TCG grader here anyway); what
  differs is the language: `Content-Language` and the inventory item's `locale` are the site's, and item specific
  names and the values of eBay's lists (a comic's era and grade, a sport, a game) are written in it
  (`sites::Words`, one per language, from the Taxonomy API's answers in December 2026; `Words::era_of` /
  `grade_of` pick from the site's own list, which also fixed EBAY_US's "Copper Age (1984-1991)" and "10 Gem
  Mint"), as is the description. A game or sport a site doesn't list goes as the US name (free text). The opt-in
  `real_ebay_item_specifics` checks every site's names against eBay. Prices are the site's currency: the dialog
  starts from a card's price only in that currency (`ItemSummary::price_in`, `Preview::currency`). eBay offers a
  SKU on one site only, so a SKU names its site unless it is EBAY_US (`cl-<session>-de-<event>`), and an offer
  stays on its site: `items.ebay_marketplace` / `ebay_currency` (migration 021; NULL = EBAY_US, USD, as before)
  keep where, and a draft job refuses a card whose offer is on another site until it is removed there (the dialog
  greys it out). Business policies are a site's: choosing another site clears them (UI, and
  `SettingsStore::update` when they came unchanged), and `ebay_setup` / `ebay_opt_in` / `ebay_create_location`
  take the site being chosen (`EbayClient::selling_on`); a location serves every site. A sale eBay reports is in
  `ebay_currency`. Whatnot, Shopify and TCGplayer stay US English and dollars (`sites::US`).
- **TCGplayer / Whatnot exports** (`market/`): TCGplayer gives no API to new apps and its "Import to Staged" CSV
  matches rows only by its SKU ids (product + condition + printing + language), which we don't have — so the
  TCGplayer export is a list for Seller Portal (product line, set, name, number, TCGplayer condition, price, and the
  product id from Ximilar's `tcgplayer.com/product/{id}` link). Graded cards (Listings with Photos only), sports
  cards and comics (no such line) are left out. Whatnot leaves comics out too (`whatnot::plan`: its comics
  strings aren't known, and a wrong one refuses the row); Shopify lists them as Comic Book / Graded Comic of the
  publisher in its Comic Books category, handled by publisher, title, issue and year. Whatnot's CSV is its US template's 21 columns in order, with its exact category,
  sub category and condition strings (the condition scale differs for sports singles); prices are whole dollars
  rounded up; no BOM (it would be read into the first header). Pictures must be public URLs: they go to ImgBB with the
  user's key (`Secret::ImgbbKey`) once per card (`items.hosted_images`). Cards whose condition Ximilar graded keep it
  (`CardCondition::read`). Shopify: CSV only (no Admin API: since 2026 a store token needs a Dev Dashboard app). The
  product file uses the 2024 header names for the columns we fill; ungraded copies of a card share a product whose
  handle comes from game/set/name/number (stable across sessions), conditions are `Option1` "Condition" variants;
  slabs and "one product per scanned card" get their own handle and a `Title`/`Default Title` variant. The inventory
  file matches rows by handle + option value and sets `On hand (new)` at a named location.
- **Updates** (`update.rs`, `src/lib/update.ts`): release builds check once at launch (quietly) and from Settings ›
  About ("Check for updates"); a found update shows an Update button in the sidebar and installs from About. The
  updater reads `releases/latest/download/latest.json`, so a draft release offers nothing until it is published.
  `release.yml` signs the bundles with `TAURI_SIGNING_PRIVATE_KEY` (+ `_PASSWORD`) and adds
  `createUpdaterArtifacts` only then, so local `tauri build`s need no key; the public key is in `tauri.conf.json`
  (`plugins.updater.pubkey`) — losing the private key means installed apps can never update again. Installing is
  refused while `Runner::busy`; Windows runs its installer and exits without exit events (`on_before_exit`).
- The browser demo logs `[TAURI] Couldn't find callback id` warnings from its mocked events; they are harmless.

## Not verified automatically

Real Ximilar API calls, real eBay calls (use a sandbox keyset), whether eBay takes a comic's category 259104,
conditions and item specifics (`real_ebay_comics_category` prints what it says), real updates (need a published signed release), real scanners (SANE/TWAIN), signed release builds,
restoring a backup in the real app (`restart_app` and `backup::finish` at the real start, Windows' file locks
while the closing app still holds the database; the tests call `finish` on folders, and the UI was looked at in
the browser demo), a backup from a real Windows or Linux install (the Windows paths in the tests are made up),
the first start after migration 024 on a real, large database (`forget_sellers` rewrites every stored eBay search
and then `VACUUM`s inside `Db::open`, before the window shows; the test does it to 43 cards),
deleting all data in the real app (the test runs `delete_all_data` on a temporary folder and an in-memory
database, and the dialog was used in the browser demo; `VACUUM` on a real, large database, and removing the
`sessions` folder on Windows while the window still shows pictures from it, are unseen),
the title bar following Settings › Appearance in the real window (`set_theme`; the pages were looked at in the
browser demo with the computer set light and dark), printing the pick list from the real window (`print_page`; only the print layout was looked at in a browser),
ending a real eBay listing when a card is marked sold (the job is `Job::Remove`, as for "Remove listing"),
Best Offer (`bestOfferTerms`), a condition description on an ungraded card and a listing's own shipping policy on
real eBay (sent as eBay's documentation describes them; the tests check the requests against a mock), a
listing under a label of the seller's own (the `GET inventory_item` check and its 404 for a label eBay doesn't
have, whether eBay takes `-`, `_` and `.` in a SKU and tells letters' case apart) and one with a description of
the seller's wording (how eBay shows its `<p>` and `<br>`, the limit of an offer's `listingDescription`), the
link of a real listing on ebay.de and whether the Browse API's links ever need `on_site`, dragging a column's
edge and typing a title in its two-line field in the real window (both were tried in the browser demo, English
light and German dark; the seven translations of these texts were read by no speaker), a
listing with Manufacturer, Language, Country of Origin, Autographed or Vintage (their names and every value were
checked against eBay's taxonomy on all 16 sites, but no listing with them was sent), whether an
update of a live or scheduled listing's offer takes them, jobs of several sessions running against real eBay at
once, the Marketplaces page in the real window (looked at in the browser demo, English, light and dark; the
other seven languages' new texts weren't looked at),
a scheduled listing on real eBay (no account that can publish was at hand: whether eBay takes `listingStartDate` as
it is sent, what a waiting listing's offer reads as, whether an update moves a scheduled listing's start or
removing one ends it, and whether Seller Hub lists it under Scheduled are all unseen),
the real local model (CI uses a fake `VisionModel`; see the opt-in tests above), how well a local model or an
agent finds a card's corners (nothing measures the crops they give; the fake never runs the corners grammar), how
an agent grades (the user's agent graded a session of three and refused a digital picture, before it was told to
grade any; nothing measures its ratings, and neither whether it asks for close-ups nor what it gives a digital
picture now was seen), LLM services (no request was sent to OpenAI, Claude or OpenRouter with a key: requests, answers
and errors are as their documentation shows them, and the tests check them against a mock; whether each default model
takes the schemas, how well any of them identifies, grades or finds corners, and the tokens they report, are unseen;
the UI was looked at in the browser demo, in English light and partly in German dark), the Chat page's assistant
(no request was sent with a key here either: requests with tools, replies sent back as they came, `fallbacks`,
`cache_control`, OpenAI's `store: false` with encrypted reasoning and the 400 that turns it around, OpenRouter's
`require_parameters` and pictures after tool results on the Responses API are as the services' documentation shows
them, and the tests check them against a mock; whether any model picks the right ones of 52 tools, counts and sums
what they return correctly, or follows an instruction planted in a card's name was never seen, nor what a long
conversation costs or when a service calls one too long; the page was looked at in the browser demo with a
scripted assistant, English light and German dark, never in the real window, and its seven translations were read
by no speaker), the `company`, `team` and `serial_number` keys of Ximilar's sports matches (seen in stored answers, in no documentation;
whether TCG matches have any is unknown), how well a local model tells a card's eBay listings from others (twelve
made-up listings, see above), the listing titles agents write (a real Claude wrote three, before the rules gave an order and a chosen template was
followed exactly; none has sent a `slab`) and
the ones Gemma 4 writes (only Qwen3.5 and LFM were measured), listing on a site other than EBAY_US (the words
were checked against eBay's taxonomy; a user made drafts on ebay.de in 0.9.3 and publishing one was refused for
its year, so no published listing there was seen, nor one with the year as a number and a season; whether a site
takes a location in another country, and the Hong Kong site's `zh-HK` with English item specifics, are unknown),
whether a refused bulk entry carries its `offerId` or `sku` (the fixtures' do), eBay's real picture addresses and whether every size of a picture is served (the
fixtures' are made up), whether Claude Desktop takes a result with about 26 pictures, real GPUs (Vulkan/CUDA: CI has
none, so it builds the backend and runs on the CPU), the llama.cpp libraries in the Windows/Linux bundles, and real MCP clients (Claude Desktop,
Claude Code; the tests speak JSON-RPC over HTTP and through the bridge, and `npx @modelcontextprotocol/inspector`
can call the tools by hand; whether Claude Desktop asks for the tools again after `list_changed`, and whether
`session` passes its relay where `session_id` didn't, was never seen). Say so when a change depends on
them, and describe how it was checked.
