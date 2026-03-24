# Discord Image Server Bot

A general-purpose Discord bot built with Rust using [poise](https://github.com/serenity-rs/poise) and [serenity](https://github.com/serenity-rs/serenity). It connects to a SQLite database to provide slash commands that allow users to search for, browse, and directly post images to Discord channels from an external web image server.

## Features

- **`/gif [name]`**: Search for an image from your server with autocomplete. Provides a preview and a button to post it to the channel.
- **`/browse`**: Gives a link to a web interface where you can visually browse the image library and select an image to post to the channel.
- Automatically handles button interactions (`send_gif:` and `web_gif:`) to push the images into the text channel.

## Requirements

- Rust/Cargo
- A SQLite database configured with an `images` table.

### Database Schema Expectation

The bot expects an existing SQLite database. The `autocomplete_image` function queries for `file_path` column in `images` table:

```sql
CREATE TABLE images (
    file_path TEXT NOT NULL
);
```

> **Note**: The `file_path` entries should be relative to the web server's base URL and typically start with a slash (e.g., `/images/my_image.gif`).

## Configuration

Create a `.env` file in the root directory and define the following variables:

```env
# Your Discord bot token
BOT_TOKEN=your_discord_bot_token_here

# The path to your SQLite database
DATABASE_URL=sqlite://path/to/your/database.db

# The base URL of your image hosting server (e.g., https://yourdomain.com)
BASE_URL=https://yourdomain.com
```

## Running the Bot

Clone this repository, apply your configuration in `.env`, and run:

For release build:

```bash
cargo run --release
```
For debug build:
```bash
cargo run
```
## How It Works

1. The bot connects to your SQLite database in WAL (Write-Ahead Logging) mode.
2. It registers its slash commands globally with Discord.
3. When a user runs `/gif`, the autocomplete function queries the `images` table and returns matching file paths.
4. It dynamically builds the full URL using your `BASE_URL` and posts the image link to the channel when the user interacts with the message components.

### Note
This repo is a public version of a private repo. I have not if checked everything works as intended.

This is very much a side/helper project for my personal image server.

Image server repo link: [Image Server](https://github.com/z-tofu/image-server-backend)