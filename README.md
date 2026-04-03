# eman

A CLI for managing `.env` files.

## Install

```bash
cargo install --git https://github.com/milkyskies/eman
```

## Usage

```bash
eman init                          # create .env (auto-detects templates)
eman set KEY=VALUE                 # set a variable
eman set KEY1=VAL1 KEY2=VAL2       # set multiple
eman get KEY                       # show KEY=****** (masked)
eman get KEY -r                    # show actual value
eman list                          # list all keys
eman rm KEY                        # remove a variable
eman pull                          # pull .envs from main repo into current worktree
eman push ../worktrees/feat-123    # push .envs to a worktree
eman push all                      # push .envs to all worktrees
```

### Flags

```
-f, --file <FILE>   target a specific env file (default: .env)
-d, --dir <DIR>     operate in a specific directory
--root-only         only copy root .env files (pull/push)
--dry-run           preview without copying (pull/push)
```
