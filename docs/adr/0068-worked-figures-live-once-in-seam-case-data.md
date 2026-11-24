# Worked figures live once, in seam case data

Specs stated each worked figure in prose, often twice, and the next slice would have copied it again into Rust tests. Eight reconciliation commits changed 280 figure lines in docs. A spec with a case file now states rules and reasons only, its cases and figures are data in `docs/spec/cases/`, and the slice that builds a case runs it from that data.

## Considered options

- Each slice moves its figures out of the spec when it lands. The specs keep drifting from each other until then.
- Figures stay in prose, and a check fails when a spec states one twice. Nothing runs, and each slice still copies its figures into Rust tests.
- Each case states its own figures. A changed rule means finding every copy.
- A runner that lands with the data. There is no code for it to run, and every spec change has to change it too.
