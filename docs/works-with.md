---
title: Works With
layout: default
nav_order: 3.6
---

# Works With
{: .no_toc }

Third-party apps and tools that work with BlueCaster, as reported by their authors or users in the issues.

{: .warning }
> These tools are **not part of BlueCaster**. The BlueCaster project does not make, test or support them. They are listed only because someone reported that they work with BlueCaster.
>
> - We take no responsibility if a tool does not work, stops working after either program is updated, or causes any problem.
> - Check each project's own license and documentation.
> - Report problems with a tool to that tool's project first.

## Table of contents
{: .no_toc .text-delta }

1. TOC
{:toc}

## Apps and tools

| Tool | What it does with BlueCaster | Needs | License | Reported by |
|:--|:--|:--|:--|:--|
| [EncoDeck](https://github.com/TIANLI0/EncoDeck) | Earbud and headphone control for OPPO, Sony, HUAWEI, Xiaomi and others ([details](#encodeck)) | EncoDeck 1.11.0 or later | GPL-3.0 | Its author, [#194](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/194) |

### EncoDeck

- Earbud and headphone control: battery, noise control, EQ and gestures.
- Connects to the core's pipe as a second client. From there, EncoDeck:
  - shows the stream state and codec,
  - starts and stops profiles,
  - sets the AVRCP volume, and
  - helps assign WinUSB.
- Earbud settings travel over BlueCaster's own Bluetooth link through the RFCOMM passthrough.
- The RFCOMM passthrough needs BlueCaster 2.0.2-beta.10 or later. It has been tried only in the emulator so far.

## Adding a tool

Made or found a tool that works with BlueCaster? Tell us in an [issue](https://github.com/SeiyaFunaokaJP/BlueCaster/issues) with:

- its name and a link,
- its license,
- what it does with BlueCaster, and
- the versions you tried.

A listing here is not a review or an endorsement.

## For tool authors

Tools talk to the core over the same per-user named pipe as the BlueCaster window. **[Integration (IPC)](integration)** describes:

- the protocol,
- the methods meant for tools,
- the RFCOMM passthrough, and
- the compatibility rules (feature check, the pipe's rename in 3.0.0).

{: .note }
The protocol and the core may still change between versions.
