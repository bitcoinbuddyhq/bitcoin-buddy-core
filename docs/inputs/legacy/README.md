# Bitcoin Buddy

Signal-based Bitcoin OTC desk bot (P1 buyer + P2 operator IVR).

## Documentation

- [Setup](SETUP.md) — install and run on device
- [Architecture](Architecture.md) — system design
- [Functional spec](Functional.md) — product behavior, including a what-and-why note for each shipped feature
- [Electrum plugin](electrum.md) — optional on-chain wallet on the phone
- [Agent runbook](AGENTS.md) — test gates and QA workflow (~300 tests)
- [Stress QA playbook](docs/qa-stress-playbook.md) — scenario catalog

## Development

```bash
pip install -e ".[dev]"
pytest tests/unit/ -q
pytest tests/stress/ -m "stress and e2e" -k smoke -q   # CI gate
pytest tests/ -q                                        # full suite (~8 min)
```

Dev hub (black-box e2e):

```bash
python -m bitcoin_buddy.dev.hub
pytest tests/e2e/ -m e2e -q
```

## Layout

- `src/bitcoin_buddy/` — application, domain, infrastructure, IVR handlers
- `tests/unit/` — fast in-process tests
- `tests/e2e/` — TCP dev-hub integration tests
- `tests/stress/` — parameterized trade/lot scenarios
