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

## Switch back to OpenAI

1. Quit Codex and ChatGPT using the Windows system tray. Close running Codex CLI and IDE sessions.
2. Open the utility and select **Backup & restore → Restore OpenAI**. This also works if v1.0.0 already removed the backup. You do not need to set up DeepSeek again or enter another API key.
3. Confirm the change. Once you see **OpenAI provider restored**, reopen your desktop app and start a new chat. Sign in with ChatGPT if prompted.

With a backup, the utility starts from your original settings, including compatible backups from the DeepSeek script. **Changes made after setup are discarded**, so copy any settings you want to keep first. If you had no config.toml before setup, the utility writes a minimal file selecting OpenAI. Without a backup it repairs the current file.

Restore selects Codex’s built-in OpenAI provider, keeps an existing GPT model when possible and clears overrides for the custom catalog, non-GPT model, endpoint, active profile and API-only login. As during setup, legacy provider entries using `wire_api = "chat"` are updated to `responses` so Codex can load the file. The utility removes the managed DeepSeek catalog and checks the written settings before retiring the backup. It leaves your sign-in files and chat history alone. When it needs to modify the source settings, it saves a copy in a **before-openai-** folder inside your Codex folder. Keep it private because it can contain API keys.

If a new chat still shows DeepSeek, compare the Codex folder shown under **Backup & restore** with the one your desktop app uses. A different CODEX_HOME, WSL environment, project configuration or managed policy can select different settings. See [Codex configuration](https://learn.chatgpt.com/docs/config-file/config-reference).

## Build on GitHub

Push to main or select **Run workflow** on the [Windows build](https://github.com/uejosh/deepseek-for-codex/actions/workflows/windows.yml) page. GitHub Actions runs the Rust tests on Windows, verifies the model list and new chat selection using the Codex app server in a temporary folder, and builds the executable with the x64 MSVC toolchain. Download **DeepSeek-for-Codex-Windows-x64** under Artifacts on a successful run. A separate Linux job exercises the egui interface on a virtual display with a dummy key in a temporary directory.

The bundled models.json comes from [DeepSeek’s Windows setup script v1.7.0](https://cdn.deepseek.com/api-docs/codex-deepseek-setup-en.ps1). It includes model-specific instructions and tool settings. The app uses this snapshot offline and does not download or run scripts. Inter 3.19 is bundled under the [SIL Open Font License](assets/Inter-LICENSE.txt).

This is an independent utility unaffiliated with DeepSeek or OpenAI.
