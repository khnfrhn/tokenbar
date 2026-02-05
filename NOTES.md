# TokenBar Technical Notes

## OAuth Token Location (Windows)

**File:** `%APPDATA%\Claude\config.json`
**Key:** `oauth:tokenCache`
**Encryption:** Electron safeStorage (NOT plain DPAPI)
**Prefix:** `djEw` (base64 for "v10" - Electron's version marker)

### The Problem

Electron's `safeStorage` wraps DPAPI with additional processing. Plain DPAPI decryption fails:
```
[System.Security.Cryptography.ProtectedData]::Unprotect(...) → "The data is invalid"
```

### What We Tried

1. **Windows Credential Manager** - Claude doesn't store tokens there (contrary to Grok's macOS-based suggestion)
2. **Plain DPAPI decryption** - Fails because Electron adds its own format
3. **Claude CLI `/usage`** - Command doesn't exist

### Potential Solutions

1. **Electron safeStorage format** - Research how Electron wraps DPAPI, implement compatible decryption
2. **IPC with Claude Desktop** - If Claude exposes a local socket/API
3. **Browser DevTools** - Extract token from running Claude Desktop (hacky but works)
4. **External auth flow** - Implement own OAuth flow to get token directly from Anthropic

### Current Status

App works with **local stats fallback** — shows historical token counts from `~/.claude/stats-cache.json`.
Real-time rate limit tracking requires cracking the Electron safeStorage encryption.

### API Endpoints (from Grok, for when we get the token)

- `GET /workspaces` → get workspace ID
- `GET /workspaces/{id}/usage?start_date=YYYY-MM-DD&end_date=YYYY-MM-DD`
- Check headers for live rate limits:
  - `anthropic-ratelimit-input-tokens-remaining`
  - `anthropic-ratelimit-output-tokens-remaining`

### Research Links

- Electron safeStorage: https://www.electronjs.org/docs/latest/api/safe-storage
- Chromium EncryptedString format: Look at Chromium source for decryption
