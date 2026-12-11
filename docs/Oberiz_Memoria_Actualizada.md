# Oberiz — Project memory

## v1.0.14 publication authorized — December 11, 2026

User authorized a new GitHub release containing the local six-language user guide and light-theme completion. Backend/frontend manifests and lockfiles are 1.0.14; release notes and generated English guide are updated. Publish main and the new v1.0.14 tag through the existing verified packaging workflow. Remote deployment remains user-managed.

## v1.0.7 publication authorized — October 19, 2026

User explicitly requested version bump, documentation update and GitHub release.
Publish daily randomized scheduling and its restart-persistence checkbox as 1.0.7.
This supersedes prior local-only notes for these changes. Keep public text English,
leave previous tags untouched and regenerate packages via GitHub Actions. No
remote installation, restart, tracker configuration change or detection-evasion
claim. Queries, matching, sessions and download routing remain unchanged.

Verification for publication: 140 backend tests passed; one optional live test
ignored. Formatting and strict all-target/all-feature Clippy passed. All five
frontend suites and production build passed. OSV checked 250 active dependency
versions with no advisories; npm reported zero vulnerabilities. Build retains
the existing frontend chunk-size advisory (not an error).

## Local daily randomized scheduling settings — October 19, 2026

Supersedes the fixed-interval local schedule below. Settings → Automation now
offers 1–24 search cycles per local calendar day and a default-on "Keep schedule
after restart" checkbox. Each day's plan picks one random time in the middle
half of each equal daily window, keeping cycles separated. Civil-day boundaries
use the server timezone, including DST. Plans are stored and consumed before
network work, preserved across restarts by default, and regenerated after a
restart only when that checkbox is off. Regeneration does not search immediately.
Missed cycles are not replayed; a long-running cycle may consume later missed
slots. Manual/on-add searches are additional and are not a daily request cap.
Daily count changes replace the plan. Existing interval settings remain readable
for compatibility and derive the initial daily count (360 minutes → 4/day).
Updated six-language UI and validation before writes. No new dependency, version
bump, publication, remote change, or tracker configuration change. Random timing
does not conceal automation or make it allowed on DivTeam; keep it disabled there.

## Local restart-safe automation schedule — October 19, 2026

User authorized persisting the automation deadline after discovering that power
outages restarted searches immediately despite a 360-minute interval. Store the
next execution and interval in SQLite settings, reserve the following execution
before any automatic-cycle network work, and reset the wait after completion.
Startup with no saved deadline waits one configured interval. Repeated restarts
preserve the same deadline; long outages allow one due cycle, not catch-up bursts.
Interval changes start a new wait. Explicit Run Now remains immediate but reserves
the subsequent automatic run. On-add single-title searches remain unchanged.
The scheduler checks its saved deadline/settings every 30 seconds; it does not
query trackers during these checks. A failed schedule write skips automatic work.
No publication, version bump, remote installation, or DivTeam configuration change.

## v1.0.6 publication authorized — October 19, 2026

User requests a version bump and GitHub publication for remote testing. Publish
the requested-season and cached-inventory binding fixes as v1.0.6, with English
public notes and generated packages. This supersedes earlier local-only notes
for these changes only. Do not modify existing release tags, deploy remotely,
restart services, or claim the separate scheduler incident is resolved.

Release verification: 138 backend tests passed and one optional live test was
ignored. All five frontend regression suites and production build passed.
Formatting passed; release CI repeats checks before publishing packages.

## Cached inventory binding fix — October 19, 2026

Reproduced the inventory-before-series acceptance bug with an in-memory fixture.
Previously cached unmanaged episode identities were never rebound when TMDB later
created the managed series/episode rows; an unchanged incremental heartbeat did
not redeliver them, while a full report did. Added local cached-series binding
after metadata synchronization and before automated acquisition in Cinetta mode.
This creates availability links without accessing NAS paths, requesting a sync,
refreshing inventory timestamps, or overwriting existing file quality records.
Legacy compact identities lack quality metadata and remain unknown-quality.

The configured 360-minute automation interval runs searches, not a fresh Cinetta
scan. The binding step was absent from that path; it is now included. The
scheduler sleeps the interval after a cycle completes. Remote overnight scheduler
execution/interruption remains unverified without fresh authenticated status or
runtime logs; do not claim it was transient or that a scheduler crash was proved.
No deployment, service restart, GitHub publication, or version bump performed.

## Local automation diagnosis — October 19, 2026

Remote read-only inspection previously confirmed Reina roja (id 21) has six
monitored missing episodes, Series 1080p permits packs/complete series, DivTeam
and XBytes are not RSS-only, and stale-inventory acquisition pause is disabled.
Automation status showed running=false with 11/37 items completed and current
item Reina roja. This proves incomplete progress bookkeeping, not its cause.
Do not report an indexer/profile/inventory cause as confirmed from those facts.

A new isolated workflow diagnostic successfully runs the actual automation cycle:
six aired missing Reina roja S02 episodes, simulated HTML indexer returning the
same pack-title format, and a fake download client. Full-series attempt falls
through to S02 and exactly one simulated grab succeeds. No user data or real
tracker/download client is used. The basic full-series-to-season-pack path does
not reproduce the remote failure. Scheduler task failure recovery and missing
durable interruption diagnostics remain code-level weaknesses, not a confirmed
root cause of the remote incident. No production fix or deployment performed.

## Local requested-season correction — October 19, 2026

Accepting explicit seasons plus future seasons incorrectly converted the selected
seasons into future-only episodes, excluding already-aired episodes. Preserve
explicit episode selections and let newly discovered episodes inherit full-season
monitoring, without overriding manual episode exclusions. Future-only tracking
outside the explicit seasons remains unchanged. Inventory availability is not
reset: a season with one of six episodes present retains one available and five
missing. Existing quality-upgrade and season-pack policies remain unchanged.
Regression fixtures use an in-memory database only. No installed database repair,
service restart, GitHub publication, or release change is included in this fix.

Verification: 136 backend unit tests passed, one optional live test ignored;
formatting and strict all-target/all-feature Clippy passed. The restricted test
run could not use loopback sockets/temporary ACLs; rerunning with the required
permissions passed. No real integration calls were needed for regression tests.

## v1.0.5 search rebuild authorized — October 17, 2026

The user explicitly requested republishing v1.0.5 with the search-variant fix.
This supersedes the local-only publication restriction below for these changes.
Keep version 1.0.5, replace only its existing tag, and regenerate release packages
through GitHub Actions. Public release notes remain English. No installed-service
deployment, development backend restart, or qBittorrent restart is included.

## Search variants — local follow-up, October 17, 2026

Live read-only diagnosis against the user-authorized development instance and
XBytes confirmed that `El cuervo: Salvación 2000` returned no results, whereas
both `El cuervo Salvacion 2000` and `El cuervo Salvación 2000` returned the same
WEB-DL release. The colon, not the accent, was isolated as the search difference.

The user explicitly requested both spellings even if the first returns results,
so better releases from the second spelling are not missed. Cardigann now merges
original and punctuation-normalized queries before existing profile scoring.
Unchanged spellings make one query. Unicode accents, years and episode markers
are retained; punctuation becomes spaces. Each spelling retains the existing
empty-result-only year fallback; original-language fallback remains empty-only.
Extra query is paced, results deduplicated by details/download URL (or title and
size when URLs are absent), and additional-query errors preserve original hits.
Title/year/quality acceptance rules are unchanged. Five simulated HTTP/regression
tests passed. No settings, private definition or user torrents changed; no GitHub
publication, release/tag change or installed-service restart requested.

Final verification: 134 backend unit tests passed, one optional live test ignored;
formatting and strict Clippy passed. The running development backend has not been
restarted, so it needs rebuilding/restarting before a live search uses this code.

## v1.0.5 publication authorized — October 17, 2026

User explicitly requests publishing Oberiz as v1.0.5. Product versions, README,
Compose, OpenAPI, workflow default and English release notes are updated.
Includes persistent metadata caching, configurable intervals and the incremental
inventory receiver. Cinetta sender sources remain separate and are not published
from this repository. Older senders remain supported; incremental transport needs
the updated sender. No installed-service deployment or qBittorrent restart.
The local-only restriction in earlier October 17 notes is superseded for this
Oberiz publication only. New tag v1.0.5; existing v1.0.4 is not moved again.

Prepublication dependency check discovered RUSTSEC-2026-0367/0368/0369 for zip
0.6.6. Oberiz does not use the affected automatic extract/permission APIs, but
the dependency was upgraded to 9.0.4 and tests adapted to its filename API.
New dependency MSRVs require Rust 1.94 (sqlx 0.9), so the Docker builder is pinned to Rust 1.98.
OSV rechecked 250 active versions with no advisories; npm reports zero vulnerabilities.

Final v1.0.5 local verification after the ZIP upgrade: 129 unit tests passed,
one optional live test ignored, two migration tests passed, strict Clippy and
formatting passed. All five frontend suites and the production build passed.
New annotated v1.0.5 publication triggers full Windows/Linux/Docker release
generation; generated installers must not be considered ready until that
workflow completes successfully. Existing installed services are not updated.

## Configurable caching and incremental inventory — October 17, 2026

User authorized local implementation in Oberiz and Cinetta. Defaults: metadata
7 days, ended/canceled series 90 days, periodic inventory check 1 hour, full
reconciliation 7 days; all editable in Settings and validated before saving.
Persistent bounded compact metadata cache, single-flight provider fetches, stale
fallback warning. Cinetta reuses existing collection data and sends changed paths
with acknowledged revision checkpoints; unchanged checks are small heartbeats.
Mismatches trigger full reconciliation, offline/empty-root safeguards remain.
See [implementation and limits](Oberiz_Incremental_Inventory.md). Local sources in
both projects changed; mobile sources untouched. Not published, no version/tag
change and no installed-service or qBittorrent restart. Local computations still
walk the selected scope and the sender still verifies files; do not claim that
incremental transport removes all local work or NAS checks.

Verification: 129 unit tests passed (one optional live test ignored), two migration
tests, strict Clippy and formatting; five frontend suites and build passed.
Cinetta: 18 inventory/delta tests passed, with synthetic files and loopback HTTP.
First-use cache filling remains network-bound; no production performance or
real NAS benchmark is claimed. Both source trees are left locally modified.

## v1.0.4 rebuild authorized — October 16, 2026

Execution confirmed: code commit `3a1377c` pushed to main, annotated v1.0.4 tag
updated atomically with an expected-old-value lease. GitHub started
[release rebuild 38942564841](https://github.com/anjelohe/Oberiz/actions/runs/38942564841)
and [CI 38942564996](https://github.com/anjelohe/Oberiz/actions/runs/38942564996),
both in progress at verification. The existing release carries an English rebuild
notice until the workflow replaces its assets and release notes. No installer
completion or local deployment is claimed. This receipt is a documentation-only
follow-up on main; it does not move the release tag again.

The user explicitly requests republishing the shared-inventory changes as the
existing v1.0.4, updating memory and project documentation. This supersedes the
local-only publication restriction below. Commit the changes, move only the
v1.0.4 tag with an expected-old-value check, and trigger the full release workflow
to regenerate Windows/Linux/Docker distributions. Do not rewrite main history,
delete older releases, deploy the installed service, or restart qBittorrent.
Release notes remain English. Until the workflow completes, existing downloadable
assets are from the previous build and must not be described as regenerated.

## Shared received inventory — local change after v1.0.4, October 16, 2026

User requests one integration key, reusing Cinetta's existing inventory PUT.
Missing reports no longer require a Cinetta URL or library:read token and never
query Cinetta. Settings fields and backend credentials removed; migration 0024
deletes obsolete connection settings and adds an independent normalized received
inventory cache, including unmanaged titles. No titles, requests or downloads
are created for these entries. Additive/offline/empty-root protections retained.
Refresh uses the last accepted cache and shows receipt time. First use after
upgrade requires the next normal inventory submission; old managed-title records
cannot reconstruct previously ignored content. TMDB remains the metadata source.
External report endpoints still use the existing Oberiz key with opt-in permission.
No new release, tag, push, installed-service deployment or qBittorrent restart is
authorized by this local implementation request. Historical sections below
describe the original two-direction v1.0.4 integration, superseded by this change.

Verification: 125 unit tests passed, one ignored; two migration tests passed;
five frontend suites and build passed; Rust formatting and strict Clippy passed.
Regression coverage verifies no outbound Cinetta inventory requests, no second-key
settings, unmanaged identity retention, multi-episode coverage, offline retention,
confirmed omission and reidentification without creating managed titles or jobs.

## English public documentation — October 16, 2026

The user requests English throughout the public GitHub repository. Translate documentation, repository metadata, and release notes without changing application localization, protocol identifiers, release tags, or installers. Retain historical filenames to preserve links. The v1.0.4 release notes were already translated in commit `5bcef71`; this pass covers the remaining documentation and older releases.

Repository description and all five release bodies were updated in English,
preserving each release's five assets and existing changelog links. Twenty Markdown
documents were checked for local links and balanced code fences. No issues/PRs
were returned by the repository issue listing; the wiki remote was not available.
The package-list API returned 403 because the credential lacks read:packages;
package-page descriptions were therefore not verified or changed. No code,
application language, upstream indexer definition, old commit, or release tag is
rewritten by this documentation pass.

## Confirmed delivery — October 16, 2026

- Code and documentation uploaded to `anjelohe/Oberiz`, branch `main`, commit `ca0d1d3` (`Release v1.0.4: missing reports, interface refresh and security hardening`).
- Annotated tag `v1.0.4` pushed atomically with main.
- GitHub confirmed CI and installer-build startup. The original delivery check recorded both as running: [CI](https://github.com/anjelohe/Oberiz/actions/runs/38929148251) and [installers](https://github.com/anjelohe/Oberiz/actions/runs/38929148331). The release was later confirmed available with five assets when its notes were translated.
- Local verification: 124 unit tests passed, one ignored; two migration tests; five frontend suites, frontend build, formatting, and Clippy. OSV checked 252 active versions without advisories; npm reported no vulnerabilities.
- Includes subsequent indexer-catalog changes and the final review's four corrections, in addition to missing content reports, visual changes, and security hardening documented below.
- No local installation update or qBittorrent restart. Measuring real memory consumption is pending: tests do not establish that this symptom has been resolved. Initial password setup over the network is unchanged.
- Post-delivery annotations were initially local and were not part of the tagged commit. Later documentation-only commits do not move or overwrite v1.0.4.

## Authorized follow-up closure — v1.0.4, October 16, 2026

The user authorized correcting four findings and publishing. Fixed: DNS pinning for authenticated aliases and manual login validation; incremental metadata consumption; retention of the current scope's latest valid report during eviction; overflow-safe episode ranges with bounded expansion. Blocking notes below are historical. Initial password setup over the network is unchanged. No service deployment or qBittorrent restart; real memory behavior remains to be observed.

Final verification: 124 passing unit tests (one ignored), two migration tests, five frontend suites and compilation, formatting, and Clippy. OSV: 252 active versions without advisories; npm: zero vulnerabilities. Main and v1.0.4 publication authorized; installers are built by GitHub Actions, not the local machine.

## Post-security review — October 16, 2026 (historical)

New changes were reviewed without modifying their code. Publication was held for four regressions: DNS pinning/login-alias validation, metadata preloading without a cumulative bound, eviction of the current scope's last valid report, and episode-range overflow. See the audit findings. At that stage, 120 unit tests, frontend, formatting, and Clippy passed but did not cover these cases. No commit, tag, or push had yet been created. This state was superseded by the closure above.

## Security and qBittorrent — publication authorized October 16, 2026

After stopping publication and completing the audit, the user authorized v1.0.4 publication. Requested fixes: reused qBittorrent HTTP sessions, serialized renewal and hash-filtered queries, and non-overlapping UI polling. Torrent contents and qBittorrent preferences are unchanged. Stronger IP/redirect filtering; memory/file/report/login-attempt quotas; absolute Windows-tool paths; sanitized errors. Restore preserves current security identity and connections, revoking sessions as before. UI confirmation updated in six languages.

INITIAL PASSWORD SETUP remains available OVER THE NETWORK, as explicitly requested. Push code and v1.0.4 to rebuild on GitHub; do not update the installed service or restart qBittorrent. See [audit and local closure](Oberiz_Auditoria_Seguridad_2026-10-16.md). Real memory consumption remains unmeasured, and old sessions may persist until expiration. Do not restart qBittorrent automatically.

## Version 1.0.4 — October 16, 2026

The user approved publishing the locally tested missing reports and visual changes. Versions are synchronized across frontend, backend, OpenAPI, Compose, and workflow. See [release notes](releases/v1.0.4.md).

Approved design: borderless cards in all themes, SVG navigation, Middle as the default only for new installations, custom favicon, aligned header, and content 20 px higher than the previous design. Dashboard shows three downloads up to 1920 px and four above, aligned columns, uniform buttons, and a white circled plus in Add content. Publication does not require restarting the local service or modifying private data. Attachments, backups, and credentials stay out of Git.

## Missing reports — included in 1.0.4, October 16, 2026

Engine, jobs, and endpoints are implemented separately from library, requests, and downloads. Cinetta library:read inventory and TMDB metadata, with dates on or before today UTC. Entry points in Movies, Series, and individual titles; connection and opt-in external permission in Settings. See [contract and local test](Oberiz_Faltantes_Contrato.md). Included in 1.0.4; the local installation is not deployed automatically.

## Agreed adjustments — October 15, 2026 · v1.0.3

Initial password configurable remotely without requiring loopback; configure on a trusted network. Manual torrent deletion has an unchecked file-deletion checkbox and persistent warning; automatic actions preserve data. Pausing for absent/stale Cinetta inventory is optional and disabled by default, including upgrades. Sidebar uses package.json version rather than a stale literal. These adjustments supersede the v1.0.2 restrictions below.

## Architecture change — October 15, 2026 · v1.0.2

The architecture is documented in [Simplified storage](Oberiz_Almacenamiento_Simplificado.md). Removed direct importing, copying/hardlinks/moving, and SMB connections. Selectable inventory: Cinetta API or read-only local scans, without automatic switching after disconnection. Last-report date and a hold on new acquisitions without Cinetta inventory less than 24 hours old were introduced in this version.

Optional renaming exclusively through qBittorrent, disabled by default with new consent independent of legacy import settings. SQLite stores the `.torrent`, hash, destination, and journal; recovery starts stopped with recheck and no automatic start. Legacy history preserved; legacy recovery remains manual. No changes to the NAS, real torrents, active installation, or Cinetta repository.

The sender exists in `cinetta/src/services/oberizInventory*.js`; the earlier Rust-only review was incomplete. Its 11 synthetic tests passed.

Real qBittorrent 5.2.3 with an isolated profile passed renaming, export/hash, stopped recovery, and recheck. Testing discovered that its API can overwrite unrelated files; a remote directory check through qBittorrent was added and tested, blocking occupied destinations and failing safely when unavailable. There is no atomic guarantee against other writers.

The following sections describe the earlier published state, not the new workflow.

Historical product version at this point: **1.0.3**. The description below starts with the first **1.0.0** release; October 15 changes are summarized above. Publication does not automatically update existing installations.

## Purpose and architecture

Self-hosted movie/series automation server: TMDB/TVDB metadata, Cardigann indexers, quality/language profiles, search, RSS, qBittorrent, importing, real library, calendar, history, and request API.

Rust/Axum/SQLite backend and React/TypeScript frontend. Windows distribution (portable and service installer), Linux, and Docker. SQLite migrations are retained to protect existing data; resetting repository history does not reset user databases or libraries.

## Included features in the historical foundation

- Movies, series, seasons, and episodes with monitoring and inherited profiles.
- Multi-disk library: independent folders, multiple selection, qBittorrent categories, and path mappings.
- Configurable pre-search, manual, and periodic scanning. Existing files are unchanged; availability survives inaccessible disks and duplicate downloads are avoided.
- Incomplete/up-to-date/complete season states; persistent upcoming-episode tracking independent of future seasons. API availability and counts.
- Responsive Dashboard with movies, series/episodes, downloads, indexers, and queue. Middle uses orange controls and blue monitoring indicators.
- Settings organized into nine rows: appearance/support/diagnostics; RSS/qBittorrent/sharing policies; TMDB/TVDB/automation; imports/naming; paths; library; maintenance/API; backups; password.
- Combined download filters for tracker, category, tag, state, and text.
- Web YAML import: validation, 512 KiB limit, safe writes, confirmed replacement, and preserved credentials. New definitions are not automatically enabled.
- Cardigann `:contains` applies text conditions; invalid selectors are not broadened by stripping restrictions. Numeric CSS escapes and relative `:has` combined with `:contains` are not interpreted.
- Consistent scoring for discovered/imported movies, with cutoff and improvement margin respected by RSS.
- Hardlink/copy/move import, renaming, transfer records, reseeding, and seeding policies. Do not move a file still being seeded without considering torrent consequences.
- Six languages: Spanish, English, French, German, Italian, and European Portuguese.

## Historical SMB and permissions

Optional native Windows SMB connections: machine DPAPI credentials, picker shares, UNC paths, and restoration at application/service startup. Independent of NAS brand and Cinetta. No drive-letter assignment, forced disconnections, or SMB1.

Without SMB configuration, existing access, permissions, and paths remain; the picker still opens disks/shares. The service does not inherit drives connected in another Windows session. NAS accounts retain their actual permissions: no read-only account is required or automatically configured. Linux/Docker uses OS SMB mounts.

Saved shares remain visible offline; opening them may fail. An offline NAS does not block startup indefinitely. Moving machines requires reentering credentials. The API does not return passwords or encrypted blobs. See [SMB](Oberiz_SMB.md).

## Integrations

Public API v1 with API keys, idempotency, profiles, selected seasons, and monitoring. Cinetta must consume real availability and distinguish upcoming episodes from future seasons. Its UI changes belong to its repository, not the Oberiz package. Optional Overseerr compatibility.

qBittorrent categories and states are preserved during scanning. Mappings remain necessary in this historical workflow when reported paths differ from those accessible to Oberiz.

## Historical verification and limitations

87 unit tests and one migration test passed; optional live-storage test excluded from CI. Clippy, formatting, frontend build, filters, and language coverage verified.

The RSS → simulated download → import → rescan → upgrade cycle uses temporary SQLite, local HTTP RSS, and a simulated client, including failure/recovery cases. DPAPI encryption, corrupt-data rejection, secret-free responses, listing without NAS access, and saved-credential removal were checked.

An optional real-code move probe between two SMB shares verified content and removed temporary files without changing existing content. It ran interactively and does not prove LocalSystem permissions. NAS authentication from the service requires credential configuration and operational verification. No real content downloads were part of automated tests.

Build dependencies remain locked in Cargo.lock/package-lock.json. Dependabot configuration is retained with version-update PRs paused; protections and functional dependencies are not removed.

## Local light-theme review — December 11, 2026

Completed light-only overrides for indexer dialogs/catalogues, profile controls, login, search results, downloads and auxiliary surfaces. Neutral light backgrounds replace remaining dark surfaces; status colors and brand artwork remain meaningful. Dark and middle themes keep their existing styles. No version bump or publication is included.

Verification: production frontend build and all six frontend test scripts passed. A standalone gallery using real component classes and synthetic data was visually checked in light, middle and dark themes without connecting to the backend. This is component-level verification, not a live check of every application screen. The documentation index contained topic guides; the local user guide described below now supplements them.

## Local user guide — December 11, 2026

Added header question-mark access to Help, with 34 searchable chapters in English, Spanish, French, German, Italian and Portuguese, following the interface language. Covers configuration, controls, defaults, monitoring, profiles, indexers, inventory, automation/RSS, reports, downloads, naming/recovery, sharing policies, integrations, backups and troubleshooting. Examples explicitly distinguish inventory refresh, metadata refresh and title acquisition.

The guide is bundled locally and loaded on demand, makes no external requests, renders escaped text, supports keyboard navigation and printing all chapters. The English GitHub-ready User_Guide.md is generated from the same multilingual JSON source. CI/release checks reject stale generated documentation, missing languages or changed protocol/template tokens. No new dependencies, version bump, publication or live-library changes are included. Visual verification used an isolated component fixture, including six language switches, accent-insensitive search, no-results state, chapter navigation, three themes and a 390-pixel viewport.
