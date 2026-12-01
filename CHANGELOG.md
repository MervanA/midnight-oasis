# Changelog

All notable changes to **Midnight Oasis** will be documented in this file.

## [1.1.1] - 2026-12-01

### Added
- **Visual Studio (2022 / 2026)** IDE theme packaging (`visualstudio/pack_vsix.py`) for converting both themes into native `.pkgdef` / `.vsix` packages.

### Fixed
- Packaged VS Code `.vsix` with official `@vscode/vsce` so Marketplace README, changelog, icons, and showcase images render properly.
- Updated extension description and keywords to include Visual Studio, Vim, and Neovim.

## [1.1.0] - 2026-12-01

### Changed
- **Burning Daylight** (Light) redesigned around a single source-of-truth palette in `palettes/burning-daylight.json`, synced across VS Code, Antigravity, Windows Terminal, and Vim / Neovim.
- Replaced the muddy beige chrome (`#F6F3EC` / `#E7E1D5` / `#DAD2C4`) and heavy dark status bar with a clean sunlit ivory-alabaster canvas (`#FAF9F6`) and cohesive stone chrome (`#F3F1EC` → `#ECE9E2` → `#E6E2DA`).
- Restored **Midnight Oasis**'s signature color identity in daylight: rich desert-gold strings (`#9C5B00`), burnt terracotta numbers (`#C4450E`), oasis teal types/brackets (`#007685`), sapphire functions (`#1D4ED8`), vivid orchid keywords (`#8A24B5`), and palm emerald XML tags/inline code (`#0D7A49`).
- Balanced variable foreground contrast (`#3B4254`, `9.5:1`) to match **Midnight Oasis** (`9.1:1`) so syntax colors pop cleanly, with all tokens passing WCAG AA contrast.
- Updated `assets/showcase-burning-daylight.jpg` to reflect the new 1.1.0 palette and sunlit alabaster canvas.
- **Midnight Oasis** (Dark) polish: softened `editorStickyScroll.shadow` (`#00000066`), improved `editor.lineHighlightBackground` visibility (`#2E313B`), lifted normal ANSI terminal colors (`red`, `green`, `blue`, `purple`) for CLI readability, and bumped comment contrast (`#8590A8`, `4.68:1`) to pass WCAG AA.

## [1.0.0] - 2026-11-28

### Added
- **Midnight Oasis** (Dark) color theme for VS Code, Antigravity, Windows Terminal, and Vim / Neovim.
- **Burning Daylight** (Light) companion color theme for VS Code, Antigravity, Windows Terminal, and Vim / Neovim.
- Standalone offline `.vim` colorschemes in `colors/` with truecolor, 256-color fallback, and Neovim Tree-sitter / LSP support.
- Source-of-truth palettes in `palettes/`.
