# 🦀 Todo CLI

A simple and efficient command-line todo manager built with Rust. Manage your daily tasks with ease using this lightweight CLI tool.

## Features

- ✅ **Add tasks** with descriptions
- ✏️ **Edit existing tasks** by ID
- 📋 **List all tasks** with status indicators
- ✔️ **Mark tasks as done**
- 🗑️ **Delete tasks** by ID
- 🧹 **Clear all completed tasks**
- 💾 **Persistent storage** using JSON
- 🎨 **Colorful output** for better readability
- ⏰ **Timestamps** for task creation

## Prerequisites

- [Rust](https://rustup.rs/) (latest stable version)
- Cargo (comes with Rust)

### Installing Rust

If you don't have Rust installed, you can install it using:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then restart your terminal or run:
```bash
source ~/.cargo/env
```

## Installation & Setup

1. **Clone or download this repository:**
   ```bash
   git clone <repository-url>
   cd todo_cli
   ```

2. **Build the project:**
   ```bash
   cargo build --release
   ```

3. **Install globally (optional):**
   ```bash
   cargo install --path .
   ```

   After installation, you can run the tool from anywhere using just `todo_cli` instead of `cargo run --`.

## Usage

### Basic Commands

```bash
# Run with cargo (if not installed globally)
cargo run -- <command>

# Or if installed globally
todo_cli <command>
```

### Available Commands

#### Add a new task
```bash
cargo run -- add "Buy groceries"
cargo run -- add "Finish the project documentation"
```

#### List all tasks
```bash
cargo run -- list
```
Output example:
```
Your Tasks🎯:
[1] ❌ Buy groceries
[2] ✔️  Finish the project documentation
```

#### Edit a task
```bash
cargo run -- edit 1 "Buy groceries and vegetables"
```

#### Mark a task as done
```bash
cargo run -- mark-done 1
```

#### Delete a task
```bash
cargo run -- delete 1
```

#### Clear all completed tasks
```bash
cargo run -- clear-done
```

### Help

To see all available commands and options:
```bash
cargo run -- --help
```

## Data Storage

- Tasks are stored in a `tasks.json` file in the current directory
- The file is created automatically when you add your first task
- Tasks include timestamps and unique IDs
- Data persists between sessions

## Project Structure

```
todo_cli/
├── Cargo.toml          # Project dependencies and metadata
├── Cargo.lock          # Dependency lock file
├── src/
│   └── main.rs         # Main application code
├── target/             # Build artifacts (created after building)
└── README.md           # This file
```

## Dependencies

- **clap**: Command-line argument parsing
- **serde/serde_json**: JSON serialization/deserialization
- **colored**: Terminal output coloring
- **chrono**: Date and time handling

## Development

### Running in development mode
```bash
cargo run -- add "Test task"
```

### Building for release
```bash
cargo build --release
```

The compiled binary will be available at `target/release/todo_cli`.

### Running tests
```bash
cargo test
```

## Troubleshooting

### Common Issues

1. **"No tasks yet!" message**: This is normal when you haven't added any tasks yet.

2. **"Task with ID X not found"**: Make sure you're using the correct task ID from the list command.

3. **Permission errors**: Ensure you have write permissions in the directory where you're running the CLI.

4. **Build errors**: Make sure you have the latest stable version of Rust installed.

### Getting Help

If you encounter any issues:
1. Check that all dependencies are properly installed
2. Ensure you're using the correct command syntax
3. Verify that the `tasks.json` file isn't corrupted (you can safely delete it to start fresh)

## License

This project is open source. Feel free to use, modify, and distribute as needed.

## Contributing

Contributions are welcome! Feel free to:
- Report bugs
- Suggest new features
- Submit pull requests
- Improve documentation

---

**Happy task managing! 🎯**
