A test build. It works, but expect rough edges.

| System | File | How |
| --- | --- | --- |
| Windows 10 and 11 | `barre-…-setup.exe` | Start it. Windows warns, because nobody signed it: "More info", then "Run anyway". |
| macOS, Apple chips | `barre-…-macos-arm64.dmg` | Open it and double-click "Install Barre". macOS blocks it the first time: allow it in System Settings under "Privacy & Security". |
| Ubuntu, Debian | `barre-…-linux-amd64.deb` | `sudo apt install ./barre-…-linux-amd64.deb` |
| Other Linux | `barre-…-linux-x86_64.tar.gz` | Unpack it and start `bin/barre`. |

Sign in with the address and an app password of your provider. For Google or Microsoft in
the browser you enter your own client, see `docs/providers/`.

Barre says when a newer test build is out. Install it over this one. Your mail stays.
On a Mac, move a Barre that you once dragged to Applications to the Trash.
