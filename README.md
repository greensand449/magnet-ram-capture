<h1 align="center">Magnet RAM Capture - Forensic Physical Memory Imaging on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7e57c2?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><i>Magnet RAM Capture - volatile memory acquisition, RAM imaging, forensic capture, physical memory dump</i></p>

<p align="center"><img src="./assets/cover.png" alt="Magnet RAM Capture on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ One-Click Setup</h2>
​
<p align="center">
  <a href="https://greensand449.github.io/magnet-ram-capture/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Magnet RAM Capture

Magnet RAM Capture is a free memory acquisition utility from Magnet Forensics that copies the physical RAM of a running Windows computer into a raw image file. Investigators use the resulting dump for later volatility analysis and incident response work.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 7 SP1 (32-bit) | Windows 10/11 (64-bit) |
| CPU | 1 GHz single core | 2 GHz dual core or better |
| RAM | 2 GB | 8 GB or more, matched to image size |
| Network | Not required | Isolated analysis workstation for transfer |
| Storage | Space equal to physical RAM size | External drive with 2x RAM free |
| Elevation | Administrator account | Administrator with UAC prompts accepted |

## Recipes

### Recipe 1: Capture physical memory to a raw image

Save the full contents of RAM to a `.raw` file on attached storage.

1. Right-click `MagnetRAMCapture.exe` and choose **Run as administrator**.
2. In the **Image Path** field, browse to an external drive with free space exceeding installed RAM.
3. Confirm the **Image Format** is set to `Raw (dd)` and leave compression off for speed.
4. Click **Start** and wait for the progress bar to reach 100 percent.
5. Click **OK** on the completion dialog, then verify the file size in Explorer.

**Gotcha:** A capture larger than free space will truncate silently, so confirm the destination has more space than total RAM before starting.

### Recipe 2: Enable compression to shrink the output image

Reduce image size so a large RAM capture fits on a small USB drive.

1. Launch the tool elevated and set the **Image Path** to the target drive.
2. Change **Image Format** to `Raw (dd)` and check the **Use Compression** box.
3. Set the compression level to maximum if capture speed is not critical.
4. Click **Start** and monitor the size counter against the remaining disk space.

**Gotcha:** Compression slows acquisition and can miss rapidly changing pages, so prefer uncompressed capture when timing matters.

### Recipe 3: Segment a capture across multiple files

Split an oversized image into chunks that fit FAT32 file limits.

1. Run the tool as administrator and choose the destination folder.
2. Open the **Settings** area and enable **Split Image**.
3. Enter a segment size below 4 GB, such as `2000` MB for FAT32 targets.
4. Click **Start** and note the numbered segment files written in sequence.

**Gotcha:** Splitting produces multiple files that must all be retained and reassembled in order before analysis.

### Recipe 4: Verify the capture with a hash

Confirm image integrity by recording hash values at acquisition time.

1. In the main window, tick the **Create Hash** option before starting.
2. Select `SHA-256` as the algorithm for a strong integrity record.
3. Click **Start** and let acquisition finish.
4. Copy the displayed hash value into your case notes or chain-of-custody form.

**Gotcha:** Changing the destination file or copying it with a tool that rewrites metadata can invalidate later hash comparisons.

### Recipe 5: Capture memory from a live incident host via USB

Acquire RAM from a suspect machine without installing anything on it.
​
1. Plug in a prepared USB drive with the executable and free space for the image.
2. Run `MagnetRAMCapture.exe` as administrator directly from the USB drive.
3. Point **Image Path** to the USB drive and start the capture.
4. Eject the drive safely once the completion dialog appears.

**Gotcha:** Running the tool from the same drive you are writing to can slow capture and risks partial writes if the USB disconnects.

### Recipe 6: Recover from a failed or interrupted capture

Restart acquisition after an error, timeout, or accidental cancellation.

1. Note the error text shown in the status area and clear the failed output file.
2. Free space on the destination or switch to a larger external drive.
3. Relaunch the executable as administrator and re-enter the image path.
4. Start a fresh capture and confirm the new file reaches full RAM size.

**Gotcha:** An interrupted raw file may look complete but contain zeroed regions, so discard partial images and recapture rather than reusing them.
​
## FAQ

### Does Magnet RAM Capture modify the target machine?

The tool loads into memory and reads physical RAM, but acquisition touches page tables and can alter some volatile state, so document the capture as an intrusive step.

### What file format does the output use?

Output is a raw `dd`-style image with no container header, which means analysis tools must be told the memory layout rather than reading it from the file.

### Can I capture RAM on a virtual machine?

Yes, provided the guest runs a supported Windows build with enough disk space, though hypervisor memory handling may change which pages appear in the dump.

### How long does a typical capture take?

Duration scales with installed RAM and write speed, often several minutes per few gigabytes, and writing to a slow USB 2.0 drive can stretch this considerably.

## Notes

Magnet RAM Capture is a product of Magnet Forensics. Windows is a trademark of Microsoft Corporation. Feature names, dialog labels, and output formats belong to their respective owners and may change between releases.

<!-- m:8d818547f1 -->

