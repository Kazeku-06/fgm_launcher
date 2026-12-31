# Security Policy

## What This App Does

FGM Launcher is an open-source Windows desktop application that spoofs Discord's
game detection by spawning a small helper process with the same executable name as
a game in Discord's detectable-games database.

**It does not:**
- Modify Discord or any other application
- Inject code into any process
- Access, read, or transmit your personal data
- Store credentials or tokens
- Make any network requests except to `discord.com/api/v9/applications/detectable`
  to fetch the public game list

All source code is publicly available and auditable at:
https://github.com/Kazeku-06/fgm_launcher

## Windows SmartScreen Warning

When you first run `fgm-launcher.exe`, Windows may show a SmartScreen warning.
This is expected behavior for unsigned open-source applications and does not
indicate malware. To proceed:

1. Click **"More info"**
2. Click **"Run anyway"**

The warning appears because the binary lacks a paid code signing certificate,
not because it is dangerous. You can verify the binary by building it from
source yourself.

## Reporting a Vulnerability

If you discover a security vulnerability, please open an issue at:
https://github.com/Kazeku-06/fgm_launcher/issues

Label the issue **[SECURITY]** in the title. Do not include exploit details
in the public issue — describe the category of vulnerability and we will
follow up privately.

## Supported Versions

| Version | Supported |
|---------|-----------|
| 0.3.x   | Yes       |
| < 0.3.0 | No        |

## Third-Party Dependencies

- **Tauri** (MIT / Apache-2.0) — desktop app framework
- **reqwest** (MIT / Apache-2.0) — HTTP client
- **WebView2** (Microsoft) — required Windows component for the UI
