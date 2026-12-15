<h1 align="center">Ujam Beatmaker Hustle - Hip Hop Drum Machine Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2563eb?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Ujam Beatmaker Hustle - hip hop drum machine, beatmaker plugin, trap drum kits, Windows VST plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ujam Beatmaker Hustle on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install Now</h2>
​
<p align="center">
  <a href="https://jeffreykumar.github.io/ujam-beatmaker-hustle/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a per-pad tuning control in the Mix view so kit pieces can be detuned without leaving the instrument window.
* Fixed a bug where pattern changes triggered from a MIDI program change message were applied one bar late during playback.
* Improved voice handling so rapid pattern retriggering no longer leaves stacked hits ringing on the closed hi-hat pad.
* Removed the legacy 32-bit VST2 build from the Windows package; only VST3 and 64-bit VST2 are shipped now.
* Updated the bundled license manager component to the current version, which resolves an activation prompt loop on Windows 11 24H2.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2025.4.2 | 2025-11-18 | Per-pad tuning, program change fix, 32-bit build removed |
| 2025.4.1 | 2025-09-30 | Activation prompt fix, hi-hat choke reliability, installer cleanup |
| 2025.4 | 2025-07-22 | Two new trap kits, pattern browser search, faster kit loading |
| 2025.3 | 2025-04-08 | Swing per pattern, MIDI note remap page, four new grooves |
| 2025.2 | 2025-01-27 | Resizable plugin window, undo for kit edits, ASIO stability fix |

## Core features

* Loads genre-specific hip hop and trap drum kits with matched one-shot samples.
* Plays built-in patterns and fills that can be switched live from pads, keys, or MIDI program changes.
* Lets each pad be assigned its own sample, level, pan, tune, and choke group.
* Includes a pattern browser with tagging, search, and user pattern saving in a project-independent library.
* Exports individual pads and full patterns as WAV files at 16-bit, 24-bit, or 32-bit float.
* Syncs tempo and transport position to the host DAW and follows song position for pattern start.
* Ships as VST3 and VST2 64-bit plugins that load in common Windows DAWs.
* Recovers cleanly from a crashed session, restoring the last edited kit and pattern state.

## Migration from previous versions

Version 2025.4 changes how kit and pattern libraries are stored: the user content folder moved from the shared Documents location to a versioned folder under AppData, and patterns saved under the old layout are read but not rewritten in place. The 32-bit VST2 build is gone, so projects that referenced it must be re-pointed at the 64-bit plugin. The deprecated "Classic" kit load mode was also removed; existing kits open in the default mode with identical samples.

Before upgrading, open the old version once and use File > Export Library to write a backup archive of your kits and patterns to a folder outside AppData. Install the new version, launch your DAW, then choose File > Import Library in the plugin window and select that archive. Re-save any project that used the 32-bit VST2 build so the plugin reference is updated.

## FAQ

### Does Hustle follow my DAW's tempo changes mid-song?
​
Yes. The plugin reads tempo from the host on every transport update, so a tempo change in the arrangement re-times the running pattern at the next bar.
​
### Can I bring my own samples into a kit?

Yes. Any pad can be replaced with a WAV file in the Mix view, and the custom sample is stored with the kit so it reloads with the project or library entry.

### Why does my hi-hat keep cutting off the snare?

That happens when both pads share a choke group. Open the pad settings and check the choke group assignment; changing one of them to a free group stops the interaction.

### Are patterns created in Hustle usable in other Ujam Beatmaker plugins?

Patterns can be exported as MIDI from any pad or the pattern view and imported into another Beatmaker title, though sample assignments do not travel with the MIDI file.

## Notes

Ujam, Beatmaker, and Hustle are trademarks or registered trademarks of their respective owner. Windows is a trademark of Microsoft Corporation. This page documents release information for the Windows edition of the plugin and is not affiliated with or endorsed by the trademark holders.

<!-- m:3557c53037 -->

