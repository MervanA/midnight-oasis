# Midnight Oasis

> A calm dark & light color theme pair inspired by a quiet desert oasis — **Midnight Oasis** for night and **Burning Daylight** for day. Crafted for **VS Code**, **Antigravity**, **Visual Studio**, **Windows Terminal**, and **Vim / Neovim**.

![Midnight Oasis — Dark Theme](assets/showcase-midnight-oasis.jpg)

![Burning Daylight — Light Theme](assets/showcase-burning-daylight.jpg)

---

### Install

#### VS Code & Antigravity
Install from the **Marketplace** / **Open VSX**, or download the `.vsix` from **Releases**:

```bash
code --install-extension midnight-oasis-<version>.vsix
```

Then press `Ctrl+K Ctrl+T` to choose **Midnight Oasis** or **Burning Daylight**.

#### Visual Studio (2022 / 2026)
Download `midnight-oasis-vs-<version>.vsix` from **Releases**, double-click to install, then select **Tools → Theme → Midnight Oasis** or **Burning Daylight**.

#### Windows Terminal
Copy either scheme into your Windows Terminal `settings.json` under `"schemes": [...]`:
- **Dark:** [`terminal/midnight-oasis.json`](terminal/midnight-oasis.json)
- **Light:** [`terminal/burning-daylight.json`](terminal/burning-daylight.json)

#### Vim & Neovim (Standalone — No Plugins Required)
Drop a single `.vim` file onto any machine or remote server (works offline with both truecolor and 256-color terminals):
- **Vim:** copy [`colors/midnight-oasis.vim`](colors/midnight-oasis.vim) or [`colors/burning-daylight.vim`](colors/burning-daylight.vim) to `~/.vim/colors/`
- **Neovim:** copy to `~/.config/nvim/colors/`

Add to your `~/.vimrc` or `~/.config/nvim/init.vim`:
```vim
set termguicolors
colorscheme midnight-oasis   " or burning-daylight
```

---

### License & Support

Released under the [MIT License](LICENSE).

If Midnight Oasis brightens your workflow, feel free to humbly [buy me a coffee](https://buymeacoffee.com/mervana). Thank you!
