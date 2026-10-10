# Signal — ToS, enforcement, and throttle limits

> Companion: [`Architecture.md`](Architecture.md) §13.1 · [`SETUP.md`](SETUP.md) · [`Idea.md`](Idea.md)

Bitcoin Buddy uses **signal-cli** as a linked device on the P2 operator’s personal Signal account. Signal is the only UI for P1/P1C; there is no official Signal bot API. This document summarizes Terms of Service compatibility, what enforcement looks like in practice, known throttle limits, and how each Bitcoin Buddy flow maps to risk.

**This is not legal advice.** Signal does not publish enforcement thresholds; limits below are inferred from public ToS text, signal-cli community reports, and operator write-ups (notably [Healthchecks.io’s Signal integration post](https://blog.healthchecks.io/2023/01/how-healthchecks-sends-signal-notifications/)).

---

## How Bitcoin Buddy uses Signal

```
Signal app (primary, P2’s phone)
       ↕
signal-cli daemon  ← linked device (JSON-RPC / TCP)
       ↕
Bitcoin Buddy Python bot
```

| Component | Role |
| --- | --- |
| Signal app | Primary device; QR-pairs signal-cli once |
| signal-cli | Sends/receives messages programmatically |
| Bitcoin Buddy | Menu IVR, trade state machine, scheduled reminders |

Setup: [`SETUP.md`](SETUP.md) · [`scripts/link_signal.sh`](scripts/link_signal.sh)

---

## Terms of Service compatibility

Signal’s [Terms of Service](https://signal.org/legal/) prohibit:

| ToS clause | Bitcoin Buddy relevance |
| --- | --- |
| **Auto-messaging, bulk messaging** | Bot auto-replies during active sessions; SIP reminders; broadcast sales |
| **Unauthorized use of Services** | signal-cli is an unofficial client, not maintained by Signal |
| **Automated account means** | Linked device running 24×7 daemon |
| **Sell/rent/charge for Services** | Gray area — P2 charges a bitcoin premium, not for Signal access itself |

Signal Support’s stated position on signal-cli (via Healthchecks.io, 2023): they **do not support it** and **cannot provide support for it** — they have **not** publicly stated that signal-cli is banned.

**Bottom line:** Bitcoin Buddy is **not clearly ToS-compliant** by a straightforward reading. Many operators run low-volume signal-cli integrations for years, but that is tolerance in practice, not permission.

---

## What Signal actually enforces

Enforcement is **automated**, not a human review of “is this Bitcoin Buddy?” Signal does not publish a “signal-cli = ban” policy.

| Mechanism | What happens | Usually permanent? |
| --- | --- | --- |
| **Rate limit (HTTP 413)** | Sends fail; may include a challenge token | Often temporary; can persist for days |
| **CAPTCHA challenge** | Must solve and submit via `submitRateLimitChallenge` | Temporary lift after successful submit |
| **“User is not registered”** | Account appears deregistered on the server | Usually **recoverable** (re-register + SMS) |
| **Protocol deprecation** | Outdated clients unlinked (e.g. SPQR, March 2026) | Fixable by updating signal-cli + re-registering |
| **Inactivity deregistration** | Long periods without `receive` / daemon activity | Recoverable via re-register |
| **Hard number block** | Re-register fails (403, registration blocked) | **Possibly permanent**; poorly documented |

Signal-Server includes a private **“abusive-message-filter”** module (closed source). Community operators believe it drives many rate-limit decisions, especially for first messages to new recipients and identical text sent to many contacts.

---

## Throttle limits (known and observed)

Signal **does not publish official numeric limits**. The table below collects **observed** behavior from signal-cli issues and operator reports. Treat all numbers as approximate and subject to change.

### Outbound messaging

| Limit / behavior | Observed value | Source / notes |
| --- | --- | --- |
| Rate-limit error code | `413 Rate limit exceeded` | Common on automated sends |
| Send rate (historical) | ~1 msg/sec worked for months | [Healthchecks.io](https://blog.healthchecks.io/2023/01/how-healthchecks-sends-signal-notifications/) (2021–2022) |
| Send rate (recent) | ~1 msg / 10 sec → limit after ~10 msgs | [signal-cli #1911](https://github.com/AsamK/signal-cli/issues/1911) (2026) |
| First message to new recipient | Highest friction; often requires CAPTCHA | Healthchecks.io; abusive-message-filter theory |
| After first message delivered | Subsequent messages to same contact usually stable | Healthchecks.io onboarding workaround |
| Identical message to many recipients | Triggers limits quickly | [signal-cli #1603](https://github.com/AsamK/signal-cli/issues/1603) (~100 colleagues, then hard lock) |
| CAPTCHA solves per window | ~2 per 12 hours (then rate-limited again) | [signal-cli #1497](https://github.com/AsamK/signal-cli/issues/1497) (RateLimiters.java reference) |
| CAPTCHA solve constraint | Must submit from **same IP** as browser solve | signal-cli wiki / issue reports |
| Challenge CAPTCHA URL | `https://signalcaptchas.org/challenge/generate.html` | [signal-cli man page](https://github.com/AsamK/signal-cli/blob/master/man/signal-cli.1.adoc) |

**Recovering from a rate limit:**

```bash
# 1. Solve CAPTCHA at https://signalcaptchas.org/challenge/generate.html
# 2. Copy the signalcaptcha://... token from the "Open Signal" link
signal-cli -a +E164 submitRateLimitChallenge \
  --challenge CHALLENGE_TOKEN_FROM_ERROR \
  --captcha 'signalcaptcha://...'
```

If 413 persists after CAPTCHA, operators report waiting out the lockout (hours to days) or, in severe cases, switching to a **new phone number** ([#1603](https://github.com/AsamK/signal-cli/issues/1603)).

### Registration and account lifecycle

| Limit / behavior | Observed value | Notes |
| --- | --- | --- |
| Registration retries | `429 RegistrationRetryException` after too many attempts | Wait (1h–1d+) before retrying |
| Official client deprecation | ~3 months; then server may make breaking changes | signal-cli typically 1–2 months behind — **keep updated** |
| SPQR capability | Required since server update ~March 2026 | signal-cli ≥ 0.14.1; run `receive` regularly |
| Inactivity | Accounts with no server contact may deregister | Run daemon/`receive` continuously |
| VoIP / virtual numbers | High failure / quick ban rate | Community reports; avoid for P2 account |
| Linked devices per account | Up to 5 (Signal policy) | signal-cli counts as one linked device |

### signal-cli maintenance requirements

| Requirement | Why |
| --- | --- |
| Keep signal-cli **current** (within ~3 months of Signal releases) | Outdated clients get unregistered ([#1993](https://github.com/AsamK/signal-cli/issues/1993)) |
| Run **daemon** or **`receive`** continuously | Encryption, group sync, and server capability flags depend on it |
| Keep **primary Signal app** updated and occasionally online | Primary device drives account health; stale primary can cascade to linked devices |

---

## Bitcoin Buddy feature risk map

| Flow | Initiation | Approx. volume | Risk |
| --- | --- | --- | --- |
| P1 types `trade` → menu IVR | User-initiated | 1:1, low | **Lower** |
| Normal inactive chat | Human (P2) | 1:1 | **None** (bot silent) |
| SIP installment prompts | Bot-initiated (scheduled) | 1:1 per P1 | **Moderate** |
| Trade status / expiry notices | Bot-initiated | 1:1 | **Moderate** |
| **Broadcast sale** to all whitelisted P1s | P2-initiated, multi-recipient | N contacts at once | **High** — closest to announcement-bot pattern (mitigated by 15s pacing per recipient) |
| New whitelist onboarding | First bot message to contact | 1:1, new recipient | **Moderate–high** (first-message filter) |

The Dunbar-scale whitelist (~10–20 P1s, not strangers) reduces but does not eliminate risk. Using the P2’s **personal phone number** means any enforcement affects normal Signal use — there is no separate “bot identity.”

---

## Operator mitigations

1. **Keep signal-cli updated** and the daemon running with continuous `receive`.
2. **Prefer user-initiated flows** — P1 sends `trade` before bot outbound; avoid cold outbound to new contacts where possible.
3. **Avoid broadcast** unless necessary; if used, expect CAPTCHAs and rate limits.
4. **Pace sends** — do not burst messages; broadcast offers are paced at 15 seconds per recipient, and all sends remain serialized through one outbound queue.
5. **Use a real mobile number** for P2, not VoIP.
6. **Monitor for 413 / “not registered”** — have a re-register procedure ready ([`SETUP.md`](SETUP.md)).
7. **Do not retry registration in a loop** — triggers 429 registration rate limits.

Healthchecks.io’s proven workaround for new recipients: ask the user to **send the first message** from their side before the bot replies. Bitcoin Buddy’s `trade` keyword aligns with this pattern.

---

## Decision log (project)

| Date | Decision |
| --- | --- |
| MVP | signal-cli linked device; risk accepted per-operator |
| Scope | No bulk messaging to strangers; whitelist-only Dunbar scale |
| Open | Whether broadcast sales remain acceptable given enforcement risk |

See also [`Idea.md`](Idea.md) §8 open question #2 and [`Architecture.md`](Architecture.md) §13.1.

---

## References

- [Signal Terms of Service](https://signal.org/legal/)
- [signal-cli repository](https://github.com/AsamK/signal-cli)
- [signal-cli rate-limit wiki](https://github.com/AsamK/signal-cli/wiki/Registration-with-captcha)
- [Healthchecks.io — How Healthchecks Sends Signal Notifications](https://blog.healthchecks.io/2023/01/how-healthchecks-sends-signal-notifications/)
- [signal-cli #1603 — 413 lock after ~100 contact announcement bot](https://github.com/AsamK/signal-cli/issues/1603)
- [signal-cli #1911 — ~10 msg limit at 1 msg/10 sec](https://github.com/AsamK/signal-cli/issues/1911)
- [signal-cli #1993 — SPQR / outdated client deregistration](https://github.com/AsamK/signal-cli/issues/1993)
