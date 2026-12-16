# Personal Community Arena

**Live website: https://personal-community-arena.vercel.app**
(Vercel project: `personal-community-arena` in Tony's projects)

A free, personal, all-in-one community website inspired by modern engagement suites (like Arena.im) — built from original code for personal use.

**Live features:** Home dashboard • Group Chat (4 rooms, demo replies, reactions) • Discussions & Comments • Polls • Live Blog • Q&A board • Events + RSVP • Resources/Bookmarks • Private Notes • Rewards, Points, Levels, Badges & Leaderboard • Global Search • Notifications • Dark/Light mode • Profile • Export/Import backup

## Cost: ₹0 / $0
- Hosting: Vercel Hobby (free)
- APIs: None needed
- Database: None yet — data is saved in each visitor's browser (`localStorage`, key `pca-v1`)

## Add a shared database later (optional, free tier)
When you want all visitors to see the same chat in real time:
1. Create a free project at supabase.com or firebase.google.com
2. Create tables/collections: `messages, discussions, polls, live, questions, events, resources`
3. In `index.html`, replace the `load()` / `save()` functions with calls to that database — the rest of the UI does not need to change.

## Files
- `index.html` — the whole app (HTML + CSS + JS, no build step)
- `vercel.json` — Vercel static hosting config
