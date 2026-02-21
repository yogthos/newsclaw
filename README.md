# Newsclaw

A ZeroClaw-based news intelligence system that monitors Telegram channels, classifies incoming signals by priority, researches them via SearXNG, and produces structured intelligence briefs with credibility scoring, narrative threading, and material dialectical analysis.

## Prerequisites

- [Rust](https://rustup.rs/) (1.85+)
- [ZeroClaw](https://github.com/zeroclaw-labs/zeroclaw) (`cargo install zeroclaw`)
- A self-hosted [SearXNG](https://docs.searxng.org/) instance
- A Telegram bot token (from [@BotFather](https://t.me/BotFather))
- A [DeepSeek](https://platform.deepseek.com/) API key

## Setup

1. **Clone and build:**

   ```sh
   git clone <repo-url> newsclaw && cd newsclaw
   cargo build --release
   ```

2. **Configure environment variables:**

   ```sh
   cp .env.example .env
   ```

   Edit `.env` and fill in your keys:

   | Variable | Description |
   |---|---|
   | `DEEPSEEK_API_KEY` | DeepSeek API key |
   | `NEWSCLAW_TELEGRAM_BOT_TOKEN` | Telegram bot token from @BotFather |
   | `NEWSCLAW_OUTPUT_CHANNEL` | Telegram channel ID for posting briefs (e.g. `-1001234567890`) |
   | `NEWSCLAW_SEARXNG_URL` | SearXNG instance URL (default: `http://localhost:8888`) |
   | `NEWSCLAW_MONITOR_CHANNELS` | Comma-separated Telegram channel IDs to monitor |

3. **Verify SearXNG is reachable:**

   ```sh
   curl "http://localhost:8888/search?q=test&format=json"
   ```

4. **Add the Telegram bot** as a member to both the monitored channels and the output channel.

Alternatively, run the setup script which builds, tests, and checks SearXNG connectivity:

```sh
./scripts/setup.sh
```

## Usage

Start the ZeroClaw daemon:

```sh
zeroclaw agent --config zeroclaw.toml
```

Newsclaw will:

1. **Monitor** configured Telegram channels 24/7
2. **Classify** each incoming message as NOISE / LOW / MEDIUM / HIGH priority
3. **Research** MEDIUM and HIGH signals by searching SearXNG for related articles
4. **Scrape** full article text for HIGH priority signals
5. **Analyze** with credibility scoring, narrative threading, and material dialectical analysis
6. **Deliver** briefs to the output Telegram channel and save as markdown in `briefs/`

### Digest Schedule

- **Every 4 hours** -- consolidated digest of accumulated signals, grouped by topic
- **Daily at 00:00 UTC** -- 24-hour summary with signal counts and top narratives

### Output

Briefs are saved as markdown files in the `briefs/` directory:

```
briefs/brief-high-20260220-143022.md    # Real-time mini-brief
briefs/digest-20260220-160000.md        # 4-hour consolidated digest
briefs/daily-20260220.md                # Daily summary
```

## Project Structure

```
├── Cargo.toml                 # Workspace root
├── zeroclaw.toml              # Daemon config (provider, channels, memory, heartbeat)
├── IDENTITY.md                # Agent persona and analytical framework
├── HEARTBEAT.md               # Periodic task schedule
├── .env.example               # Environment variable template
├── briefs/                    # Markdown output directory
├── scripts/setup.sh           # Build + connectivity check
└── crates/
    ├── news_fetcher/          # SearXNG search + article scraping (Tool trait)
    │   └── src/
    │       ├── types.rs       # SearchResult, SearxngResponse, Article
    │       ├── searxng.rs     # SearXNG JSON API client
    │       ├── scraper.rs     # Readability-based article extraction
    │       └── tool.rs        # news_search and news_scrape Tool implementations
    └── brief_synthesizer/     # Signal classification + analysis + brief generation
        └── src/
            ├── types.rs       # Priority, Credibility, NarrativeType, Signal, Brief, Digest
            ├── classifier.rs  # Signal priority classification prompts + parsing
            ├── analyzer.rs    # Credibility, narrative, dialectical analysis prompts
            ├── brief.rs       # Markdown formatting for mini-briefs and digests
            └── digest.rs      # Topic grouping and digest synthesis
```

## Configuration

### `zeroclaw.toml`

- **Provider**: DeepSeek (`deepseek-chat`, temperature 0.3)
- **Memory**: SQLite with keyword search (upgrade to hybrid vector+keyword when an embedding endpoint is available by setting `embedding_provider` and adjusting weights)
- **Channel**: Telegram with bot token from env
- **Heartbeat**: 4-hour interval for digest generation
- **Security**: Workspace-scoped with explicit tool allowlist

### `IDENTITY.md`

Defines the agent persona as a Senior Intelligence Analyst with:

- Signal classification framework (NOISE / LOW / MEDIUM / HIGH)
- Credibility scoring (Verified / Unconfirmed / Disputed)
- Narrative typing (Thread / Conflict / Pivot)
- Material dialectical analysis requirements

## Testing

```sh
cargo test
```

All tests use `wiremock` for HTTP mocking -- no external services required.

## License

TBD
