# Personal Community Arena

**Live website: https://personal-community-arena.vercel.app**
(Vercel project: `personal-community-arena` in Tony's projects)

A free, personal, all-in-one community website inspired by modern engagement suites (like Arena.im) — built from original code for personal use.

**v8.4 True icons, still & fast:** Real platform glyphs (clean SVG camera/play/plane/note/X/f/in/P/Reddit/WhatsApp on brand gradients — no more wrong emoji icons), Connect buttons now save your typed handle and open the profile (WhatsApp numbers work via wa.me). Every remaining perpetual motion killed: ticker frozen, cursor-glow removed, blinking dots/bar transitions/skeleton shimmer off, Globe slowed to a calm 30fps drift, event countdowns tick per-minute. Loading: artwork recompressed (472KB→205KB total), Rust WASM deferred to idle (loads on demand in Speed Lab), splash 650ms→260ms, fewer font weights, lazy post images, HTML safely minified by the optimizer — dist 850KiB→~400KiB.

**v8.3 Calm & Spaced:** Root-caused the constant blinking/up-down drift — cards were re-hidden (opacity 0 + slide-up) and re-animated on *every* render, hover states physically moved boxes (jitter loop), plus perpetual orb/glow/bob/parallax motion. All retired: content is always visible, hover changes color only, view fade is opacity-only, chat only auto-scrolls when you're already at the bottom, feed restores your scroll position after likes/comments, cursor-glow throttled to 1 frame, hero parallax removed. New generous spacing system (26px shell gaps, 22px card padding, roomier messages/inputs/nav, safe mobile insets).

**v8.2 Precision pass:** Fair Rust-vs-JS benchmark (identical task/data, warmup, median-of-3, ms/search + speedup), real timestamp-based FPS (pauses in background tabs), Pulse chart shows true counts with date labels (removed fake +1 baseline), poll percentages use largest-remainder so they always sum to exactly 100, accurate level progress (pts-to-next-level), live Space meter (exact app-data bytes + device quota), spacing design tokens + mobile fixes (FAB/toast no longer collide with the bottom nav, safe-area insets, dynamic-viewport chat height), speed (Pulse/Discover only compute when visible, no more 60s full re-renders wiping drafts, cached Globe gradient), prompt-free inline message editing with 'edited' marker, delete-own-post.

**v8.1 Bugfix pass:** Runtime-audited in a headless DOM harness (full click-through of every view). Fixed: story-viewer & slideshow timers reopening after manual close, app death when IntersectionObserver is missing, `save()` crashing on localStorage quota (photo posts), backup import crashing on invalid/old files (now validated + auto-repaired via state normalization), null-canvas crashes (Pulse/Globe/Brand Kit), service worker caching error responses/HTML-for-images.

**v8 Galaxy:** Scene themes (Midnight/Sunset/Forest/Royal Gold), interactive rotating Community Globe (canvas), daily check-in streaks, Stories viewer with auto-progress, gallery cinema lightbox + slideshow, live event countdowns, champion podium, Brand Kit (instant logo/banner generator + palette export), editable own chat messages, share-poll-to-social, level-up celebrations, hero parallax.

**v7 Speed (Rust + Python):** Rust compiled to WebAssembly (`rust/arena-core/`, zero deps, 95 KB, unit-tested) runs fuzzy search, trending ranking, hashtag analytics & composer text analysis natively in-browser, with JS fallback + a live Rust-vs-JS benchmark & FPS meter in Pulse/Speed Lab. Python (`tools/optimize.py`) minifies CSS, validates every build (ids, WASM magic) and emits hashed `build-info.json`. Also: Discover (Rust-trending masonry), Pulse analytics chart, chat reply/pin/search, pinned posts, composer templates + draft autosave, sound/haptics, wallpaper picker.

**v6 Ultimate:** Command palette (Ctrl+K), quick-create FAB, keyboard shortcuts, drag-drop/paste/voice/emoji posting, rich text (**bold**, #tags, @mentions, links), feed filters (Trending/Saved), bookmarks, Media Gallery, Nova the mascot onboarding tour, ripple + floating-heart micro-animations, experience settings (motion/compact), PWA install + offline service worker, OG sharing cards.

**Artwork:** Original AI-generated neon community artwork in `assets/` (hero + banner, also used on post covers & Social Hub).

**Design v5:** Cinematic aurora background, blueprint grid, cursor glow, splash screen, scroll progress, 3D-tilt hero artwork with floating live chips, animated gradient buttons.

**Design v4:** Premium dark arena — Sora/Inter typography, glassmorphism + mouse-spotlight cards, animated gradient orbs, floating live-preview hero, scrolling live ticker, stories row, gradient post covers, ❤️/🔥/👏 reactions, typing indicators, confetti celebrations, 5 switchable accent themes (Violet/Ocean/Sunset/Emerald/Gold), editable arena name, scroll-reveal animations (light mode included).

**Features:** Home feed • Group Chat (4 rooms, demo replies) • Discussions & Comments with photo uploads • Polls • Live Blog • Q&A • Events + RSVP • Resources • Private Notes • Rewards/Leaderboard • Search • Notifications • Profile • Export/Import

**🌐 Social Hub (all platforms, no API keys):**
- *Connect:* save handles for Instagram, TikTok, X, Telegram, YouTube, Facebook, WhatsApp, LinkedIn, Reddit, Pinterest
- *Post OUT (Social Studio):* compose once, attach a photo, then 1-tap open each platform's official composer/share/upload with caption ready (X, Facebook, Telegram, WhatsApp, LinkedIn, Reddit, Pinterest). Instagram & TikTok legally block direct posting by ANY outside app — caption auto-copies + their upload screen opens, photo downloads in 1 tap.
- *Pull IN:* paste a public post link → YouTube/TikTok/Instagram embed & play in-feed, X/Telegram via official embeds; plus free RSS auto-import. Posting queue with due reminders.
- *Real Instagram posting (v8.5, implemented):* Social Hub → **Instagram Real Posting** panel. A saved @handle is only a profile link (the UI now says so) — publishing uses the official Meta Graph API: Professional account + linked FB Page + free Meta app (Development mode works for your own/tester accounts) + access token pasted into the panel (session-only by default). Includes Find-my-ID, Verify, media-container → publish flow with permalink result. Instagram fetches media from a **public URL**, so a photo stored only on a device cannot be sent directly.
- Other platforms' direct posting still needs each platform's developer app + OAuth (Telegram Bot API is free; X API is paid; TikTok needs review).

## Cost: ₹0 / $0
- Hosting: Vercel Hobby (free)
- APIs: None needed
- Database: None yet — data is saved in each visitor's browser (`localStorage`, key `pca-v3` (your v3 data carries over))

## Add a shared database later (optional, free tier)
When you want all visitors to see the same chat in real time:
1. Create a free project at supabase.com or firebase.google.com
2. Create tables/collections: `messages, discussions, polls, live, questions, events, resources`
3. In `index.html`, replace the `load()` / `save()` functions with calls to that database — the rest of the UI does not need to change.

## Files
- `index.html` — the whole app (HTML + CSS + JS, no build step)
- `vercel.json` — Vercel static hosting config
