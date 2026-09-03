# 0003 — Run BB on one phone

Each P2 instance must stay on one Android phone with no BB server. We rejected a hosted or container runtime, lock files, package-only Electrum, remote wallet RPC, and automated Lightning because they add moving parts the phone PoC already proved unnecessary.

- Python 3.11+ asyncio
- Hatchling
- httpx
- aiosqlite
- tzdata
- pytest, pytest-asyncio, Ruff
- SQLite WAL
- ports and adapters
- TCP dev hub
- Termux plus Debian proot, OpenJDK 21, signal-cli ≥ 0.14.5
- Electrum plugin off by default; signed upstream 4.8.1 tarball; local JSON-RPC

The project check is `ruff check src tests && pytest tests/unit/ -q` after `pip install -e ".[dev]"`.
