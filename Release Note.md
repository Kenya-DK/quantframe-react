## Features

- ✨ Added riven price prediction powered by an ONNX model (`price_model.onnx` + vocabularies in the cache `models` folder), exposed through new Tauri commands and the `api.riven` client. The WF Inventory → Rivens tab now has a button on each identified riven card to fetch an estimated price. (WIP)
- ✨ Live Scraper: added a **Use Price Prediction** option for rivens. When enabled, the listing price is set from the price model instead of the live auction average, and the riven list marks prices that came from the prediction with a 🤖 icon. (WIP)

## Fixes

- 🛠️ Fixed trade processing handling every item twice (the wish-list/stock handler plus a duplicate `handle_item` call), which created duplicate stock entries and transactions. Purchases now reliably land in stock, including purchased wish-list items.
- 🛠️ Fixed an issue where the trading analytics will turn gray.
- 🛠️ Fixed a panic (and missing purchase in transaction history) when an in-game trade delivered more items than the buy order requested, e.g. buying 2 copies against a quantity-1 order (#140). The WFM order close quantity is now clamped to the order's remaining quantity, and a failed WFM sync no longer aborts trade processing — the transaction is still recorded.
- 🛠️ Fixed Portuguese (Brazil) not changing any UI text: `public/lang/pt.json` was missing, so selecting the language silently failed (#139). The file is now generated with all 1431 keys, and a new `scripts/validate-lang.mjs` checks every language in the selector against the source key count.
- 🛠️ Fixed a crash when an offer/auction had already been removed from Warframe Market (e.g. by AlecaFrame) before QuantFrame could delete it (#95). Deleting a stock riven or auction no longer fails when the WFM auction is missing or already gone — the local cache entry is cleaned up and the operation continues.
- 🛠️ Fixed the Live Scraper getting stuck on "Riven cooldown" when Stock Mode is set to Item (#133). The cooldown message is now retracted when rivens are excluded, counts down in the UI instead of freezing, and is cleared on stop. A stale scraper loop from a rapid stop→start no longer survives alongside the new one.
- 🛠️ Live Scraper: removed the redundant `apply_trade_info` call in the WFM error handler (now handled by `my_orders` refetch) and made the "Refreshed cached orders" log message include the actual error type. Updated `wf-market` dependency.

## Refactors

- ♻️ Removed unused imports and dead code across the Rust workspace, so `cargo check` runs without warnings.
- ♻️ Analytics now reliably reports shutdown: the `app_exit` event is tracked and flushed on `RunEvent::ExitRequested` (previously the app was killed before the queue flushed), and the Warframe Market client's per-route API call counts are reported as `wfm_api_tracking` events on exit.
- ♻️ Moved the riven price model into the cache module structure (`cache::modules::riven_pricer` and `cache::types::riven::riven_price`), matching the other cache modules.
- ♻️ Replaced the interval button CSS modules with inline Mantine styles and removed the now-unused stylesheets.

## Dev Notes

- Updated Mantine to `9.7.1` and `postcss-preset-mantine` to `1.18.0`.

## Icons

- ⏰ Cooldown / Timed
- ✨ Features
- 🛠️ Fixes
- ♻️ Refactors
