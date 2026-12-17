# agent-skills

30 independent skills for Rust engineering, verification, agent workflows and Omarchy. The installable catalog lives in [`.agents/skills/`](.agents/skills/). Each directory has a `SKILL.md` entry point and, where useful, references, runnable helpers and example evaluations. Choose a skill for the task at hand; there is no mandatory delivery pipeline.

## Install

From a checkout of this repository, copy the folders you need into a skill directory supported by your agent. For example, to install Rust engineering and independent review into a fresh shared skills directory:

```sh
mkdir -p "$HOME/.agents/skills"
cp -R .agents/skills/rust-engineering .agents/skills/engineering-reviewer "$HOME/.agents/skills/"
```

For the full collection, use `cp -R .agents/skills/. "$HOME/.agents/skills/"`. Claude Code users can substitute `"$HOME/.claude/skills/"`. Keep each folder intact. Install `verus` alongside `verus-reviewer` for its shared trust-marker reference. If your host already provides Omarchy or OMP skills, choose one source for each name rather than installing duplicates.

**Upgrading:** the previous top-level `skills/` mirror and `.opencode/` routing files are no longer maintained. Point consumers at `.agents/skills/`. Copying over an existing installation does not retire old folders. Back up local edits and move only obsolete copies from this collection outside discovery, then refresh the host's catalog. The [previous snapshot](https://github.com/lprior-repo/agent-skills/tree/7a56bc6462dff8d77847822153a7dcb9455e87f8) remains available. The optional [Muse bridge](extras/muse-bridge/) is separate from the active catalog.

## Choose a skill

### Engineering and delivery

| Skill | Use it for |
| --- | --- |
| [rust-engineering](.agents/skills/rust-engineering/SKILL.md) | Implement or repair Rust, model domain states, reason about Tokio cancellation, or measure performance. |
| [engineering-reviewer](.agents/skills/engineering-reviewer/SKILL.md) | Independently inspect code, test plans, assertions and verification evidence without editing the gates. |
| [test-writer](.agents/skills/test-writer/SKILL.md) | Plan coverage or explicitly add Rust tests and executable acceptance scenarios. |
| [qa-enforcer](.agents/skills/qa-enforcer/SKILL.md) | Smoke-test real workflows or run an explicitly requested Red Queen regression campaign. |
| [explore](.agents/skills/explore/SKILL.md) | Trace callers, map change impact and check architectural drift. |
| [planner](.agents/skills/planner/SKILL.md) | Break specifications into testable tasks, save sessions or generate issues. |
| [beads](.agents/skills/beads/SKILL.md) | Manage issues, dependencies, handoffs and Dolt recovery. |
| [workspace-lifecycle](.agents/skills/workspace-lifecycle/SKILL.md) | Protect worktrees, resume work, hand off changes or land them when authorized. |
| [moon-v2](.agents/skills/moon-v2/SKILL.md) | Diagnose Moon task selection, Rust build failures and cache invalidation. |
| [fjall](.agents/skills/fjall/SKILL.md) | Design or recover embedded Rust stores, journals and replay paths. |

### Verification

| Skill | Use it for |
| --- | --- |
| [kani](.agents/skills/kani/SKILL.md) | Check bounded Rust execution and analyze counterexamples. |
| [flux-rs](.agents/skills/flux-rs/SKILL.md) | Express and debug Rust refinement types. |
| [verus](.agents/skills/verus/SKILL.md) | Write and repair specifications and deductive proofs. |
| [verus-reviewer](.agents/skills/verus-reviewer/SKILL.md) | Audit proof coverage, vacuity and trust boundaries independently. |
| [loom](.agents/skills/loom/SKILL.md) | Explore thread schedules and memory ordering. |
| [miri](.agents/skills/miri/SKILL.md) | Investigate undefined behavior, aliasing and provenance. |
| [rust-fuzzer](.agents/skills/rust-fuzzer/SKILL.md) | Exercise local parsers and state machines and reduce failing inputs. |
| [tla-plus](.agents/skills/tla-plus/SKILL.md) | Model protocols, liveness, recovery and concurrency. |

### Frameworks and agent tools

| Skill | Use it for |
| --- | --- |
| [dioxus](.agents/skills/dioxus/SKILL.md) | Build Dioxus 0.7 apps and verify behavior in a running UI. |
| [makepad](.agents/skills/makepad/SKILL.md) | Build, migrate or debug Makepad 2.0 apps using focused topic guides. |
| [oh-my-pi](.agents/skills/oh-my-pi/SKILL.md) | Operate OMP tools, sessions, workers, GPU dispatch and model routing. |
| [skill-writer](.agents/skills/skill-writer/SKILL.md) | Author, evaluate, improve and package skills. |

### Desktop and maintenance

| Skill | Use it for |
| --- | --- |
| [disk-cleanup](.agents/skills/disk-cleanup/SKILL.md) | Audit disk pressure and identify safe cleanup candidates. |
| [omarchy](.agents/skills/omarchy/SKILL.md) | Configure the desktop, input, displays, shell and applications. |
| [omarchy-contribute](.agents/skills/omarchy-contribute/SKILL.md) | Prepare upstream reports and contributions. |
| [omarchy-diagnose-crash](.agents/skills/omarchy-diagnose-crash/SKILL.md) | Investigate application crashes and core dumps. |
| [omarchy-make-app](.agents/skills/omarchy-make-app/SKILL.md) | Build native Qt Quick desktop apps. |
| [omarchy-make-game](.agents/skills/omarchy-make-game/SKILL.md) | Build browser games and interactive 3D toys. |
| [omarchy-make-plugin](.agents/skills/omarchy-make-plugin/SKILL.md) | Create shell widgets and panels. |
| [omarchy-make-theme](.agents/skills/omarchy-make-theme/SKILL.md) | Create palettes, themes and wallpapers. |

## Tools and portability

- The [Rust planner](.agents/skills/planner/README.md) ships as source with a lockfile. Planning in chat needs no CLI. Saved tasks use CUE validation; tracker operations require `bd` and an initialized repository.
- [Red Queen](.agents/skills/qa-enforcer/references/red-queen.md) uses Nushell and Bash. Review saved commands before replay. Mutation campaigns require `cargo-mutants`. Finding a regression does not file an issue.
- Examples of model selectors, local caches, tool versions and cleanup timers describe particular installations, not permissions or guarantees. Verify the active environment before relying on them. This snapshot contains no model credentials, session histories or prebuilt planner executable.
- The seven desktop guides come from [Omarchy](https://github.com/omacom/omarchy) and retain their upstream license. See [LICENSE](LICENSE) for this collection.
