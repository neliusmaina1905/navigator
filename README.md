# Navigator

**Navigator** is a fast and intelligent directory jumper for the command line.  
It learns your habits and lets you instantly jump to your most-used directories with just a few keystrokes.

Built in Rust, Navigator works seamlessly on **Bash, Zsh, Fish, PowerShell, Nushell**, and more.

---

## ✨ Key Features

- Jump to frequently used directories instantly
- Interactive selection with fzf (`zi`)
- View recently visited directories (`navigator recent`)
- See usage statistics (`navigator stats`)
- Clean up old or low-score directories (`navigator cleanup`)
- Custom welcome message support
- Works on all major shells

---

## 🚀 Installation

### Quick Install (Recommended)

```bash
curl -sSfL https://raw.githubusercontent.com/kchepsoo/navigator/main/install.sh | sh
Using Cargo
Bashcargo install --git https://github.com/kchepsoo/navigator navigator
For other methods (Homebrew, Winget, Nix, etc.), check the full installation guide.

📖 Usage
shz foo          # Jump to the best match for "foo"
z foo bar      # Match multiple keywords
zi             # Interactive selection using fzf
navigator recent     # Show recently visited directories
navigator stats      # View directory usage statistics
navigator cleanup    # Remove old or low-score entries
Initialize Navigator in your shell:
Basheval "$(navigator init bash)"   # Bash
eval "$(navigator init zsh)"    # Zsh
navigator init fish | source    # Fish

🛠 Configuration
Navigator is highly configurable. You can customize:

Scoring behavior
Excluded directories
Custom welcome messages
And more

See the Configuration section for details.

❤️ Why Navigator?
I built Navigator because I wanted a fast, personal, and reliable directory jumper that fits my own workflow. While inspired by great tools like z and autojump, I’ve added several features I personally needed (such as stats, recent directories, and cleanup).

🤝 Contributing
Contributions and feedback are welcome!

📄 License
This project is licensed under the MIT License.

Made with ❤️ by Benjamin Korir
text---

### How to Use:

1. Go to your repository on GitHub
2. Click on **README.md**
3. Click the **pencil icon** (Edit)
4. Delete everything in the text box
5. Paste the content above
6. Scroll down and click **Commit changes**

Would you like a slightly **shorter** or **longer** version?