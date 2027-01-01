# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

The interface is Svelte running in a Tauri desktop window on macOS (default 1160 x 800, minimum 760 x 560). There is no browser or mobile version.

## Users

One person: the owner, a university student using the app on their own Mac. It may assume their schedule, categories and `~/Kuliah` folder. Other users, onboarding and general configuration are out of scope.

The planned study times are Monday to Saturday 20.00-22.30 and Sunday 09.00-13.00. During the preparation period (26 December 2026 to 17 January 2027), ordinary days are 20.00-21.30.

## Product Purpose

Steady is the desktop app for the study framework in `~/Kuliah`. It shows today's focus and first step, times study sessions, tracks assignments, compares progress with targets, and records the weekly evaluation.

The framework's semester goals are a GPA of at least 3.3, portfolio work every week, and being able to give a 10-minute presentation without reading and answer 3 questions by the end of the semester.

**Open decision:** which job comes first when screens compete for attention: starting a session, finishing assignments by H-2, or seeing weekly progress. The owner was asked and has not chosen.

## Positioning

The app works directly on the owner's own study plan. The Markdown files in `~/Kuliah` and the database `data/steady.db` are the data. The schedule is in the database, so changing it in the app or through the assistant changes the targets.

## Operating Context

- **Hari ini:** today's focus, a 5-minute first step, the session timer, today's plan, the week's schedule, which can be changed for one date or for every week, urgent assignments that can be started from there, labs whose data still has to be processed, and the days Duolingo and Stimuler were used this week.
- **Tugas:** assignments with their real deadline, personal deadline and first step.
- **Materi:** files in `semester_4/<course>/`, newest first, opened in their default Mac app or attached to a question or a set of practice questions for the assistant. New files are copied in and never overwrite existing ones. Each praktikum's lab day is set here.
- **Presentasi:** a 3, 5 or 10 minute speaking practice with the week's focus and one thing to fix next time. It can be recorded on video, played back, saved in `video/`, and reviewed by Antigravity, which suggests the thing to fix.
- **Gym:** sets with weight and reps, the latest and best sets per exercise, programs with a target and the next weight per exercise, training days against a weekly target, and body weight. Line charts show the best set per training day and body weight. Entered on the Mac after training, and never counted as study time.
- **Progres:** hours against targets, weekly trend, on-time assignments, videos, Rust commits, and diagnostic and quiz scores.
- **Evaluasi:** the weekly evaluation, which also chooses a normal or minimum week next. Once saved, it can only be changed by editing its file.
- **Asisten:** chat with Claude about the study data and attached images, PDFs, Word and PowerPoint files, or text files. The owner picks a Claude or Antigravity model and can switch mid-chat. When Claude's usage limit is reached, Antigravity continues the chat. Every chat is kept in the database, without the content of its files, until the owner deletes it. Older chats can be opened from a list and continued: their text is sent along with the next message, as it is after a restart. It can quiz the owner on one file from Materi, one question at a time, and offers to record the score. On the review day it can summarize the week from the data, ask for the rest of the evaluation one question at a time, and save it. An empty chat offers up to four questions: first ones based on the day's data, then general ones. Every change needs the owner's approval first.
- **Desktop widget:** today's focus, minutes and running timer; the medium size adds the first step and the most urgent assignment. It only shows data, and is updated while the app is open.
- **Notifications**, while the app is open: once a day at 18.30 (Sunday 08.30) when English practice, lab data, an urgent assignment, the weekly gym target, body weight or the weekly review is still open; when studying starts; and when the timer runs past the day's planned minutes, then every hour. One-time reminders, set through the assistant or MCP, appear at the time the owner chose.
- Files can be edited outside the app, which reloads them when its window regains focus.
- Targets and the daily focus come from the schedule in the database: a weekly one, and dates with their own activities, which replace that weekday. `../README.md` and `../rencana-persiapan.md` were imported into it once and no longer change it. The minimum version is still read from `../README.md`.

## Capabilities and Constraints

- **Assignments and reviews stay plain text; the schedule and records go in one database.** Assignments and reviews are Markdown in `~/Kuliah`, editable without the app. The schedule and records are in `data/steady.db`, so every one of them must be correctable in the app and over MCP. Chats are also there, but are not records: they can only be continued or deleted, in the app. The database is backed up to `data/backups/` before the first change of each day, and `tugas.md` before every change.
- **Offline, no account.** No network server, sign-in or paid API. The optional MCP mode (`--mcp`) only talks over stdin/stdout to the client that starts it. The optional assistant (the Asisten page, or `--chat` in a terminal) is the exception: it runs the owner's own Claude Code, which needs internet and their Claude login, or their own Antigravity CLI and Google login when they pick one of its models or reach Claude's usage limit. "Analisa" on a recorded practice also uses Antigravity: it sends the sound and still frames, never the video, and only after that click.
- **English code.** Code, comments, file names and folder names are in English. Names that mirror the owner's `~/Kuliah` files, such as `tugas.md` and `minggu/`, stay as they are.
- **Indonesian interface.** Use the terms in `GLOSSARY.md`, and respect its "Avoid" entries.
- Built-in categories: Matematika, Laporan, Teori lain, Rust, Video. The owner can add more. A category has a target when the schedule uses it.
- A personal deadline is always two days before the real deadline (H-2). On-time is judged against it.
- An assignment is urgent (mendesak) when it is unfinished and its personal deadline has passed or falls within 3 days.
- A minimum week has smaller targets for illness, UTS or UAS.
- Detailed calculation rules are in the "Asumsi" section of `docs/panduan.md`.

## Brand Commitments

- Name: Steady (formerly Pelacak Belajar). The binary, bundle identifier and MCP server keep the old id `pelacak-belajar`, so tool names in instructions and scheduled tasks still work.
- Interface language: Indonesian.

## Evidence on Hand

- Real plan and schedule: `data/steady.db`, first imported from `../README.md` and `../rencana-persiapan.md`.
- Sample data used by tests: `src-tauri/sample-data/`.
- App icon source: `src-tauri/icons/source.svg`.
- As of 26 December 2026, `../tugas.md` has no assignments and `../minggu/` has only the template. Never present invented study data as real.

## Product Principles

1. The files and database in `~/Kuliah` are the source of truth; the app is a view and editor for them.
2. Fit this one owner's routine before adding options for anyone else.
3. Keep the next step small: something that can be done in 5 minutes.
4. Judge deadlines by H-2, not the last possible day.
5. A bad week gets a smaller plan, not a failed one.
