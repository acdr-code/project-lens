```text
                  _           _        _
  _ __  _ __ ___ (_) ___  ___| |_     | | ___ _ __  ___
 | '_ \| '__/ _ \| |/ _ \/ __| __|____| |/ _ \ '_ \/ __|
 | |_) | | | (_) | |  __/ (__| ||_____| |  __/ | | \__ \
 | .__/|_|  \___// |\___|\___|\__|    |_|\___|_| |_|___/
 |_|           |__/
```

# Project-lens

![Linux CI](https://github.com/acdr-code/project-lens/actions/workflows/linux.yml/badge.svg)
![Windows CI](https://github.com/acdr-code/project-lens/actions/workflows/windows.yml/badge.svg)
![macOS CI](https://github.com/acdr-code/project-lens/actions/workflows/macos.yml/badge.svg)
![License](https://img.shields.io/badge/license-MIT-green)

A desktop application for keeping an eye on your projects.

Project-lens brings together useful information about your local Git repositories and their GitHub counterparts in one place. Instead of jumping between your terminal, GitHub and different project folders, you can get a quick overview from a single application.

The project is built with Rust and Iced, with Python handling its AI-related functionality.

> [!WARNING]
> **Project-lens is currently under active development.**
>
> This project is not yet complete. Some features may be missing, changed, or unstable.

## Features

- **Project Overview:** Keep track of your registered local projects.
- **Git Integration:** View repository information such as the current branch, available branches and latest local commit.
- **GitHub Integration:** Get information about your remote repository, including its default branch and other repository details.
- **AI Analysis:** Get an AI-generated overview of your project's README.
- **Credential Storage:** Store your API key using your operating system's credential storage instead of keeping it in the project configuration files.

## Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Main application and logic |
| Iced | Desktop user interface |
| Python | AI-related functionality |
| Git2 | Local Git repository information |
| Octocrab | GitHub API integration |
| OpenRouter | AI model access |
| Keyring | Secure credential storage |

## Requirements

Before building Project-lens, make sure you have:

- Rust and Cargo installed.
- Python 3 installed.
- GNU Make installed.
- Git installed.
- A working internet connection for downloading dependencies and accessing GitHub and OpenRouter.

For AI functionality, you'll also need your own OpenRouter API key. AI analysis is optional; the rest of the application can be used without it.

On Linux, a Secret Service-compatible credential provider must be available for API key storage.

## Getting Started

Clone the repository:

```bash
git clone https://github.com/acdr-code/project-lens.git
cd project-lens
```

### Building

Project-lens uses a Makefile to simplify the build process.

Check the available commands:

```bash
make help
```

#### Build the application
- Linux:
```
make buildin-linux
```
- macOS:
```
make buildin-macos
```
- Windows:
```
make buildin-windows
```

After a successful release build, the executable will be available in:

```text
target/release/
```

## AI Configuration

Project-lens uses OpenRouter to access AI models.

You provide your own API key, which is stored through your operating system's credential manager. The key is not intended to be stored in project configuration files or committed to Git.

The Python component receives the key when an AI analysis is requested.

You can use the application without configuring an API key; AI analysis simply won't be available.

## TODO

- [ ] Making a setting page
- [ ] Selectable options for AI-Analyze
- [ ] Graph view for local commits

## Contributing

Project-lens is an open-source project, and contributions are welcome.

If you find a bug, have an idea, or want to improve something, feel free to open an issue or submit a pull request.

For larger changes, opening an issue first is a good way to discuss the idea before spending time implementing it.

## License

Project-lens is licensed under the MIT License. See [LICENSE](LICENSE) for details.
