# Changelog

What changed in each release of **PolishCast**, the screen recorder that turns
a take into a polished video: smooth cursor, zoom on clicks, background and
rounded corners.

The public version of this page — with the download for each release — lives at
<https://mayorana.ch/en/apps/polishcast/releases>. It is generated from this
file by `scripts/changelog_to_json.py`, so this file is the only place a release
note is written.

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versioning: [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Each heading is dated on the day its tag was pushed. Releases that carried only
build or packaging work say so rather than being hidden: the version numbers a
user sees in the update prompt should all be accounted for.

## [0.1.79] - 2026-12-25

### Changed

- Build and packaging only — no user-visible change.

## [0.1.78] - 2026-12-18

### Fixed

- PolishCast Pro used only from Claude: the MCP server now checks the licence with
  api0 when it starts (at most once a day), so a Pro plan unlocks every export
  without the window having been opened first.

## [0.1.77] - 2026-12-14

### Changed

- Build and packaging only — no user-visible change.

## [0.1.76] - 2026-12-14

### Changed

- The MCP window now adds PolishCast to Cursor and Hermes too, beside ChatGPT
  (through Codex), Claude and Claude Code, and says why Grok Bot can't reach
  it: Grok Bot runs on a computer of its own in the cloud. VS Code is no
  longer listed.

## [0.1.75] - 2026-12-03

### Fixed

- When PolishCast restarts itself after it stops responding, it now waits until
  any export, transcription, video import or file shrinking has finished.
- On Windows, that restart no longer risks leaving PolishCast closed.

## [0.1.74] - 2026-12-03

### Added

- A new toggle in Settings lets you turn the microphone on or off before you
  record. Turn it off to keep room noise out of your take.

## [0.1.73] - 2026-12-02

### Fixed

- If the app ever freezes while hidden in the menu bar, it now restarts itself
  automatically after 45 seconds of silence. Error messages for folder creation
  or recording failures also show the window so you can see them.

## [0.1.72] - 2026-11-25

### Added

- When an MP4 export finishes, a popup shows where the video was saved, with
  its full path, and buttons to show it in Finder (Explorer on Windows) or
  play it right away.

## [0.1.71] - 2026-11-24

### Changed

- The MCP window now connects PolishCast for you. For Claude Desktop, Claude
  Code, Codex and VS Code it shows whether PolishCast is installed there and
  running, with Install, Update and Uninstall buttons, and a Test that starts
  the server and counts its tools. Before, you copied commands and edited
  Claude's config file yourself; those steps are still there, under By hand.
- Claude Desktop undoes a change made to its settings while it is open:
  PolishCast waits for you to quit it, then installs.

## [0.1.70] - 2026-11-17

### Changed

- Build and packaging only — no user-visible change.

## [0.1.69] - 2026-11-16

### Added

- PolishCast is now also published as an .msi for IT departments, to deploy
  with Intune, Group Policy or SCCM: `msiexec /i polishcast.msi ALLUSERS=1 /qn`
  installs it for every user. Double-clicked, it installs for you alone with no
  admin prompt, and it replaces an install made with polishcast-setup.exe.
- IT departments can manage PolishCast on Windows with Group Policy or Intune:
  turn off the update check, self-update or usage statistics, and set
  the licence number for every user, under
  `HKLM\SOFTWARE\Policies\Mayorana\PolishCast`.

### Fixed

- Installing over an existing PolishCast on Windows no longer gets stuck on
  "Setup was unable to automatically close all applications". Setup now closes
  PolishCast and its helper processes itself before replacing it.

## [0.1.68] - 2026-11-16

### Changed

- ffmpeg is now pinned: each PolishCast release names the exact build it
  downloads and the checksum that file must have, and refuses any other file.
  Until now PolishCast took whatever build was newest, checked against a
  checksum from the same server, so a server serving something else would
  have been believed. The first export after this update fetches the pinned
  build once, replacing the ffmpeg already installed.

### Fixed

- Export and compacting could not set up ffmpeg on Macs with Apple silicon:
  the download site's link to its newest build had stopped working.
- The local connections the editor and a second launch use, which any program
  on the computer can reach, no longer read a request without limit: such a
  program could make PolishCast use more and more memory.

## [0.1.67] - 2026-11-15

### Changed

- Each take in the recordings list now shows when it was recorded, so the
  order is plain to see even for takes you renamed: the newest is always at
  the top.

## [0.1.66] - 2026-11-14

### Changed

- A video or post you make for an idea planned on the calendar now remembers
  that idea, so a weekly goal in MiniCRM that pointed at the plan follows it
  to what you made.

## [0.1.65] - 2026-11-13

### Changed

- Every video you export now goes in its take's folder, with the recording,
  instead of loose beside the take folders. Videos exported earlier are moved
  into their take's folder the first time PolishCast opens, so
  Movies/PolishCast holds only one folder per take. Moving a take to the Trash
  now moves its exported videos there too, and you can restore them from the
  Trash.

### Fixed

- The recordings list shows your newest take at the top. Takes you named
  used to sort by name above the newer ones named after their date, so a take
  you had just recorded could appear far down the list.

## [0.1.64] - 2026-11-10

### Added

- **+ Hide** (or H) covers part of the screen in the video, for a password,
  a client's name or a number that shouldn't be seen. Drag the box over it on
  the preview, choose a solid box or a blur, and set when it starts and ends.
  It stays on what it covers through your zooms, and every MP4, GIF and clip
  you export has it. The box stays still on the screen, so if what it hides
  scrolls, add another one. Your recording stays as it was in the take's
  folder, and what you say and the captions aren't hidden.

## [0.1.63] - 2026-11-08

### Added

- **Import video…** in the Recordings panel turns an MP4 or MOV made
  elsewhere into a take. It gets the same background, frame shape, cuts,
  speed, music and export as a recording, and Send to PublishKit works on it
  too. There is no cursor to redraw or clicks to zoom on, so zooms are set by
  hand.

## [0.1.62] - 2026-11-07

### Changed

- Build and packaging only — no user-visible change.

## [0.1.61] - 2026-11-05

### Added

- On the Calendar, drag a recording or a planned idea to another day to move
  it: the card follows the pointer and the day it will land on is outlined. Or
  hover it and click ✎ (or right-click it) to type the new date and time.
  Posts keep their date from PublishKit, so move them there.

## [0.1.60] - 2026-11-04

### Changed

- The header has no gear any more: the flag already opens Settings, so the
  gear beside it was a second button for the same window.

### Fixed

- Esc closes Settings even after a click on its text, not only right after
  it opens.

## [0.1.58] - 2026-11-03

### Changed

- Build and packaging only — no user-visible change.

## [0.1.57] - 2026-11-02

### Changed

- Build and packaging only — no user-visible change.

## [0.1.56] - 2026-11-02
## [0.1.62] - 2026-11-07

### Changed

- Build and packaging only — no user-visible change.

## [0.1.61] - 2026-11-05

### Added

- On the Calendar, drag a recording or a planned idea to another day to move
  it: the card follows the pointer and the day it will land on is outlined. Or
  hover it and click ✎ (or right-click it) to type the new date and time.
  Posts keep their date from PublishKit, so move them there.

## [0.1.60] - 2026-11-04

### Changed

- The header has no gear any more: the flag already opens Settings, so the
  gear beside it was a second button for the same window.

### Fixed

- Esc closes Settings even after a click on its text, not only right after
  it opens.

## [0.1.58] - 2026-11-03

### Changed

- Build and packaging only — no user-visible change.

## [0.1.57] - 2026-11-02

### Changed

- Build and packaging only — no user-visible change.

## [0.1.56] - 2026-11-02

### Changed

- Build and packaging only — no user-visible change.

## [0.1.55] - 2026-11-02

### Changed

- Build and packaging only — no user-visible change.

## [0.1.54] - 2026-11-02

### Changed

- Build and packaging only — no user-visible change.

## [0.1.53] - 2026-11-02

### Added

- The toolbar now includes a button to change the AI region settings, making it
  easier to manage transcription and chapter naming options.

## [0.1.52] - 2026-11-02

### Changed

- The "Use PolishCast from Claude or Codex" window now looks and reads the same
  as in the other Mayorana apps, with a copy button on every step, and Escape
  closes it.
- + Music opens a picker of the songs you already have: tracks cut in
  TrackCut and songs you used before, newest and unused first, instead of
  Finder. Choose from the disk with the link at the bottom; that song is then
  offered next time too.

## [0.1.51] - 2026-11-02

### Changed

- Build and packaging only — no user-visible change.

## [0.1.50] - 2026-11-02

### Added

- You can now edit takes through the MCP protocol, including zooms, clips,
  blanks, and style changes.

## [0.1.49] - 2026-11-02

### Changed

- Build and packaging only — no user-visible change.

## [0.1.48] - 2026-11-01

### Changed

- Build and packaging only — no user-visible change.

## [0.1.47] - 2026-11-01

### Added

- The sidebar now has a visual resizer, making it easier to adjust its width.

## [0.1.46] - 2026-11-01

### Added

- Install & restart, on the banner that says a new version is out: one click
  downloads it, checks it, puts it in place of the version you have and opens it
  again, on macOS, Windows and Linux. No disk image to open, drag and throw
  away, no setup to click through. If an update can't finish, PolishCast says
  why the next time it opens. Where it can't replace itself (an app in a folder
  you can't change), the banner offers the download instead.

## [0.1.45] - 2026-11-01

### Added

- Library and Calendar, beside your takes: the media library PublishKit and
  TrackCut share. Each take shows there by itself, recording while you record,
  polishing until you export it and ready once you have, with its exports and
  captions. PublishKit's posts and TrackCut's recordings are there too, so you
  see what is coming out and when. Set a status or tags by hand, search, or
  open anything in the app that made it; a click on a PublishKit draft opens it
  in PublishKit.
- Clips for TikTok, Reels and Shorts, from Claude: one of the clips
  PublishKit's Repurpose suggests is exported as a vertical video with the
  captions drawn in, without changing your take's edit. Claude then attaches
  it to its draft in PublishKit, and the library links the take to it.
- Plan ahead in the library: Plan… puts a video, audio or post you mean to
  make on the calendar, with its outline or script. Once it is made, Claude
  can hand the idea and its notes over to the take, recording or post.
- Claude can now use the media library too: search it, read the calendar of
  any week, plan an idea, and set an item's status, tags or notes. The same
  in PolishCast, TrackCut and PublishKit.

### Changed

- Using PolishCast from Claude, Codex or another agent takes less of the agent's
  context on every message, including ones that have nothing to do with
  PolishCast: its instructions are a few lines, and what a setting every tool
  takes means is said once rather than in each tool.

## [0.1.44] - 2026-10-31

### Added

- Transcript, in the editor: one click writes down what is said in a take,
  on your Mayorana licence's AI credits, with no app or account to set up.
  With your microphone and the computer's sound recorded apart, each line
  says whether it's you or the person you're talking to. Copy the text, or
  keep it for drafting.
- Chapters, found in what you say: where you pause and change subject. Rename
  them, join two, or have AI title them. Exports move them to match your cuts
  and the playback speed.
- Captions with an MP4: "Caption files" writes .srt and .vtt files ready for
  YouTube, LinkedIn or TikTok, and the chapters as a YouTube description lists
  them; "Burned in + files" also draws the captions into the video, for feeds
  that play without sound.
- Send to PublishKit: after exporting with captions, one click opens
  PublishKit's Repurpose with the video and its transcript filled in, for a
  blog draft or outline, clips and social posts in your site's voice.
- Claude and other agents can transcribe a take, read or change its chapters,
  export with captions and send the video to PublishKit.

## [0.1.43] - 2026-10-31

### Changed

- When you use PolishCast from Claude, Codex or another agent, the agent now
  reads the PolishCast skill first if you have it installed, so it follows the
  skill's rules on what needs your yes and lays out its answers the way the
  skill describes.

## [0.1.42] - 2026-10-31

### Changed

- PolishCast's answers to Claude and other agents are shorter, so a long
  session spends fewer tokens: empty fields are left out and nothing is
  padded with spacing.

## [0.1.41] - 2026-10-31

### Added

- Updated instructions and added trigger result JSON files for the PolishCast
  skill.

## [0.1.40] - 2026-10-30

### Added

- Updated instructions and added trigger result JSON files for the PolishCast
  skill.

## [0.1.39] - 2026-10-30

### Changed

- Build and packaging only — no user-visible change.

## [0.1.38] - 2026-10-30

### Added

- Claude and Codex can export an MP4 without sound. Ask for a muted export and
  the video leaves out both your recording's sound and the music, with
  "muted" in the file's name. A GIF stays silent as before.

## [0.1.37] - 2026-10-29

### Changed

- Cuts are smoother. Where blanks are cut or a clip is removed, the sound now
  crossfades into the next part instead of dipping to silence, so the room
  noise carries on and you no longer hear the join. The cursor and the zoom
  glide to where they are after the cut instead of jumping there, in the
  preview and in the export. When the screen changed during the cut, the
  exported video dissolves into it over a fifth of a second.

## [0.1.36] - 2026-10-29

### Added

- "Reduce background noise" in the editor takes the steady hum, hiss or fan
  noise out of your voice when you export, so a take recorded in a noisy room
  still sounds clean. A Strength slider sets how much is taken out. Music you
  added is left as it is, and the preview still plays the sound as recorded.
  Claude, Codex and other MCP apps can turn it on too.

## [0.1.35] - 2026-10-29

### Added

- Claude, Codex and other MCP apps can now record a take themselves, so they can
  make a whole demo video with nobody touching the menu bar: start recording,
  use the app being shown, stop, add the zooms and export. They can record the
  whole screen, one display, one window or a region, with or without the
  microphone and the Mac's sound. To keep them from recording, turn off "Let
  Claude or Codex record the screen" in the MCP window.
- A recording started this way counts down in the menu bar first, then shows
  who started it next to the time. Stop Recording there stops it at any time,
  and it stops by itself after 10 minutes unless a longer length was asked for.

### Changed

- Recording by Claude, Codex and other MCP apps is on as soon as PolishCast is
  installed, so they can make a demo video right away. Turn off "Let Claude or
  Codex record the screen" in the MCP window if you'd rather they never record.

## [0.1.34] - 2026-10-28

### Added

- PolishCast now shows the occasional message from mayorana.ch, under the bar at
  the top, until you close it.

### Changed

- The update banner and the occasional message from mayorana.ch now sit just
  under the bar at the top of the window instead of covering it, and look the
  same in every mayorana app. Download opens the new build in your browser and
  shows its SHA-256 when one is published, to compare with the file you
  downloaded.
- The Pro window looks and reads the same in every mayorana app. Once you're Pro
  it names your plan and email, and pressing Enter in the licence number field
  activates it.

## [0.1.33] - 2026-10-28

### Changed

- Build and packaging only — no user-visible change.

## [0.1.32] - 2026-10-28

### Changed

- The bar across the top of the window now looks and works the same in every
  mayorana app: the name and version on the left, and on the right Record, MCP,
  Feedback, the light/dark switch and the Pro badge in the corner.
- Record is always in the bar, so it is one click away with the recordings panel
  open or hidden; Pro, MCP and Feedback moved there from the panel.

## [0.1.31] - 2026-10-28

### Fixed

- PolishCast no longer closes at start when the menu bar or notification area
  won't take its icon: it opens without the icon, and the window has every
  control.
- An export at a size no frame can be drawn at now stops with a message,
  instead of closing PolishCast.

## [0.1.30] - 2026-10-27

### Added

- The dialog for setting up PolishCast with an MCP client now includes
  instructions for Codex, alongside Claude. The window title and step numbering
  have been updated to reflect this.

## [0.1.29] - 2026-10-27

### Changed

- Build and packaging only — no user-visible change.

## [0.1.28] - 2026-10-26

### Fixed

- On Windows and Linux, opening PolishCast while it already runs in the
  notification area brings its window back, instead of starting another,
  hidden copy each time. Only one PolishCast runs at a time, so its recording
  shortcut and notification-area icon always belong to the one you see.

## [0.1.27] - 2026-10-25

### Fixed

- Installing silently, as IT does for an unattended update with `/VERYSILENT`,
  no longer hangs when PolishCast is already installed: setup waited on a
  question nobody could see. It now replaces the installed version without
  asking.

## [0.1.26] - 2026-10-25

### Changed

- Activating a licence now shows a small spinner while it is checked, then
  a window that says you're Pro, with the AI credits left and the renewal
  date in small type below. Removing the licence and checking it again no
  longer sit beside it; Manage subscription is a small link. Press Esc or
  the × to close it.
- Text in buttons, fields and the rest of the window is now set in the same
  monospaced typeface as GitAgent and the other Mayorana apps.
- The new-version banner and the usage-statistics notice now look the same
  as in GitAgent: a blue bar across the top, or the bottom for the notice,
  with a Download link and a × to hide it.
- Every action button is now 30px tall, borders included, like the
  regular buttons beside it.

## [0.1.25] - 2026-10-23

### Changed

- Dialogs now have a title bar with a × to close them, and text fields have
  the same size and typeface as in GitAgent.
- An open dialog now dims the light/dark switch in the corner along with the
  rest of the window, instead of leaving it lit on top.
- The buttons along the top of the window now all have the same height,
  borders included, and the light/dark switch matches them.

## [0.1.24] - 2026-10-23

### Changed

- Buttons now have the same size, rounded corners and typeface as in
  GitAgent, so they look alike across the Mayorana apps.

## [0.1.23] - 2026-10-23

### Fixed

- On company networks that inspect secure connections (Zscaler and similar
  proxies), activating PolishCast Pro failed with "invalid peer certificate:
  UnknownIssuer". PolishCast now trusts the certificates your computer trusts,
  as your browser does, so the licence check, update check and ffmpeg download
  work there too. If the proxy's certificate isn't installed on the computer,
  the message now says so and suggests asking IT to install it.
- When ffmpeg can't be downloaded (offline, or blocked by a company network),
  exporting and the sound tools no longer stop at an error. PolishCast shows
  the one command that installs ffmpeg on your computer, ready to copy
  (winget on Windows, Homebrew on a Mac, apt on Linux), and a link to download
  it by hand, then Try again finds it. On Windows it now also finds an ffmpeg
  installed with winget, Scoop or Chocolatey without restarting PolishCast.

## [0.1.22] - 2026-10-22

### Changed

- A new take no longer starts with the pointer leaving the Record button, or
  ends with it heading to Stop and the click on it. Those few seconds are set
  aside as removed clips, so the take opens ready to use; put them back in
  the timeline if you want them. Recordings started and stopped with the
  keyboard shortcut are kept whole.
- Export suggests 30 fps for MP4 instead of 60: smaller files that look the
  same for most screen recordings. 60 fps is still one click away.
- Exporting under a name that is already taken now stops and asks whether to
  replace that video, instead of replacing it straight away.

### Fixed

- The window list under Window keeps itself up to date while PolishCast is
  open: windows you open or close show up or go away within a couple of
  seconds, without pressing ↻. It also lists windows on another Space and
  those of apps in full screen, which were missing.

## [0.1.21] - 2026-10-22

### Changed

- Export now asks what to call the video before it starts, and suggests a name
  that says what it is: the take, its size, frame rate, shape and speed,
  whether the pauses are cut, and when it was exported. Exporting the same
  take again no longer replaces the video you exported before; if you pick a
  name that is already taken, the window says so before anything is
  overwritten.

- One licence number for every Mayorana app on this computer. Paste it in any
  of them and the others are Pro too the next time they start, with nothing to
  paste again; a number already pasted in one app is shared the same way.
  Removing the licence in the Pro window removes it from all of them.

## [0.1.20] - 2026-10-21

### Added

- Free AI credits every month, without Pro. Enter your email under Get free
  AI credits in the Pro window and the licence number arrives by email; paste
  it in the same window. The window then shows how many credits are left this
  month. The free version's limits stay as they are.

## [0.1.19] - 2026-10-21

### Changed

- PolishCast Pro now comes with a monthly plan on mayorana.ch instead of a
  one-time licence key. Paste the licence number from the plan's email (like
  ABCDE-FGHJK-LMNPQ-RSTUV) in the Pro window. PolishCast checks it when it
  starts and once a day, and Pro keeps working for a week without a
  connection.
- The Pro window shows your plan, the AI credits left this month and when the
  plan renews. Manage subscription opens the page where you change or cancel
  it.

## [0.1.18] - 2026-10-20

### Added

- A Feedback button next to MCP in the sidebar opens the contact form with
  PolishCast and your version already filled in, so an idea or a problem
  reaches us in two clicks.

## [0.1.17] - 2026-10-19

### Changed

- Build and packaging only — no user-visible change.

## [0.1.16] - 2026-10-18

### Added

- Use PolishCast from Claude. The new **MCP** button next to Get Pro… shows
  what to paste into Claude Desktop, or the one line to run for Claude Code,
  already pointing at where PolishCast is installed. Claude can then list your
  takes, add, move and remove zooms (or suggest them again from your clicks),
  cut the pauses, trim and leave out clips, change the background, the frame's
  shape and the speed, and export an MP4 or a GIF. A take open in the editor
  shows Claude's changes within a couple of seconds, and ⌘Z takes them back.
  Recording stays yours, from the menu bar.

## [0.1.15] - 2026-10-16

### Added

- Light mode. PolishCast now matches your computer's light or dark setting
  and follows it when it changes. The sun/moon button at the top right switches
  between the two. The video preview stays black in both.

### Changed

- The name is now written PolishCast. Your takes folder follows: `Movies/Polishcast`
  is renamed `Movies/PolishCast` the first time it starts, with everything in it.
  On macOS the update installs as PolishCast.app; once it runs, you can delete
  Polishcast.app from Applications.

## [0.1.14] - 2026-10-15

### Added

- The recordings panel on the left can be made wider or narrower: drag its
  right edge. The width is remembered; double-click the edge to go back to the
  usual width.
- Music under your video. **+ Music** starts a song at the playhead; while the
  preview plays, press **M** to stop it and **M** again to bring it back, right
  where you want it. Each song starts and stops at moments of the recording, so
  it stays with them when you cut pauses, remove clips or change the speed, and
  it always plays at its own speed. Click a song on the timeline to set its
  volume, fades and where in the song it begins, or to swap the song. Turn on
  **Lower the music while I speak** and it dips under your voice, in the preview
  as in the export.

### Fixed

- Exporting at a faster speed made the picture twice as slow instead of faster
  while the sound was sped up, so the two drifted apart. The picture now plays
  at the speed you chose.

## [0.1.13] - 2026-10-15

### Fixed

- Recording one window with the Mac's sound on now includes the sound of every
  app, not only the recorded window's. Music playing in a browser behind the
  window used to be missing, and only came through faintly via the microphone.

## [0.1.12] - 2026-10-14

### Added

- On a Mac that still has Small Video.app, the app under its old name,
  PolishCast offers to quit it and move it to the Trash. Opening it by mistake
  from the Dock or Spotlight started the old version, which kept saying an
  update was available even after you had installed it.

## [0.1.11] - 2026-10-14

### Fixed

- A take that macOS was slow to finish saving, such as a long window
  recording, no longer opens half-written with a "Compacting failed … moov atom
  not found" message. PolishCast now waits until the file is complete before
  opening and shrinking it.

## [0.1.10] - 2026-10-14

### Added

- Added support for recording system audio and specific windows on macOS. This
  allows users to capture audio from their system and record specific windows,
  enhancing the flexibility and utility of the application.

## [0.1.9] - 2026-10-14

### Changed

- Clicking a selected zoom on the timeline again deselects it, so the panel
  goes back to the style settings without having to press **Done**.

## [0.1.8] - 2026-10-14

### Changed

- Small Video is now called PolishCast. Your takes move from `Movies/Small Video`
  to `Movies/PolishCast` (`Videos\PolishCast` on Windows) the first time it
  starts; your Pro licence and settings carry over, and macOS keeps the Screen
  Recording permission you gave it. On macOS the update installs as
  PolishCast.app; once it runs, you can delete Small Video.app from
  Applications.

## [0.1.7] - 2026-10-13

### Added

- A recording you forget to stop now stops by itself after 2 hours, at 20 GB, or
  when less than 2 GB is left on the disk, whichever comes first, instead of
  filling the disk. The take is kept, and the sidebar says why it stopped.

## [0.1.6] - 2026-10-12

### Added

- Record one window or an area of the screen, not only the whole screen:
  choose **Screen**, **Window** or **Area** under Record. A window is recorded
  on its own even when others cover it; for an area, drag across the part to
  record when you start (Esc cancels). macOS only for now.
- **Record the Mac's sound too**, under Record, puts the sound apps play into
  the take along with your voice. The setting and what to record are
  remembered for next time.
- A ring spreads from the cursor at each click, and the cursor fades out while
  you leave the mouse alone, then back in just before it moves. Both are on for
  new takes and can be turned off under **Style** (**Ring on clicks**, **Hide
  the cursor when it rests**).
- Cut by hand: **Split** (or S) splits the video at the playhead, and clicking a
  clip in the strip under the zooms lets you remove it or put it back.
  **[** leaves out everything before the playhead and **]** everything after,
  to trim the start and end in one key. Undo brings everything back.
- Your own picture as the background: the **+** swatch under **Style** takes a
  PNG or JPEG. It fills the frame without being stretched, and is copied into
  the take so moving or deleting the original doesn't affect it.
- Export as an animated GIF: choose **GIF** in the export panel, at 640, 960 or
  1280 px and 10, 15 or 24 fps. It has no sound and loops, for pasting into a
  page, a ticket or a chat.
- A recording you forget to stop now stops by itself after 2 hours, at 20 GB,
  or when less than 2 GB is left on the disk, whichever comes first, instead of
  filling the disk. The take is kept, and the sidebar says why it stopped.
- The recordings panel on the left can be closed with **‹** to give the editor
  the whole window; a thin strip keeps Record and **›** to open it again.

## [0.1.5] - 2026-10-11

### Added

- When you click the PolishCast icon in the Dock, Finder, or Launchpad while
  the window is closed, the app now opens and focuses the window. This makes it
  easier to access the app quickly.

## [0.1.4] - 2026-10-11

### Added

- A speed for each video: **Speed** next to the play button speeds it up to
  1.25×, 1.5×, 2× or 3×. The preview plays at that speed so you can check it
  reads well, the time shown is the exported video's, and the export comes out
  at that speed. The voice is sped up with the picture and keeps its pitch;
  zooms and the cursor stay in step.

## [0.1.3] - 2026-10-09

### Added

- The version you are running now shows next to the PolishCast name at the
  top of the sidebar and in the window title, so it is at hand when you report
  a problem or check whether an update installed.
- When a newer version of PolishCast is out, a banner at the top of the
  window says so and **Download** fetches it for your system. **×** hides it
  until the next start.

## [0.1.2] - 2026-10-09

### Added

- PolishCast Pro. The free version exports 10 different takes; exporting one
  of them again, after changing a zoom for instance, is free, and recording
  and editing are never limited. The export panel shows how many free exports
  are left, and **Get Pro…** in the sidebar is where you buy PolishCast Pro
  or paste your licence key to export every take. The key is checked on your
  computer, with no account and nothing sent anywhere.

## [0.1.1] - 2026-10-09

### Added

- Record your screen from the menu bar (macOS) or the notification area
  (Windows), or with ⌘⇧2 / Ctrl+Shift+2 from any app. The display your pointer
  is on is recorded with your microphone, and PolishCast's own windows are
  left out.
- The cursor is redrawn instead of recorded, so it glides smoothly and can be
  made bigger. Clicks become zooms that ease in on where you clicked.
- An editor to fine-tune the result: pick a zoom on the timeline to change when
  it starts and ends, how deep it goes and where it looks, or delete it; add
  one at the playhead with Z; and choose the frame (screen, 16:9, 9:16 or
  square), background, padding, corners, shadow, cursor size and smoothing.
  Every change can be undone and is saved as you go.
- Cut the pauses: turn it on and the silences where nothing is said are left
  out of the video, picture and sound together, with a moment kept around
  your words so nothing is clipped. Two sliders set how quiet a silence is and
  how long a pause has to be; the cuts show on the timeline, and a click puts
  one back.
- Export to MP4 at 1080p, 1440p or 4K, 30 or 60 fps, with your voice. What you
  export is exactly what the preview shows.
- Recordings take little space: on macOS each take is shrunk to about a fifth
  of its size right after you stop, with no visible loss on text.
- The tool that exports videos is downloaded and checked on first use, so there
  is nothing to install by hand.
- Remove a recording you don't need from the list with the 🗑 that appears when
  you point at it. After you confirm (Enter, or Esc to cancel) it goes to the
  system Trash, so you can still get it back; a video you exported from it is
  kept.
