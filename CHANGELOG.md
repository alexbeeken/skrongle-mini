# Changelog

What changed in each release, for the person running the server. Newest
first. Each release's GitHub notes are its section here. How version
numbers work is in the README, "Versions".

## 0.7.0 (2026-11-30)

Courses move between servers as a file, and every dependency is up to date.

**Nothing to back up for this one.** The database, the settings in
`/etc/skrongle/env` and the systemd unit are the same as in 0.6.0, so
`update.sh 0.6.0` goes back without taking anything with it.

- **A course can move to another server as a file.** *Download* is now in
  the settings of every course you can copy, built-in ones too, and gives one
  JSON file with the course's lessons and nothing else: no progress, no
  account. *Courses → Add a course from a file* on the other server takes
  that file (up to 25 MB) and makes a new course of your own from it. The
  file is checked as a save in the editor is; if the course would not load,
  nothing is made and the page says why.
- A course that is still being written, or whose writing stopped half way,
  no longer downloads; the course list says so.
- The Rust crates (SQLite among them) and the two third-party scripts for
  music notation and geometry are at their latest versions. Nothing looks
  different.

## 0.6.0 (2026-11-30)

A course home that says what to do next, three clearer names and one bar at the top.

**This release changes the database** (schema v9 to v10) on its first
start. Going back works with `update.sh 0.5.0`, which takes the database
back first: `down` drops the two new tables, and with them each activity's
review streak and the list of hidden activities. Passes, mastery, words and
history stay.

- **A course's home is now a list of what to do next.** *Up next* is one
  activity with a *Start* button: a lesson's Study, its Review or its Play.
  *Then* lists the three after it and *Done today* what was finished. A
  finished activity ends with *Back to* and the course's name, which opens
  the list again. A review comes back after a day, then two, then two weeks
  once it is mastered (two clean reviews), and a missed one starts over. A
  Play shows only once the day's goal is met. The eye beside an activity
  hides it; *Hidden (n)* brings it back. The five mode cards, the big goal
  ring, *Continue* and the separate "Words due" card are gone: today's
  goal, the streak and the words due are in the Progress panel beside the
  list. On the first start, lessons already passed count as studied and
  mastered, so their reviews come back in two weeks. See "The learner
  path" in the docs.

- **Three names changed.** The Guide is now **Study** (`/study`), Sprint is
  **Review** (`/review`) and the old Study mode is **Lessons** (`/lessons`,
  as before). `/guide…` and `/sprint…` redirect permanently, with their
  query strings, so bookmarks keep working. A course file's icon keys
  (`mode_guide`, `mode_sprint`, `mode_study`) keep their names; the default
  icons are now 🔁 for Review, 📖 for Study and 📚 for Lessons.

- **One bar at the top of every page of a course**: the course switcher,
  then Today, Study, Review, Play and, for an account that may use the
  tutor, Tutor. On a phone the places are a bar at the bottom of the
  screen. The bars under it lost the mode's name and the "Switch" links;
  Study's first tab is *Whole course*.

- **A flatter look.** One filled button per screen for the main action,
  outlined buttons for the rest, plain links. No gradients and no drop
  shadows on cards, and Review's screens have the same ground as the rest.
  System fonts only, as before.

- On **Courses**, each course you have started has a line about today:
  points against the goal (or "✓ today"), the day streak and the words due.
  Only the open course's button is filled.

## 0.5.0 (2026-11-23)

A shorter sign-up for Students, and *How to Use Skrongle* comes first.

**Nothing to back up for this one.** The database, the settings in
`/etc/skrongle/env` and the systemd unit are the same as in 0.4.0, so
`update.sh 0.4.0` goes back without taking anything with it.

- **A classroom box with no router and no internet.** The new guide
  [Set up a classroom box](docs/setup-classroom.md) and the script
  `deploy/classroom-install.sh` turn a Pi with Skrongle on it into its own
  Wi-Fi (a name and password you choose, the address `http://skrongle.lan`,
  any other address sent to the sign-in page), or, for a full class, give it
  a fixed name on a separate access point. The app and its settings are the
  same. How many devices the Pi's own Wi-Fi takes is not measured yet; the
  guide says to use a separate access point for a full class. Generating
  courses, the AI tutor and connecting an assistant need the internet and do
  not work in such a room.

- **Sign-up no longer asks a person's age while new accounts start as
  Student** (the default). The "I am at least 14 years old" box is gone from
  the register form and invitation links, and nothing about age is stored
  for those accounts. Set *Manage Users → Accounts → New accounts start as*
  to Teacher (or a saved preset with a permission) and the box is back,
  required as before, with `SKRONGLE_MIN_AGE`'s number. You are the one who
  knows who you invited; see "Age at sign-up" in the self-hosting guide.

- *How to Use Skrongle* is now the first of the ready-made courses on
  **Courses** and on the front page, instead of sitting between French and
  Spanish. A built-in course's `course.json` may say where it goes with
  `"order"` (lowest first); the others keep their folder order after it.

## 0.4.0 (2026-11-12)

Permissions that count, a Student default for new accounts, and a way for an
AI assistant to make courses for you.

**This release changes the database** (schema v5 to v9) on its first start.
No copy is made any more. Going back works with `update.sh 0.3.0`, which
takes the database back first; what only this version stored (connected
apps and their tokens) is dropped on the way.

**New accounts now start as a Student.** If the people you invite should
make courses, set *Manage Users → Accounts → New accounts start as* to
Teacher after updating. Existing accounts keep what they have.

**Nothing connects to your server unless you turn it on.** *Let apps
connect* on Manage Users is off after the update.

- Other pages stay responsive while a big course is saved, in the course
  editor or by an AI job: the course is checked while the database is free,
  so other people's pages no longer wait for it.
- **Connected apps are no longer locked out by their neighbours.** Ten bad
  tokens from one address used to refuse every app there for ten minutes,
  working ones included (one cloud assistant's servers, one home router). Now
  a working token is always served, only bad ones get "too many requests",
  and an app's first request without a token no longer counts as a bad one.
- The download and the installed program are smaller (about 2.5 MB less):
  the site's styles and scripts are now stored in the program once,
  compressed, instead of twice.
- A new docs page, **Connect an AI assistant**, tells people how to let Claude
  Code, Claude or ChatGPT make courses for them: what a token is, what plain
  HTTP on a home network means, the exact steps for Claude Code, and what a
  public address needs for claude.ai and ChatGPT. The FAQ and the
  self-hosting page link to it, and the *How to Use Skrongle* course has a
  lesson on it.
- **New accounts now start as a Student**, not a Teacher: they can learn, but
  cannot create courses, share them, use AI or skip levels until you raise
  them. Change what new accounts start as under *Manage Users → Accounts →
  New accounts start as* (any preset; existing accounts keep theirs, and the
  first account of a server is still the owner with everything). If you
  relied on invited people making courses, choose Teacher there.
- The **Create courses** permission now counts: an account without it (a
  Student, for example) has no *Create a course*, *Copy* or *Copy and
  translate* on its course list, and those actions are refused. It still
  learns from built-in and shared courses, and courses it already made stay
  its own to open and edit.
- The **Share courses** permission now counts: an account without it cannot
  make invitation links for its courses. Links it already made keep working
  and it can still remove them; opening someone else's link is open to
  every account.
- The **Skip levels** permission now counts. An account without it starts
  every course at the beginning: it is not asked *Where do you want to
  start?*, has no level row behind the gear on a course's card and cannot
  take the placement test. A level chosen earlier is kept; it just cannot be
  moved.
- AI is now per account. **Use the AI tutor** decides who sees and may open
  the tutor; **Use AI in courses** decides who may generate a course, use
  *Use AI* in the editor and *Copy and translate*. An account without one
  is not shown that feature, and its pages answer "Your account is not
  allowed to do this". *Hide AI features for everyone* still turns AI off
  for every account, whatever their permissions.
- Manage Users: tick several accounts (or all of them with the box in the
  table's heading), choose a preset and click **Apply to selected** to give
  it to all of them in one step, after a confirmation. The page says how
  many accounts were changed; owners and your own account are never changed
  this way.
- Manage Users has a **Progress** link on each account's row: the courses
  the account studies, how many lessons it has passed, when it last studied
  and its streak, for you and for superusers. An account with the
  **Privacy** permission (a Teacher has it, a Student does not) shows
  *Private* instead, has no progress page, and a superuser does not see its
  last sign-in. Owners are always private. Each account's profile says, in
  *Who sees what*, whether its progress is visible.
- In the Permissions dialog, a **Custom** set can be given a name (**Save as
  a preset**): it is then offered for every account, next to Student and
  Teacher. A server keeps up to 20 saved presets; they are listed under the
  accounts on Manage Users, each with **Delete**. Deleting one changes
  nobody's permissions: the accounts that had it show as Custom.
- Updating no longer copies the whole database. `update.sh` and
  `dietpi-install.sh` made a `learn.db.before-<version>` copy on every run;
  they make none now.
- Every database migration can be taken back. `update.sh <older version>`
  does it for you: the installed binary takes the database's layout back to
  the older version's before the binary is swapped (`skrongle migrate
  <schema-version>` is the command behind it). What only the newer version
  stored is dropped on the way back.
- A fresh `dietpi-install.sh` install no longer prints
  `stopping skrongle (none -> <version>)`, and a second run says
  `installing <version> again`.
- **Connected apps** (first step of letting an AI assistant make courses):
  a new switch on Manage Users, **Let apps connect**, off until you turn it
  on. With it on, an account that may create courses gets a *Connected
  apps* section on its profile, where it can **Make a token** (it asks for
  the password, the token is shown once and works for 30 days, 90 days or
  a year) and **Revoke** one. You see every account's connections on
  Manage Users and can revoke any of them. Changing a password, setting a
  temporary password and turning off an account's two-factor sign-in
  disconnect its apps. Only a token's fingerprint (SHA-256) is stored. The
  database gets two new tables (`api_grants`, `api_tokens`); going back to
  an older version drops them.
- **An MCP server for those apps** at `<your address>/mcp`: with a token
  from the profile, an AI assistant (Claude Code, Claude, ChatGPT…) can read
  the course format, list your own courses, read and check them, make a new
  course and change one's files. It goes through the same checks and limits
  as the course editor, writes all or nothing, never sees built-in courses
  or ones shared with you, and starts no AI job. Nothing answers there while
  **Let apps connect** is off. *The MCP server* in the docs says how to try
  it.
- **Apps in the cloud can sign in** (claude.ai, ChatGPT and others): with
  **Let apps connect** on and `SKRONGLE_PUBLIC_URL` set to your HTTPS
  address, such an app asks to connect and the person sees a page naming
  the app and where the answer goes, picks courses and how long, and
  clicks **Allow**. The connection then shows under Connected apps like a
  token made by hand. Without `SKRONGLE_PUBLIC_URL` none of this answers.
  Signed out, the sign-in page (and the two-factor code page) says which
  app is waiting and where its answer goes, before a password is typed.
  If any of an app's refresh tokens is ever used again, the latest or one
  from many refreshes back, the connection ends, as it could have been
  stolen: an app that retries a refresh after losing the answer is
  disconnected too, and the person connects it again.
  Behind a path such as `/skrongle`, *Self-hosting* has two optional proxy
  lines for apps that look only at the site's root. The database gets two
  new tables (`oauth_clients`, `oauth_codes`) and a column on `api_grants`
  (`refresh_family_hash`, the hash of the part every refresh token of a
  connection shares); going back drops them.
- Connected apps, after a security review: the **Connected apps** card on
  Manage Users now says how many apps registered and how many tokens were
  issued in the last day, so a flood or a stolen token shows (the token
  count starts from zero when the server restarts). `skrongle doctor` has
  a *connected apps* line: whether apps may connect, how many connections
  and registered apps there are, and a warning when they may connect over
  plain `http://` on an address that is not a home network's. A new docs
  page, *Security: connected apps* (under Self-hosting), lists what can go
  wrong, what stops it and the risks left. An app's or a token's name can no
  longer hold invisible or text-direction characters, and a token or a
  connection limited to courses that are no longer yours is refused instead
  of reaching all of them.

**What to do:** nothing to update. The update script no longer leaves a copy
of the database behind, so if you relied on those as backups, make your own
before an update (`dietpi-backup`, or copy `learn.db` and `learn.db.key`
with the service stopped). The `learn.db.before-*` files from earlier
updates are yours to delete. Going back from this version to 0.3.0 works
with `update.sh 0.3.0`; going back from 0.3.0 to an older one still needs
the copy that update made.

## 0.3.0 (2026-11-11)

Room for a class, a tutorial course, and fixes for the DietPi installer.

**This release changes the database** (schema v3 to v5) on its first start.
`update.sh` copies it aside first as `learn.db.before-0.3.0`. Version 0.2.1
cannot open the database afterwards, so going back means putting that copy
back. Nothing else to change on your side.

- Groundwork for per-account permissions: every account now has a stored
  set of permissions (Student and Teacher are the built-in presets). Every
  existing and new account gets the Teacher set, which is everything an
  account could do before, so nothing changes on screen yet.
- Manage Users has a **Permissions** column and, on each account's row, a
  **Permissions** dialog: choose Student, Teacher or Custom (a switch for
  each of the seven permissions). An account given **Superuser** gets Manage
  Users in its menu and sees only the accounts there; invitation links, the
  AI keys, temporary passwords, two-factor off and Make owner stay the
  owner's. The permissions are stored and shown; they do not limit anything
  else yet.
- `uninstall.sh --purge` left the data behind on a DietPi install: it said
  "removed, and its data with it" while `/mnt/dietpi_userdata/skrongle` (the
  database and its key) stayed, so installing again brought the old accounts
  back. It now removes that folder too. When the settings put the database
  in a folder the script does not know, it says at the end that the database
  is not removed, instead of saying the data is gone.
- A plain `uninstall.sh` ended by telling you to run `uninstall.sh --purge`
  to delete the data, a script it had just removed with `/opt/skrongle`. It
  now ends with the `rm -rf` line for the folders it kept.
- `dietpi-install.sh` ends with the owner link again, in a short block of its
  own. On a fresh DietPi it used to end with "is up: open http://..." and no
  link, because the command that makes the link could not read the service's
  settings there. The link now has the machine's IP address, not
  `<hostname>.local`, which a fresh DietPi does not answer to; with
  `SKRONGLE_PUBLIC_URL` set it starts with that. If the link cannot be made,
  the script says why.
- Making your own account, the owner's, no longer asks you to tick "I am
  at least 14 years old". The people you invite are still asked, and
  `SKRONGLE_MIN_AGE` works as before.
- When writing a course stops because of the AI provider (a rejected key, no
  credit left, a busy provider), the explanation and next step now appear in
  your language, as do the headings of the progress window. They were English
  only. The reason is kept with the course, so it no longer depends on the
  provider's wording.
- A Skrongle mini now holds up to 50 accounts, up from 8, so a class fits.
  It takes 128 connections at once, up from 32. Nothing to change on your
  side. A full class using it at the same moment has not been measured on a
  Pi Zero 2 W yet; if yours is slow or runs out of memory with many
  learners at once, please open an issue with what `skrongle doctor` prints.
- Study mode: after you pass a lesson's two-question check, **Next lesson**
  sits beside *Recommended practice* and *Back to the lessons*.
- A new ready-made course, *How to Use Skrongle*: 19 short lessons on the
  app itself (the ways to study, making and sharing courses, AI keys and
  the AI features, your profile, two-factor sign-in and the owner's page).
  It is in English.

## 0.2.1 (2026-11-09)

A sign-in fix and a lighter server. Nothing to change on your side.

- `update.sh` runs from a copy of itself, so replacing `/opt/skrongle` no
  longer disturbs the script doing the replacing. Updating 0.1.2 to 0.2.0
  ended with `Syntax error: ")" unexpected` after the service was already
  running the new version; that line was harmless. Updating 0.2.0 to this
  release may show it one last time, because the script that runs is the
  installed 0.2.0 one.
- Sign-in could be blocked for everyone: about 64 wrong sign-ins with
  made-up addresses filled a rate-limit table, and then no account that was
  not already in it could sign in for up to 15 minutes. Made-up addresses no
  longer take a place there, and the per-address tables make room for a new
  address instead of refusing it.
- Lighter on the Pi. A course in memory holds each lesson's page once, not
  three times. The first page after a start no longer reads every built-in
  script and style to fingerprint it. Saving in the course editor no longer
  holds up other people's pages while the course is checked. The bundled
  SQLite leaves out the full-text and R-tree modules nothing used.
- The database's query statistics are refreshed after a start and in the
  hourly housekeeping (`PRAGMA optimize`).
- Course generation with an Anthropic key sends the course format reference
  in a way the provider can cache, so the lessons after the first cost less
  input.

**What to do:** nothing.

**Back up:** nothing new.

## 0.2.0 (2026-11-09)

A release for every Raspberry Pi, and a safer install.

- **32-bit Raspberry Pi builds.** Two new tarballs beside `aarch64` and
  `x86_64`: `armv7l` (Pi 2 and newer on the 32-bit OS) and `armv6l` (Pi 1,
  Zero and Zero W). The install commands pick the right one from `uname -m`.
  The ARMv6 boards have one slow core: expect sign-in to take a while there.
- **Default port 7576**, not 8080, for new installs: 8080 is taken on many
  home servers. An existing install keeps 8080 (below).
- **The service no longer restarts forever** on a database that a newer
  build has upgraded. The server exits with status 78 and the unit leaves it
  stopped, with one line in the log naming the file.
- **`skrongle owner-link`** prints the first-run owner link on demand, and
  **`skrongle doctor --service`** reads the installed unit's settings and
  checks them (`doctor --env-file FILE` still works). Both take `--service`
  to read the unit that is installed.
- **`uninstall.sh`** ships in the tarball: it removes the service and the
  program and keeps the data unless you pass `--purge`. The guide has an
  Uninstalling section.
- **One setup guide**: [Set up Skrongle on a new Raspberry Pi](docs/setup-home-wifi.md)
  is the single beginner path; the self-hosting reference lists what a
  release contains, its asset names, and a unit variant for a static system
  user.
- **Faster pages on small boards**: the course view is built once per course,
  lesson vocabulary is normalised once at load, and group titles come from
  an index. Nothing changes on screen.
- For maintainers: this changelog is the release notes, a version policy in
  the README, `scripts/release-check.sh`, clippy at zero warnings in CI, and
  a release-QA rig (`scripts/release-qa`) that checks every architecture's
  tarball in a container of that architecture.

This is a minor release because the systemd unit changes (the port and the
restart rule). The database layout does not change: schema v3, as in 0.1.2.

**What to do:** update as usual: `sudo /opt/skrongle/update.sh`. Your
install stays on port 8080, because `update.sh` does not replace the unit
in `/etc/systemd/system` and the old unit says 8080. To take the new unit
(port 7576 and the restart rule): copy `/opt/skrongle/skrongle.service` to
`/etc/systemd/system/`, run `sudo systemctl daemon-reload && sudo systemctl
restart skrongle`, then change the port in `SKRONGLE_PUBLIC_URL` in
`/etc/skrongle/env` and in anything else that points at 8080 (a bookmark,
`tailscale serve`, a proxy). To take the new unit and keep 8080, add
`SKRONGLE_BIND=0.0.0.0:8080` to `/etc/skrongle/env` first. Details under
"Updating" in `docs/self-hosting.md`.

**Back up:** nothing new. `update.sh` copies the database to
`learn.db.before-0.2.0` first, as always.

## 0.1.2 (2026-11-04)

- Sharing a course is by invitation link, not by e-mail address. The Share
  dialog makes a link with an optional name, so you can tell links apart.
  The list shows each link's name, whether it was opened and by whom, and
  removes a link when you remove it.
- The database layout changes (schema v3). Links shared by e-mail keep
  working, and their address becomes their name.
- This is a patch release that changes the database layout. The version
  policy in the README does not allow that for a patch, so it is a one-off.

**What to do:** update as usual. `update.sh` copies the database to
`learn.db.before-0.1.2` first.

**Back up:** keep `learn.db.before-0.1.2`. Version 0.1.1 refuses a database
this release has upgraded, so going back needs that copy. Stop the service,
copy it over `learn.db` (and delete `learn.db-wal` and `learn.db-shm` beside
it), then run `sudo /opt/skrongle/update.sh 0.1.1`.

## 0.1.1 (2026-11-04)

The first release. It ships the server for 64-bit Raspberry Pi
(`aarch64`) and 64-bit PC Linux (`x86_64`) as one tarball, with the systemd
unit and `update.sh`.

- Skrongle Cash and its shop are removed (schema v2).
- A database from a build before the 1.0 schema is not upgraded. The server
  stops and says so; start from a fresh one.

**What to do:** a new install follows the setup guide.

**Back up:** `learn.db` and `learn.db.key` in `/var/lib/skrongle`, together.
