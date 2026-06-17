\# krn Terminal Layout Engine 🚀



A lightning-fast, custom interactive terminal shell wrapper built completely in Rust. Featuring a smooth, modern dropdown completion menu and real-time syntax highlighting.



\## ✨ Features

\* \*\*Interactive Dropdown Menu:\*\* Hit `\[TAB]` to pull up a sleek file/folder suggestion grid. Use `\[Arrow Keys]` or `\[TAB]` to navigate, and `\[Enter]` to instantly lock it into your command line.

\* \*\*Live Syntax Highlighting:\*\* Dynamic colors render keywords, numbers, and strings instantly as you type.

\* \*\*Layout Switch:\*\* Tap `\[F2]` to cleanly toggle the auto-fill engine on or off instantly.



\---



\## 💾 Standalone Download



If you are running an \*\*x86\_64 Windows Architecture\*\*, you can skip the Rust build tools and run the pre-compiled native binary directly:



\### 📥 \*\*\[Download krn.exe v0.1.0](https://github.com/FeroanicDaGreat/krn/releases/download/v0.1.0/krn.exe)\*\*



> \[!WARNING]

> ### ⚠️ System Path Disclaimer

> This engine acts as a low-level presentation layer wrapper. In order to process background commands, \*\*it relies on Windows PowerShell (`powershell.exe`) being installed and fully accessible within your machine's system environment path variable (`PATH`).\*\* > 

> \*Standard Windows 10 \& Windows 11 machines have this configured correctly by default out-of-the-box.\*



\---



\## 🛠️ How to Run from Source



If you prefer to compile the binaries locally on your own machine:



1\. Clone this repository to your machine.

2\. Ensure you have the Rust toolchain installed.

3\. Open your terminal and build the optimized production release:

&#x20;  ```cmd

&#x20;  cargo build --release

