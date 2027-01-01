<div align="center">
  <img src="./docs/banner_v2.png" alt="banner" width=500/>

</br>
</br>
<i>"For Danna Libreros: The ever enduring love of my life"</i>
</br>
</br>

<p>
  <a href="https://www.rust-lang.org/"><img src="https://badgen.net/badge/Rust/2024%20Edition/D66491?style=pill&icon=rust&labelColor=060A19" alt="Rust" /></a>
  <a href="https://tokio.rs/"><img src="https://badgen.net/badge/Tokio/Async%20Runtime/D66491?style=pill&icon=terminal&labelColor=060A19" alt="Tokio" /></a>
  <a href="https://diesel.rs/"><img src="https://badgen.net/badge/Diesel/ORM/D66491?style=pill&icon=postgresql&labelColor=060A19" alt="Diesel" /></a>
  <a href="https://rig.rs/"><img src="https://badgen.net/badge/Rig/Agentic%20Core/D66491?style=pill&icon=dependabot&labelColor=060A19" alt="Rig" /></a>
  <a href="https://www.postgresql.org/"><img src="https://badgen.net/badge/PostgreSQL/pgvector/D66491?style=pill&icon=postgresql&labelColor=060A19" alt="PostgreSQL" /></a>
  <a href="https://github.com/Yenterick/nannai/blob/main/LICENSE"><img src="https://badgen.net/badge/License/MIT/D66491?style=pill&icon=github&labelColor=060A19" alt="MIT License" /></a>
</p>

Your local desktop netrunner. Nannai is a Rust-powered agentic workflow engine that wires directly into your OS, local files, and native tools—giving an autonomous AI direct neural-link access to automate and orchestrate everything on your machine.

</div>

---

<p align="center">
  <img src="./docs/nannai_hd.png" alt="nannai" align="left" width="150" hspace="24" vspace="8" />
  <br>
  <br>
  <br>
  Inspired by my girlfriend, Danna Libreros, to whom this project is dedicated in its own way. It carries a piece of her soul: the beautiful exception amidst so much messy code hehe, along with her intelligence, warmth, gentleness, and that gorgeous laugh.
  <br clear="left" />
</p>

---

### Entity Relationship Diagram (ERD)

Nannai splits its persistence by the shape of the data:

- **PostgreSQL** holds `chats`, `semantic_memory` (short facts and preferences) and `knowledge_chunks` (ingested PDF text with `pgvector` embeddings for similarity search).
- **MongoDB** holds `messages` and `chat_counters`, which hands out each message's `turn_index` within a chat.
- **Redis** caches recent chat history with a time-to-live.

The links between `chats` and the MongoDB collections are logical: the application maintains them, not the databases.

<p align="center">
  <img src="./docs/nannai-er-diagram.png" alt="er diagram" width="600">
</p>

---

### Architecture Diagram

Nannai follows a pragmatic hexagonal (ports and adapters) architecture, adapted to fit Rust rather than applied by the book:

- **Domain** defines the agent, the models, the prompts and the ports for the LLM, embeddings, cache, repositories and tool registry.
- **Application** holds the services for memory, knowledge, semantic memory, files, processes, PDFs and web research.
- **Infrastructure** and the other adapters connect those ports to PostgreSQL, MongoDB, Redis, an OpenAI-compatible provider and the Rig tools. Langfuse provides optional tracing.
- **Presentation** is the Ratatui terminal interface.

On each turn the agent loads recent history, calls the model, runs any tools it asks for and repeats until it has a final answer or reaches the step limit.

<p align="center">
  <img src="./docs/nannai-architecture-diagram.png" alt="architecture diagram">
</p>

---

## How to Run

### Requirements

- A recent stable [Rust](https://rustup.rs/) toolchain (2024 edition) and a C compiler.
- [Docker](https://docs.docker.com/get-docker/) with Docker Compose.
- An API key for OpenAI or a compatible provider, such as NVIDIA.
- Optional: a [Tavily](https://tavily.com/) API key for web research.

### 1. Configure

```bash
git clone https://github.com/Yenterick/nannai.git
cd nannai
cp .env.example .env
```

Then edit `.env`:

| Variable | What to set |
| --- | --- |
| `OPENAI_API_KEY` | Your provider's API key |
| `TAVILY_API_KEY` | Optional, only for web research |
| `PROVIDER`, `EMBEDDING_PROVIDER` | `openai` (default) or `nvidia` |
| `OPENAI_BASE_URL` | For NVIDIA, `https://integrate.api.nvidia.com/v1` |
| `MODEL`, `EMBEDDING_MODEL` | The chat and embedding models to use |

### 2. Start the services

```bash
docker compose up -d
```

This starts the databases, runs the migrations and brings up Langfuse at `http://localhost:3000` (login details are in `.env`).

### 3. Run Nannai

```bash
cargo run --release
```

Press `Enter` to send a message, and `Esc` or `Ctrl+Q` to exit.

> [!WARNING]
> Nannai can run commands and write files without asking first. The passwords in `.env.example` are for local development only.

---

## Author

- [@Yenterick](https://github.com/Yenterick)

## License

This project is licensed under the MIT License — see the [LICENSE](./LICENSE) file for details.
