# DeepSeek for Codex

A portable Windows x64 app built with Rust and egui. Set up DeepSeek, switch between Flash and V4 Pro, or restore your previous Codex settings.

## Download

**[Download DeepSeek for Codex for Windows x64 (.exe)](https://github.com/uejosh/deepseek-for-codex/releases/latest/download/DeepSeek-for-Codex.exe)**

Run `DeepSeek-for-Codex.exe` directly. No installer or Rust toolchain is required. The executable is unsigned, so Windows may show an unknown publisher warning.

The [latest release](https://github.com/uejosh/deepseek-for-codex/releases/latest) also includes a ZIP with the app, this guide, the Inter font license and the executable’s SHA-256 checksum.

## Set up Codex

- Launch Codex 0.164 or later at least once. Close Codex before applying changes. For ChatGPT desktop, choose **Quit** from the system tray.
- Select **DeepSeek Flash** for text and images or **DeepSeek V4 Pro** for complex text tasks. Enter a [DeepSeek API key](https://platform.deepseek.com/api_keys) or set DEEPSEEK_API_KEY before first setup.
- Select **Set up DeepSeek** and review the changes. Restart your Codex client afterwards. The configuration is shared across the CLI, desktop app and IDE extension.
- To switch, reopen the app, select the other model, and click **Switch model**. Leave the key field empty to keep your key. You can also replace it and update the current model.

The utility checks the key format locally. It never calls the API to test it. As in the [DeepSeek Windows script](https://api-docs.deepseek.com/quick_start/agent_integrations/codex/), the provider token is saved **in plain text** in config.toml. Protect that file and any backup containing credentials. No API key or GitHub secret is needed to build.

## Changes and recovery

The app uses CODEX_HOME when set, otherwise %USERPROFILE%\.codex. It saves the original config.toml under backup-deepseek, writes models.json, and configures the Responses API at https://api.deepseek.com/. It enables Alpha Search, which may incur charges. Flash also enables Code Mode, Computer Use and Browser Use. Review the [integration guide](https://api-docs.deepseek.com/quick_start/agent_integrations/codex/) before enabling these capabilities.

Initial setup removes conflicting profiles and top-level model overrides and updates legacy provider wire settings. It keeps unrelated settings such as project trust and MCP servers. The model catalog is refreshed on every switch. If a different catalog already exists, move it somewhere safe before setup. Refresh the window after external changes.

**Backup & restore** uses the first backup, including a compatible backup made by the official script. Restoring discards config.toml changes made after setup. Copy anything you need first. If there was no original config.toml, restoring removes the generated file. The app removes the managed model catalog and backup files on restore.

## Build on GitHub

Push to main or select **Run workflow** on the [Windows build](https://github.com/uejosh/deepseek-for-codex/actions/workflows/windows.yml) page. GitHub Actions runs the Rust tests on Windows and builds the executable with the x64 MSVC toolchain. Download **DeepSeek-for-Codex-Windows-x64** under Artifacts on a successful run. A separate Linux job exercises the egui interface on a virtual display with a dummy key in a temporary directory.

The bundled models.json comes from [DeepSeek’s Windows setup script v1.7.0](https://cdn.deepseek.com/api-docs/codex-deepseek-setup-en.ps1). It includes model-specific instructions and tool settings. The app uses this snapshot offline and does not download or run scripts. Inter 3.19 is bundled under the [SIL Open Font License](assets/Inter-LICENSE.txt).

This is an independent utility unaffiliated with DeepSeek or OpenAI.
