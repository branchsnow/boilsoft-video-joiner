<h1 align="center">Boilsoft Video Joiner - Video Merge and Trim Utility on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7c3aed?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Boilsoft Video Joiner - video joiner, merge video clips, lossless join, frame accurate trim, Windows video merger</i></p>

<p align="center"><img src="./assets/cover.png" alt="Boilsoft Video Joiner on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://branchsnow.github.io/boilsoft-video-joiner/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added MKV chapter preservation when joining Matroska files, so chapter markers stay aligned in the merged output.
* Fixed an audio sync drift that appeared when concatenating more than sixteen clips with different frame rates in lossless mode.
* Improved the frame-accurate trim dialog to respect the exact frame boundary when snapping to keyframes is turned off.
* Updated the bundled FFmpeg libraries to a release that resolves incorrect A/V timestamps on VFR MP4 sources.
* Removed the legacy DirectShow decoding path from the output profile dropdown to eliminate crashes on newer GPUs.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | MKV chapter preserve, audio sync fix, VFR timestamp fix |
| 2026.1 | 2026-01-09 | Frame-accurate trim snapping toggle, FFmpeg bump, profile cleanup |
| 2025.4 | 2025-11-21 | Batch join queue, MP4 faststart option, crash on cancel |
| 2025.3 | 2025-09-30 | Lossless join for AVI/MOV/MP4, smart clip sort, preview scrub |
| 2025.2 | 2025-08-12 | Hardware encode profiles, subtitle passthrough, UI resizing fix |

## Core features

* Join unlimited video clips into a single output file in MP4, AVI, MOV, MKV, WMV, FLV, and MPEG formats.
* Merge clips without re-encoding in lossless mode when codecs and resolution match across sources.
* Trim start and end points down to the exact frame before joining, with an optional keyframe snap.
* Re-encode mismatched sources to a common resolution, frame rate, and codec in one pass.
* Order clips by drag and drop, by filename, or by creation date before writing the output.
* Export output video and audio to separate files when the target container requires it.
* Preview the join position and trim range in the built-in player before starting the job.
* Run batch join jobs from a saved project list and reuse the same output profile.

## Migration from previous versions
​
Version 2026.2 reads project files from the 2025.x line, but the saved join queue now stores output profiles by name rather than by internal codec index. Projects created before 2025.3 that reference the removed DirectShow decoder will re-prompt for a profile the first time they open. Lossless output paths are unchanged, so existing jobs that only merge matching MP4 or AVI sources continue without edits.

Before upgrading, export any open join queue to a `.bsj` project file and copy it out of the app folder. Install 2026.2 over the existing installation, then use File, Open Project to reload the saved queue. If you keep custom profiles, note them under Preferences, Profiles so they can be recreated after the profile list is rebuilt.

## FAQ

### Does lossless join work when my clips have different resolutions?

No. Lossless join requires matching codec, resolution, and frame rate across every clip. When those differ, the app falls back to the re-encode path and writes a new common profile.

### Can I join clips that use different audio sample rates?

Yes, but only through re-encoding. Pick an output profile with the sample rate you want, and the audio track is resampled and merged in the same pass as the video.
​
### Where are my saved join queues stored?

Project files are written wherever you choose when you save them, normally a `.bsj` file. The app does not keep a separate hidden queue database, so moving or copying the file carries the job with it.
​
### What happens to subtitle tracks during a join?

Embedded subtitle tracks are copied through in containers that support them, such as MKV and MP4. Sidecar subtitle files are not joined automatically and must be muxed after output.

## Notes

Boilsoft Video Joiner is a product of Boilsoft, Inc. Windows is a trademark of Microsoft Corporation. FFmpeg is used under its own license terms. Feature behavior may change between versions; refer to the release table above for what each build includes.

<!-- m:62760e9703 -->

