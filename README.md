Christmas Scout Advent Adventure v1.1.2
Build: trunk build --release
Upload the CONTENTS of dist/ to /christmas-scout-advent/ on your web host.
The existing Christmas Scout remains unchanged. Its link is in the new app header.
Add a link from the existing countdown app to ../christmas-scout-advent/ if desired.
Five core source files plus assets; Trunk filehash = false. Yew renders the shell; embedded JavaScript handles browser date/time, progress, and JSON loading.
Edit assets/advent.json on the server to update missions without rebuilding. All scripture excerpts use KJV wording. LocalStorage progress is per browser and year; no personal information is collected. Future missions may be previewed but cannot be marked complete. Earlier missions can be completed through the end of December. Christmas countdown targets midnight Central Time December 25. A printable certificate unlocks on/after December 25 through December 31 when all missions are complete.
Artwork: original 1920 × 1080 Bethlehem artwork recovered from Christmas Scout v1.1.2, shared across missions with individual symbols. No new daily images or narrated audio are bundled. Music available via the original Christmas Scout link.
Validation: JSON structure and JavaScript syntax checked. Rust/Trunk compilation and live browser testing not performed (toolchain unavailable).

Cami the Camel (v1.1.1): each mission now carries a "Watch Cami tell today's mission" video panel. The player picks its file from the selected mission's date — assets/cami/cami-daily-show-YYYY-12-DD.mp4 (e.g. cami-daily-show-2026-12-06.mp4 for Day 6). The poster is assets/cami/cami-portrait.jpg (shipped in the repo). Future missions show "arrives on December N at 10 AM Central" until their day comes; if today's file is not uploaded yet, the player shows "arrives at 10 AM Central — check back after then" instead of a broken video.

Cami videos from GitHub (v1.1.2): the repo is public and each morning's MP4 is committed to assets/cami/ in the repo. The player streams it from the raw GitHub URL — see CAMI_BASE at the top of the inline script in index.html (currently https://raw.githubusercontent.com/MikeGyver-SME/christmas-scout-advent/main/assets/cami/). No rebuild and no upload to the web host are needed for daily episodes: push the MP4 to the repo and the site picks it up by date. If the repo or branch ever moves, change that one CAMI_BASE line. MP4s are about 10 MB each (25 days, roughly 250 MB total); GitHub allows 100 MB per file and recommends repos stay under 1 GB, so this fits. Do NOT put the MP4s in the source zip handed around for review — they live in the repo, not the zip.

Visual redesign: panoramic hero, parchment devotional, red and evergreen Advent ornaments, restrained header countdown, and gold studio signature.
