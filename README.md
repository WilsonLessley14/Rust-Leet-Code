# rlc

A daily LeetCode practice loop in Rust, with level-calibrated AI review.

Pulls the LeetCode daily problem, scaffolds a local cargo project with the Rust
starter snippet, and — when you're done — dispatches your solution to a
configurable agent harness (headless Claude Code by default) for review. The
review is calibrated to your accumulated skill profile so feedback pushes you
forward without overshooting your level.

## Commands

```
rlc fetch     # pull today's daily problem, scaffold ~/.rlc/problems/YYYY-MM-DD-slug/
rlc review    # send your solution + profile to the configured agent, write review.md, log to history
rlc status    # streak, tag coverage, difficulty mix, time trends
rlc profile   # print the current profile as JSON
rlc today     # print the path to today's in-progress problem directory
```

## Typical day

```sh
rlc fetch                         # scaffolded at ~/.rlc/problems/2026-04-17-two-sum/
cd "$(rlc today)"                 # each problem dir is a self-contained nix flake
nix develop                       # or `direnv allow` — drops you into a shell with cargo & friends
# ...solve the problem, edit src/lib.rs, write your own tests in tests/cases.rs
cargo test
rlc review                        # review.md appears in the problem dir; profile + history updated
```

## Install via flake (dendritic + flake-parts)

Add as an input:

```nix
# flake.nix
{
  inputs.rlc.url = "github:WilsonLessley14/Rust-Leet-Code";  # or a path:... while iterating locally
}
```

Consume the NixOS module from a dendritic module file:

```nix
# modules/rlc.nix
{ inputs, ... }: {
  flake.nixosModules.rlc = {
    imports = [ inputs.rlc.nixosModules.default ];
    programs.rlc.enable = true;
  };
}
```

…then include `nixosModules.rlc` in the machine's module list. The module
places `rlc` into `environment.systemPackages`.

## Config

All config is optional. `~/.rlc/config.toml`:

```toml
# Default: headless Claude Code via `claude -p`
[harness]
type = "claude-code"
command = "claude"                # override if your binary lives elsewhere
permission_mode = "bypassPermissions"

# Alternatives (trait exists, implementations are stubs for now):
# [harness]
# type = "local-llm"
# endpoint = "http://localhost:11434"
# model = "deepseek-coder"
#
# [harness]
# type = "anthropic-api"
# model = "claude-sonnet-4-6"
#
# [harness]
# type = "open-code"
```

## Data layout

Everything user state lives in `~/.rlc/`, outside the Nix store:

```
~/.rlc/
├── config.toml                   # optional
├── profile.json                  # rolling skill profile
├── history/
│   └── log.jsonl                 # one line per completed problem
└── problems/
    └── 2026-04-17-two-sum/
        ├── flake.nix             # self-contained devShell — `nix develop` or direnv
        ├── .envrc                # `use flake` for direnv users
        ├── Cargo.toml
        ├── src/lib.rs            # LeetCode Rust starter, plus `pub struct Solution;`
        ├── tests/cases.rs        # example testcases as comments, your tests here
        ├── README.md             # problem statement rendered from LeetCode HTML
        ├── .rlc.json             # metadata (slug, difficulty, tags, date, link)
        └── review.md             # written by `rlc review`
```

Each problem directory is a standalone flake with its own Rust devShell
(cargo, rustc, rust-analyzer, rustfmt, clippy) pinned to `nixos-unstable`.
No per-problem setup or PATH juggling — `cd` in, `nix develop`, solve.

## Architecture

Functional core / imperative shell. `src/core/` is pure — every function takes
data in, returns data out, no IO and no clock reads. `src/shell/` is the only
layer that touches the world: HTTP, filesystem, subprocess, env.

- `core/types.rs` — `Problem`, `Profile`, `HistoryEntry`, `Config`, etc.
- `core/leetcode_parse.rs` — GraphQL JSON → `Problem`
- `core/html.rs` — HTML string → plain text (dependency-free stripper)
- `core/scaffold.rs` — `Problem` + date → `FileLayout` (files to write, as data)
- `core/profile_ops.rs` — profile state transitions (`apply_fetch`, `apply_complete`)
- `core/stats.rs` — history entries → aggregate stats (counts, streak, averages)
- `core/prompt.rs` — embeds `prompts/review.md`, fills placeholders
- `core/config.rs` — TOML body → `Config` with defaults

- `shell/http.rs` — `ureq` call to LeetCode GraphQL
- `shell/fs.rs` — read/write profile and history; materialize a `FileLayout`
- `shell/paths.rs` — resolve `~/.rlc/` paths
- `shell/harness/` — `AgentHarness` trait and the Claude Code impl
- `shell/commands/` — CLI orchestrators; thin wrappers that wire core to shell

The agent runner is abstracted behind `AgentHarness`, so swapping Claude Code
for a local LLM, the Anthropic API, OpenCode, or anything else is a
single-implementation change.

## Development

```sh
nix develop                       # drops you into a shell with cargo, rust-analyzer, clippy
cargo test                        # 60+ unit tests across the core modules
cargo build --release
nix build .#default               # build via the flake
```

## License

MIT.
