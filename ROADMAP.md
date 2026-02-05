# TokenBar Roadmap

## Phase 1: Foundation (Week 1)

### Day 1-2: Project Setup
- [ ] Initialize Tauri + React project
- [ ] Set up TypeScript, Tailwind CSS
- [ ] Create basic system tray icon
- [ ] Configure GitHub repo (public)

### Day 3-4: Data Layer
- [ ] Build local stats reader (`stats-cache.json`)
- [ ] Implement Claude OAuth API client (when creds exist)
- [ ] Create unified UsageData type
- [ ] Add refresh mechanism

### Day 5-7: UI
- [ ] Design tray icon states (percentage bars)
- [ ] Build popup window component
- [ ] Show session/weekly usage bars
- [ ] Display reset countdown timers

## Phase 2: Polish (Week 2)

### Day 8-9: UX Improvements
- [ ] Settings window (refresh interval, startup)
- [ ] Auto-start on Windows login
- [ ] Notification system (80%/95% warnings)
- [ ] Error handling + offline states

### Day 10-11: Build & Release
- [ ] Windows code signing (optional)
- [ ] Create MSI/EXE installer
- [ ] Write installation docs
- [ ] GitHub Release v0.1.0

### Day 12-14: Launch
- [ ] Post on Twitter/X
- [ ] Post on Reddit (r/ClaudeAI, r/vscode)
- [ ] Submit to HN
- [ ] Share in Clawdbot Discord

## Phase 3: Expand (Month 2+)

### More Providers
- [ ] OpenAI Codex support
- [ ] Cursor usage tracking
- [ ] Gemini support

### Advanced Features
- [ ] Multiple account switcher
- [ ] Usage history charts
- [ ] Cost estimation
- [ ] Widget mode (always on top)

---

## Success Metrics

- [ ] 100+ GitHub stars (week 1)
- [ ] Featured in a newsletter
- [ ] Peter notices it 👀
- [ ] First external contributor

## Notes

Building in public means sharing progress:
- Tweet daily updates
- Record short build videos
- Write a "building TokenBar" blog post
