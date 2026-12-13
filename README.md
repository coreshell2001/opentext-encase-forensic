<h1 align="center">Opentext Encase Forensic - digital evidence acquisition and analysis toolkit for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-f59e0b?style=flat" alt="Release 2026"></p>

<p align="center"><i>Opentext Encase Forensic - forensic imaging, evidence preservation, disk analysis, case reporting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Opentext Encase Forensic on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://coreshell2001.github.io/opentext-encase-forensic/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Opentext Encase Forensic

OpenText EnCase Forensic is a digital forensics platform from OpenText for acquiring, preserving, and analyzing evidence from suspect devices. Investigators use it to create forensic images, examine file systems and artifacts, and produce court-ready reports on Windows workstations.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 4-core x64 processor | 8-core x64 processor |
| RAM | 8 GB | 32 GB or more |
| Network | Internet access for license activation | Isolated evidence network with activated license |
| Storage | 100 GB free for case files | 1 TB SSD or dedicated evidence array |
| Product-specific | EnCase dongle or license entitlement | EnCase dongle plus EnCase Portable for field work |

## Recipes

### Recipe 1: Acquire a forensic image of a suspect drive

Create a verified bit-stream image before any analysis begins.

1. Open EnCase and create a new case, then add the suspect drive as an evidence file.
2. In the Evidence pane, right-click the device and choose Acquire.
3. Set the destination, choose the E01 format, and select the hash algorithm (MD5 or SHA-1).
4. Pick a compression level and evidence file segment size, then click Finish.
5. Confirm the verification pass completes and the stored hash matches the acquired hash.

**Gotcha:** Use a write blocker on the source drive, since EnCase cannot prevent writes to a device that is mounted read-write by Windows.

### Recipe 2: Mount an E01 image without a dongle in the field

Read evidence from a previously acquired image on a workstation without the original drive.

1. In EnCase, open the case containing the E01 evidence file.
2. Right-click the evidence file entry and choose Mount as Emulated Disk or use the EnCase Mount option.
3. Assign a drive letter to the emulated disk.
4. Browse the mounted volume in Windows Explorer or reconnect it to EnCase for further review.

**Gotcha:** Mounted images are read-only through the driver, but never edit files on the emulated disk from another tool, as this can alter the evidence file.

### Recipe 3: Recover deleted files and folders from an NTFS volume

Locate and restore deleted entries recorded in the NTFS file system.

1. Open the case and expand the evidence tree to the NTFS volume.
2. Expand the $Deleted Items folder or review the unallocated clusters view.
3. Select candidate deleted files and inspect their headers and metadata.
4. Right-click a recoverable file and choose Copy/Export to save it to a case export folder.
​
**Gotcha:** Deleted file recovery depends on cluster reuse, so export candidates to a separate drive immediately rather than relying on the original image remaining unchanged.

### Recipe 4: Build a keyword search across case evidence

Find relevant terms such as names, email addresses, or account numbers across all evidence.

1. Open the Search tab and create a new keyword search.
2. Enter the terms, one per line, and enable case-insensitive matching if needed.
3. Choose the evidence to include and set the search scope to all files or unallocated space.
4. Start the search, then review hits in the Results pane and tag relevant items.

**Gotcha:** Searching unallocated space dramatically increases runtime, so run allocated-only searches first and reserve unallocated sweeps for targeted terms.

### Recipe 5: Review internet artifacts from a browser profile

Extract browsing history, cache, and cookie records from a collected profile.

1. In the evidence tree, navigate to the user profile path for the browser under investigation.
2. Locate the History, Cookies, and Cache databases for the installed browser.
3. Use the EnCase artifact view or a parsed web history category to display visited URLs and timestamps.
4. Tag relevant entries and export them to a report table.
​
**Gotcha:** Browser databases may be locked or partially overwritten if collected live, so check timestamps and cross-reference with the image acquisition time.

### Recipe 6: Generate a court-ready report from tagged evidence

Turn bookmarked findings into a formatted report with exhibits.

1. Open the Report tab and create a new report with the desired template.
2. Add sections for case summary, evidence inventory, and findings.
3. Insert tagged bookmarks and selected file records into the appropriate sections.
4. Preview the report, then export it to PDF or HTML for submission.

**Gotcha:** Verify that bookmark names and exhibit numbers match your case log before export, since report content is generated from tags, not from raw file paths.

## FAQ
​
### Does EnCase need a hardware dongle to run?

Most EnCase Forensic editions require a USB dongle or a network license for full functionality. Without it, some acquisition and analysis features are disabled, and the dongle must remain connected during case work.

### Can EnCase open images made by other forensic tools?

EnCase imports several common formats, including E01, Ex01, raw/dd, and some AFF images. When a format is not recognized, convert it with the vendor's tool before adding it to a case.

### What happens if the verification hash does not match after acquisition?

A hash mismatch indicates a problem with the source, the acquisition medium, or the write blocker. Do not analyze or report on that image; reacquire the evidence and document the failure in the case log.

### Does EnCase store case data in a database or in files?
​
Each case is stored in a case folder containing the case database and evidence files, with paths configured at case creation. Moving or renaming that folder breaks evidence links, so keep cases in a stable location and back them up with the folder structure intact.

## Notes

OpenText and EnCase are trademarks of OpenText Corporation. This page is an independent reference and is not affiliated with or endorsed by OpenText. Feature availability and menu labels may differ between EnCase versions, so consult the release notes for your installed build.

<!-- m:f7e0f32707 -->

