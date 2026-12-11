# Oberiz user guide

Bundled with Oberiz 1.0.14. Open **Help & user guide** (question-mark icon in the header) for offline help in your selected interface language. The guide itself makes no external requests. External services still need connectivity.

This file is generated from [the shared guide source](../frontend/src/help/guide.json). Edit that source and run `npm run docs:help` in `frontend`. Defaults below describe new drafts or unsaved-setting fallbacks; existing installations can differ.

## Contents

- [1. First setup](#start)
- [2. Navigation and appearance](#navigation)
- [3. Dashboard](#dashboard)
- [4. TMDB, TVDB and qBittorrent](#services)
- [5. Add a movie or series](#add)
- [6. Movie library](#movies)
- [7. Series monitor modes](#monitor)
- [8. Seasons, episodes and inheritance](#series)
- [9. Quality profiles: management and limits](#profiles)
- [10. Allowed formats, scores and upgrades](#scoring)
- [11. Profile routing and pack options](#routing)
- [12. Language profiles and new-profile defaults](#language)
- [13. Add, configure and test indexers](#indexers)
- [14. Definitions, YAML and folders](#definitions)
- [15. Manual search and rejected releases](#manual)
- [16. Automatic search cycles](#automation)
- [17. RSS is a separate workflow](#rss)
- [18. Choose the inventory source](#inventory)
- [19. Local folders and rescanning](#scanning)
- [20. Optional stale-inventory pause](#stale)
- [21. Missing-content reports](#reports)
- [22. Cache and incremental frequencies](#cache)
- [23. Downloads: filters and statistics](#downloads)
- [24. Pause, reject, delete and organize](#download-actions)
- [25. Optional naming and recovery metadata](#naming)
- [26. Seed policies](#seeding)
- [27. Downloads and recovery records](#recovery)
- [28. Public API and integrations](#api)
- [29. Overseerr compatibility](#overseerr)
- [30. Backups and restore](#backup)
- [31. Administrator password](#password)
- [32. Calendar, history and diagnostics](#calendar-history)
- [33. Nothing downloads: check in this order](#troubleshooting)
- [34. Practical examples](#examples)

<a id="start"></a>

## 1. First setup

**Controls:** Save Settings

Create the administrator password, then open Settings. Configure TMDB, test qBittorrent, choose a library inventory source and configure an indexer. Create or review movie and series profiles and their destination categories. Save Settings, verify existing availability, then add a test title. Enable automation only after checking its profile and monitoring. Reading this guide does not change settings or start searches.

<a id="navigation"></a>

## 2. Navigation and appearance

**Controls:** Appearance · Portal language · Theme · Dark · Middle · Light · Support Oberiz

The hamburger collapses the sidebar; the logo opens the dashboard. Ctrl/Cmd+K focuses the global search, which searches titles already in Oberiz, not TMDB or indexers; Escape clears it. Header icons open recovery, history, calendar, notifications (history), settings and this help. Language and Dark/Middle/Light theme are in Settings; sidebar theme buttons apply directly. Save Settings to persist form changes. Donations are optional and open PayPal online.

<a id="dashboard"></a>

## 3. Dashboard

**Controls:** View All · Recent Activity · Upcoming Episodes

Summary cards show monitored titles, episodes, downloads, indexers and queue health. Recent downloads shows three rows at widths up to 1920 pixels and four above; View all opens Downloads. Recently added/pending shows library titles. Recent activity opens History; upcoming episodes opens Calendar; system settings opens Settings. Configured/enabled indexer counts do not prove a live successful connection. Use indexer Test and diagnostics for investigation.

<a id="services"></a>

## 4. TMDB, TVDB and qBittorrent

**Controls:** Credential · API key · Host · Port · Username · Password · Use HTTPS · Test Connection

TMDB accepts an API key or Read Access Token for title searches, descriptions and dates. TVDB is optional and resolves series identifiers for compatible indexers. qBittorrent needs its Web UI host, port, username, password and matching HTTPS setting. Test Connection saves these client fields before testing. Blank credential fields retain existing secrets. localhost refers to the machine/container running Oberiz, not your browser. Category save paths are managed by qBittorrent.

<a id="add"></a>

## 5. Add a movie or series

**Controls:** Add Media · Quality Profile · Monitor Mode · Monitored · Cancel

Choose Add Media → Movie/Series, enter a title, search TMDB and select the correct year. Choose an enabled quality profile; the default is preselected when available. Monitored enables automatic management; adding a monitored title can trigger an additional search. Series also require a monitor mode. Add confirms; Back changes the chosen result; Cancel closes without adding. A managed title and a file actually present in your inventory are different things.

<a id="movies"></a>

## 6. Movie library

**Controls:** All Availability · All Monitoring · All Quality · Search releases · Details/profile · Delete

Search, availability, monitoring and profile filters combine; sorting changes display order only. Choose a title’s profile, toggle monitoring, open manual search or check its collection. Available comes from inventory; downloading comes from jobs/client state; upgrade wanted depends on the profile. Delete removes the managed title after confirmation; it is not the Downloads delete-files control. Use incomplete collections for a separate read-only report.

<a id="monitor"></a>

## 7. Series monitor modes

**Controls:** All Episodes · Future Episodes · Missing Episodes · Existing Episodes · First Season · Latest Season · None

All Episodes follows regular seasons. Future Episodes follows episodes from the date monitoring starts and keeps them wanted after release. Missing Episodes selects absent episodes already aired or without a known date. Existing Episodes selects those already available, useful for upgrades. First/Latest Season selects that season; None selects none by default. Explicit season/episode choices can override the mode. Monitored does not mean already released or downloadable.

<a id="series"></a>

## 8. Seasons, episodes and inheritance

**Controls:** Monitor · Follow upcoming episodes · Profile · Inherit: · Refresh TMDB · Search Pack · Search

Expand a series, then a season, to inspect dates, availability and individual monitoring. Series monitoring is the global switch; season Monitor and Follow upcoming episodes control that season and newly discovered episodes. Episode checkboxes make explicit selections. Profile priority is episode → season → series → default. Update TMDB refreshes metadata, not disk inventory. Search Pack targets a season; episode Search targets an episode. Check existing availability before requesting missing content.

<a id="profiles"></a>

## 9. Quality profiles: management and limits

**Controls:** Movie Profiles · Series Profiles · New Profile · Clone · Edit · Set Default · Name · Media type · Enabled · Minimum seeds · Min size MB · Max episode size MB · Max season/pack size MB

Movie, series and language tabs separate profile types. New creates, Clone copies, Edit changes, Set Default chooses the fallback for that media type; choose another default before deleting it. Name identifies the profile; Enabled allows use; Media type sets its scope. Minimum seeds and min/max MB filter releases; blank size limits mean no limit. Series has a separate maximum pack size. The movie maximum uses the same max-size field even where its label mentions episodes.

<a id="scoring"></a>

## 10. Allowed formats, scores and upgrades

**Controls:** resolutions · sources · codecs · hdr · audio · Allow unknown resolution · Allow unknown source · Reject terms · Preferred terms (TERM:score) · Allow upgrades · Upgrade cutoff score

Resolution and source selections define allowed formats and add their points. Codec, HDR and audio entries score detected features; they are preferences rather than guarantees of file contents. Allow unknown resolution/source controls unidentified values. Reject terms blocks matching titles; preferred terms use TERM:score, comma-separated, e.g. REPACK:10. Language contributes separately. Allow upgrades permits better accepted copies until the cutoff score; cutoff is a stopping target, not a minimum acceptance score. A rejected copy cannot win through points alone.

Important: leaving an entire resolution or source group empty disables that dimension’s filter; it does not reject every release. Use explicit selections when you want restrictions.

<a id="routing"></a>

## 11. Profile routing and pack options

**Controls:** Default qBittorrent Category · Refresh · qBittorrent Tags · Prioritize indexer · Prefer season/complete packs · Accept complete series

Category is loaded from qBittorrent; Refresh reloads it. Empty means uncategorized; category controls the destination. Tags are comma-separated; [tracker], [profile], [media_type], [resolution], [source], [codec], [language], [year] resolve when grabbed. The 4K API checkbox marks request routing, not an automatic resolution restriction. Prioritize indexer puts accepted releases from lower-numbered priorities first. Prefer packs enables a pack attempt when at least two eligible episodes are missing, then episode fallback if no pack is grabbed; Accept complete series allows complete-series releases.

<a id="language"></a>

## 12. Language profiles and new-profile defaults

**Controls:** Language Profiles · New Language Profile · Language profile · Score · Allow releases where language cannot be identified

Choose allowed Spanish, Castellano, Dual, Latino, Multi and English labels, their points, and whether unidentified language is allowed. Detection uses release metadata/title, not playback inspection. Attach this profile to a quality profile. A new quality draft enables upgrades, cutoff 500, minimum 1 seed, 1080P 250, WEB-DL 120, BluRay 130; sizes are blank, packs preference off, complete-series acceptance on, unknown source allowed and unknown resolution rejected. Existing and installed default profiles can differ: inspect them before use.

<a id="indexers"></a>

## 13. Add, configure and test indexers

**Controls:** Add Indexer · Priority · Categories · RSS feed URL · Save · Test · Enable · Disable

Add Indexer opens the catalogue: search/filter definitions, choose one and complete its provider-specific fields (URL, API key, login or cookie where supported). Enabled allows searches; priority orders preference; RSS URL is optional. Field meanings and available categories depend on the definition. Save stores configuration; Test saves it first and performs a connection test. Disabled providers remain configured. Remove from configured indexers is confirmed; it does not delete the whole catalogue. Online/latency/last check describe the last test, not continuous monitoring.

<a id="definitions"></a>

## 14. Definitions, YAML and folders

**Controls:** Reload Definitions · Import YAML · Indexer folders · Custom indexers · Upstream indexers

Reload Definitions synchronizes public catalogue definitions and reloads sources; it does not search for your titles. Import YAML accepts a .yml/.yaml definition up to 512 KiB; replacement asks for confirmation and preserves saved credentials. Settings → Indexer folders separates your private custom definitions from downloaded upstream definitions. Paths belong to the Oberiz server. Normally keep these paths unchanged. Provider rules still apply: a compatible definition does not grant account permissions or permission to automate.

<a id="manual"></a>

## 15. Manual search and rejected releases

**Controls:** Show rejected releases · Download · Reject · Score

Open Search on a movie, season or episode. Results show indexer, format, size, seeds and score; accepted/rejected/error counts are separate. Show rejected reveals reasons such as source, language, size or monitoring mismatch. A season pack may appear in an episode search. Download sends an accepted selection to qBittorrent; Reject adds a persistent rejection. Higher points do not override filters. If a known release is absent entirely, inspect provider queries/results, not only profile limits.

<a id="automation"></a>

## 16. Automatic search cycles

**Controls:** Automation · Enable automatic searches · Search cycles per day · Keep schedule after restart · Run Now

Enable automatic searches to process eligible monitored missing content and permitted upgrades. Search cycles per day accepts 1–24, at random times; this is cycles, not a per-title request count or a guarantee of downloading. Keep schedule after restart preserves pending timing; missed cycles are not replayed. Run Now saves these automation fields and starts an extra cycle with searched/grabbed/skipped/error totals. Manual and on-add searches are additional. Fresh installations disable automation; cycle count may derive from an older interval, so review the displayed value.

<a id="rss"></a>

## 17. RSS is a separate workflow

**Controls:** RSS Automation · Enable RSS feed sync · Interval (minutes) · Sync Now

Set an RSS feed URL in each compatible indexer, then enable RSS feed sync and choose 5–1440 minutes (default 15; disabled initially). Sync Now saves RSS fields and runs a feed pass. New entries are deduplicated and matched against monitored content and profiles; old entries are remembered. RSS discovers new releases in feeds; scheduled title searches find older wanted content. Changing search cycles does not change RSS frequency. Status shows feeds, new entries, matches, grabs and errors.

<a id="inventory"></a>

## 18. Choose the inventory source

**Controls:** Library inventory · Local folders · Last inventory received:

Local folders (initial default) scans paths readable by the Oberiz process. Cinetta instead receives inventory through Oberiz Public API: enable API, generate/save a key, configure Oberiz URL and that same key in Cinetta, then enable inventory reporting there. Selecting Cinetta does not request a sync. Last received shows freshness; an absent sender keeps the last inventory and does not enable local scanning automatically. Download destinations still come from qBittorrent categories in either mode.

<a id="scanning"></a>

## 19. Local folders and rescanning

**Controls:** Library folder · Add folders · Add folder · Remove · Schedule library scans · Interval (minutes) · Rescan Movies · Rescan Series · Rescan All

Add one or more movie/series folders with the picker or type server paths; Remove removes that configured path. Save before scanning changed folders. Rescan Movies/Series/All indexes existing files, refreshes availability and links SxxExx episodes; it does not move, rename or search indexers. Schedule library scans controls a separate 5–10080 minute interval (default 120). A service must have access under its own account. Unavailable disks preserve indexed files and can hold acquisition to avoid duplicates.

<a id="stale"></a>

## 20. Optional stale-inventory pause

**Controls:** Pause new acquisitions if Cinetta inventory is missing or older than 24 hours

In Cinetta mode, Pause new acquisitions if inventory is missing or older than 24 hours is optional and off by default. When enabled, a missing/stale report holds automatic acquisition until a recent inventory arrives. First inspect Last inventory received and sender configuration. Disabling the check allows acquisition with less current availability and can cause duplicates. This safety threshold is different from metadata cache intervals and does not itself make Cinetta send data.

<a id="reports"></a>

## 21. Missing-content reports

**Controls:** Check missing content · Scope · Missing episodes · Incomplete collections · One series · One collection · Entire library · TMDB ID · Last saved report · Update · Stop waiting

From Movies/Series choose incomplete collections, missing episodes or a title-specific check. Scope can be series, collections, one of either (TMDB ID required) or the entire library. Last saved report reads a snapshot without starting refresh. Update starts a check using the last Cinetta inventory and cached metadata; it creates no requests, monitoring or downloads. Stop waiting/Close stops browser waiting, not necessarily the server job. Previous/Next pages retain the same snapshot. Compare report/inventory dates; provisional/offline inventory is not proof of missing physical files.

<a id="cache"></a>

## 22. Cache and incremental frequencies

**Controls:** Metadata refresh interval (days) · Finished series refresh interval (days) · Inventory check interval (hours) · Full inventory reconciliation (days) · Allow integrations to read and refresh missing reports

Settings → Missing content reports: Metadata refresh 1–365 days (default 7); Finished series refresh 7–365 days (90); Inventory check 1–168 hours (1); Full reconciliation 1–365 days (7). Longer values reduce traffic but delay detecting metadata changes. They apply during report checks or sender synchronization, not as scheduled downloads. Incremental inventory needs a compatible Cinetta sender; a complete series is not permanently ignored. Allow integrations to read/refresh reports is off by default and uses the existing Oberiz API key; local report buttons do not require it.

<a id="downloads"></a>

## 23. Downloads: filters and statistics

**Controls:** Downloads · Tracker / source · Category · Tags · Reset · Sort · Ascending sort · Descending sort · Search downloads

Downloads lists qBittorrent torrents, including ones not added by Oberiz. State tabs, text, tracker/source, category and exact-tag filters combine; Reset clears metadata filters. Sort by added/name/progress/status/speeds/ETA/size/seeds/peers/ratio/category/tags/tracker/availability, with ascending/descending direction. Refresh updates client data. Charts summarize transfer rates; ratio is uploaded/downloaded; seeds/peers and availability are client-reported. A stalled torrent is not necessarily failed; ETA depends on current speed. Add Magnet accepts a magnet and optional category directly.

<a id="download-actions"></a>

## 24. Pause, reject, delete and organize

**Controls:** Stop · Start · Reject release · Undo reject · Delete · Categories · Tags

Pause/Resume controls the selected torrent. Reject (for linked Oberiz releases) records a rejection and uses a confirmation dialog; Undo rejection permits future selection again. Delete asks whether to also delete downloaded files: leave that box unchecked to retain them. Category/tag Edit changes the torrent’s organization in qBittorrent; Save applies, Cancel discards. Organization tools create/edit/delete categories and tags, including category save paths. Review paths before applying: category changes may affect qBittorrent’s destination behavior. These are real client actions, unlike display filters.

<a id="naming"></a>

## 25. Optional naming and recovery metadata

**Controls:** qBittorrent naming & recovery · Rename completed downloads through qBittorrent · Keep .torrent + mapping for future reseed · Apply sharing policies (keep all downloaded files) · Movie naming template · Series naming template

Renaming completed Oberiz downloads is disabled by default and uses qBittorrent, not direct media-file operations. Movie template default: {Title} ({Year}) - {Resolution} {Source} {Codec}; series: {Title} - S{Season:00}E{Episode:00} - {EpisodeTitle}. Other tokens: {HDR}, {Audio}, {Language}, {Season}, {Episode}. Keep .torrent + mapping retains recovery information (default on). Apply sharing policies is a separate master switch (default on); no policy means no automatic removal. Ambiguous names, external subtitles and conflicts need review; avoid simultaneous organizers on the same folders.

<a id="seeding"></a>

## 26. Seed policies

**Controls:** Seed Policies · Indexer ID · Minimum seed days · Minimum ratio · Requirement · Manual · Time · Either · Both · Cleanup · Never auto-delete · Remove torrent, keep original download · Save Policy

Select a saved policy or enter the exact Indexer ID. Minimum seed days and minimum ratio set thresholds. Requirement Manual never automatically qualifies; Time uses days; Ratio uses ratio; Either accepts one; Both requires both. Cleanup Manual leaves decisions to you; Never auto-delete prevents removal; Remove torrent, keep original download removes the torrent after requirements while preserving files. Save Policy saves independently of Save Settings. The master Apply sharing policies switch must also allow processing. Match provider obligations; these settings do not replace them.

<a id="recovery"></a>

## 27. Downloads and recovery records

**Controls:** Downloads & recovery · Restore stopped · Remove

The header recovery icon opens recorded torrent metadata, destinations, status and naming history. Restore stopped is offered only for eligible archived remote records: it adds the torrent stopped, restores recorded names and requests recheck; inspect qBittorrent and resume manually. It does not start downloading automatically. Unavailable means recovery data/state is insufficient. Remove clears eligible obsolete records, not media files; active records cannot be removed. Checkboxes and Shift select a range; Remove selected confirms the batch.

<a id="api"></a>

## 28. Public API and integrations

**Controls:** Public API v1 · Enable public request API · API key · Generate key · Regenerate key · Show · Hide · Copy

Enable public request API is off by default. Generate key fills a new secret; Save Settings activates it. Show/Hide and Copy work only while the generated/entered key is in the form. Oberiz stores its hash; after reload it cannot show the saved key. Regenerate and save replaces it, so update clients. Clients use X-Api-Key. Cinetta inventory and requests use this same Oberiz key; report access has its own permission switch. This is separate from TMDB/TVDB/provider credentials.

<a id="overseerr"></a>

## 29. Overseerr compatibility

**Controls:** Enable Overseerr compatibility

Enable Overseerr compatibility only when needed (default off). In Overseerr → Settings → Services add Oberiz as Radarr for movies at http://your-oberiz-host:2032/radarr and Sonarr for series at http://your-oberiz-host:2032/sonarr; use your actual host, port/proxy scheme and the same Oberiz API key in both. Roots and profiles are supplied by Oberiz. Check 4K profile routing separately. For native API contracts and supported fields, consult docs/openapi.yaml in the repository; compatibility is not a claim that every Radarr/Sonarr endpoint exists.

<a id="backup"></a>

## 30. Backups and restore

**Controls:** Backup & Restore · Schedule automatic backups · Interval (hours) · Keep latest copies · Upload backup · Create Backup · Download · Delete · Restore

Schedule automatic backups is initially off; interval 1–720 hours (default 24), retain 1–100 copies (7). Create Backup snapshots SQLite, including WAL; Upload accepts an existing database backup; Download exports a copy; Delete removes that backup. Restore replaces current database data after confirmation; it does not restore media files or qBittorrent state. Keep a separate copy before restoring and retain deployment encryption material needed for saved credentials. The backup directory is displayed; database backups are not a full machine backup.

<a id="password"></a>

## 31. Administrator password

**Controls:** Admin Password · Current password · New password · Confirm new password · Sign out · Remove password · Change password · Set password

The administrator password protects access to Oberiz. Set/change needs matching new passwords of at least eight characters; changing or removing an existing password also needs the current one. These buttons save independently from Save Settings. Sign out ends this browser session; normal sign-in lasts up to 30 days. Removing protection is a security-sensitive action and may be restricted by deployment rules. An API key is for integrations and is not your interactive administrator password.

<a id="calendar-history"></a>

## 32. Calendar, history and diagnostics

**Controls:** Calendar · Monitored only · Refresh · Activity History · Diagnostics · Refresh diagnostics

Calendar shows episodes for 14/30/45/90 days (initial 45); Monitored only starts enabled; Refresh reloads dates/status and does not search indexers. History shows the latest 200 recorded events, with details and severity; notifications opens that same page. Refresh diagnostics in Settings reads version, OS, database, configured services, indexer counts and recent errors. A configured credential is not proof of network connectivity. Copy relevant error details for support, but never share credentials, cookies or API keys.

<a id="troubleshooting"></a>

## 33. Nothing downloads: check in this order

**Controls:** Diagnostics · Automation

1) Confirm series/title, season and episode monitoring and the effective enabled profile. 2) Check air dates and real inventory availability. 3) Check optional stale-inventory pause and offline local roots. 4) Test qBittorrent and the relevant indexer. 5) Use manual search with rejected results shown; compare size, language, source, seeds and active/rejected jobs. 6) Run an automation cycle and inspect its totals and History. Rescan updates files; Update TMDB updates dates; Run Now searches: they solve different problems. A manual result alone does not prove automatic eligibility.

<a id="examples"></a>

## 34. Practical examples

Existing series with 1 of 6 episodes: first receive Cinetta inventory or rescan local folders, confirm the one available, monitor the missing episodes, review inherited profile/category, then Run Now. Follow season 2 onwards: leave season 1 unmonitored, monitor season 2 and its wanted episodes, enable following upcoming episodes and review newly created seasons. Low-traffic setup: keep metadata at 7 days and finished series at 90, use incremental Cinetta and a suitable daily search count; RSS has its own traffic. These are examples, not changes applied by this guide.
