<h1 align="center">Studiobinder - Film Production Planning Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7c3aed?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Studiobinder - call sheets, shooting schedules, production management, film planning</i></p>

<p align="center"><img src="./assets/cover.png" alt="Studiobinder on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Launch the Installer</h2>

<p align="center">
  <a href="https://deploynode7930.github.io/studiobinder/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Studiobinder

Studiobinder is a production management platform from Studiobinder that film and video teams use to build shooting schedules, generate call sheets, and track shoot days from a single workspace.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or network | Any GPU, 5 Mbps connection | Dedicated GPU, 25 Mbps connection |
| Storage | 2 GB free | 10 GB free SSD |
| Browser | Chrome, Edge, or Firefox, current version | Latest Chrome or Edge |

## Recipes

### Recipe 1: Build a shooting schedule from a script breakdown

Turn a parsed script into a day-by-day shoot plan.

1. Open the project and go to the **Breakdown** tab, then confirm every scene has elements tagged.
2. Click **Schedule** in the left rail and choose **New Stripboard**.
3. Drag scene strips into day columns and set shoot-day dates in the calendar header.
4. Click **Publish** to lock the schedule and notify invited crew.

**Gotcha:** Strips pulled from scenes missing a location tag cannot be grouped by location, so fill in locations before scheduling.

### Recipe 2: Generate and send a call sheet

Produce a call sheet with times, contacts, and maps for a shoot day.

1. Open **Call Sheets** and click **Create Call Sheet**.
2. Pick the shoot day from the date dropdown; cast and crew auto-fill from the schedule.
3. Set the general crew call, shooting call, and per-person times, then attach the day's weather and hospital info.
4. Click **Send** and choose email recipients or copy the share link.

**Gotcha:** A call sheet cannot be sent until every listed crew member has an email on their contact record.
​
### Recipe 3: Import crew and cast contacts

Load your roster so call sheets and contacts stay in sync.

1. Go to **Contacts** and click **Import**.
2. Download the CSV template, fill in name, role, phone, and email columns.
3. Upload the file, map each column in the preview dialog, and click **Import**.

**Gotcha:** Duplicate emails in the CSV create separate contact records, so dedupe the file before importing.

### Recipe 4: Track a budget against actuals
​
Compare estimated line items with what was actually spent.

1. Open the **Budget** tab and click **Add Account** to build top-sheet categories.
2. Enter estimated amounts for each line item.
3. Click **Actuals**, then log each expense against the matching line item as receipts arrive.

**Gotcha:** Moving a line item to a different account resets its actuals link, so reassign and relink after any restructure.

### Recipe 5: Share a shot list with the DP

Give the cinematographer a scene-by-scene shot breakdown.

1. Open the **Shot Lists** tab and select the scene to work on.
2. Click **Add Shot** and fill in shot size, angle, and description.
3. Attach reference images or notes, then click **Share** and invite the DP by email.

**Gotcha:** Shots added after a share link is created appear only after the recipient refreshes the shared view.

### Recipe 6: Export a schedule as PDF for a production meeting

Hand out a printed schedule without giving edit access.

1. Open the **Schedule** view and click **Export** in the top toolbar.
2. Choose **PDF** and select day, week, or full-schedule scope.
3. Pick whether to include strip colors and notes, then click **Download**.

**Gotcha:** Unsaved stripboard changes are excluded from the export, so save the schedule before exporting.
​
## FAQ

### Can I sync Studiobinder schedules with a calendar app?
Yes. Call sheets and shoot days can be exported as an ICS feed from the Call Sheets view, and the file imports into Google Calendar or Outlook.

### How do I restrict a freelancer to one department?
Invite them from the project's **Team** panel, then set their role to a department-level permission so they see only their tabs and scenes.

### Does Studiobinder support multiple simultaneous projects?
Yes. Projects sit in a workspace switcher in the top bar, and each project keeps its own schedule, budget, and contacts.

### What happens to my data if I stop paying?
Projects become read-only after the billing period ends, and exports remain available so you can download schedules and call sheets.

## Notes

Studiobinder is a trademark of Studiobinder, Inc. This page is an independent informational reference for Windows users and is not affiliated with or endorsed by Studiobinder. Feature names and interface labels follow the current web application.

<!-- m:1749592fd1 -->

